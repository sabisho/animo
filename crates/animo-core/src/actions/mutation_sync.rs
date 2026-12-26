//! Remote mutation reconciliation, undo/retry toasts, rollback, and cross-cache sync.

use crate::model::{FeedItem, FeedKind, MediaListEntry, NoticeTone, UndoAction};
use crate::state::AppState;

use super::{AppAction, AppEffect};

pub(super) fn handle(state: &mut AppState, action: AppAction, effects: &mut Vec<AppEffect>) {
    match action {
        // Remote mutation reconciliation & toast timers
        AppAction::MutationSucceeded(result) => {
            use crate::api::mutations::MutationResult;
            match result {
                MutationResult::EntrySaved {
                    media_id,
                    entry_id,
                    rate_limit,
                } => {
                    state.rate_limit = rate_limit;
                    if let Some(eid) = entry_id {
                        if let Some(mut rollback) = state.pending_delete_after_save.remove(&media_id)
                            && let Some(m) = state.find_media(media_id)
                            && m.list_entry.is_none()
                        {
                            let media_type = m.media_type;
                            rollback.id = Some(eid);
                            queue_mutation(
                                state,
                                effects,
                                crate::api::mutations::RemoteMutation::DeleteEntry {
                                    media_id,
                                    entry_id: eid,
                                    media_type,
                                    rollback,
                                },
                            );
                        } else {
                            sync_entry_id_across_caches(state, media_id, eid);
                            if let Some(mt) = state.find_media(media_id).map(|m| m.media_type) {
                                effects.push(AppEffect::PersistSyncedList { media_type: mt });
                            }
                        }
                    } else if let Some(mt) = state.find_media(media_id).map(|m| m.media_type) {
                        effects.push(AppEffect::PersistSyncedList { media_type: mt });
                    }
                }
                MutationResult::EntryDeleted {
                    media_type,
                    rate_limit,
                } => {
                    state.rate_limit = rate_limit;
                    effects.push(AppEffect::PersistSyncedList { media_type });
                }
                MutationResult::FavouriteToggled { rate_limit }
                | MutationResult::NotificationsRead { rate_limit } => {
                    state.rate_limit = rate_limit;
                }
                MutationResult::CustomListsUpdated { rate_limit } => {
                    state.rate_limit = rate_limit;
                    state.settings.custom_lists = Some(state.custom_lists.clone());
                    effects.push(AppEffect::PersistSettings);
                }
                MutationResult::ActivityPosted {
                    local_id,
                    server_id,
                    rate_limit,
                } => {
                    state.rate_limit = rate_limit;
                    if let Some(sid) = server_id
                        && let Some(item) = state.feed.iter_mut().find(|i| i.id == local_id)
                    {
                        item.server_id = Some(sid);
                    }
                }
                MutationResult::LikeToggled {
                    id,
                    like_count,
                    is_liked,
                    rate_limit,
                } => {
                    state.rate_limit = rate_limit;
                    if let Some(item) = state.feed.iter_mut().find(|i| i.id == id) {
                        if let Some(cnt) = like_count {
                            item.like_count = cnt;
                        }
                        if let Some(liked) = is_liked {
                            item.is_liked = liked;
                        }
                    }
                }
            }
        }
        AppAction::MutationFailed {
            mutation,
            message,
            unauthorized,
        } => {
            let persist_lists = matches!(
                mutation,
                crate::api::mutations::RemoteMutation::UpdateCustomLists { .. }
            );
            rollback_mutation(state, &mutation);
            if persist_lists {
                effects.push(AppEffect::PersistSettings);
            }
            if unauthorized {
                state.auth_status = crate::api::auth::AuthStatus::SignedOut;
                effects.push(AppEffect::DeleteStoredToken);
                state.push_toast(
                    "Session Expired",
                    "AniList rejected your token. Please sign in again.",
                    NoticeTone::Danger,
                    None,
                );
            } else {
                state.push_toast_with_retry(
                    "Sync Failed",
                    message,
                    NoticeTone::Danger,
                    Some(mutation),
                );
            }
        }
        AppAction::TickToasts { dt_secs } => {
            state.tick_toasts(dt_secs);
        }

        // Toasts
        AppAction::PushToast {
            title,
            message,
            tone,
            undo,
        } => {
            state.push_toast(title, message, tone, undo);
        }
        AppAction::DismissToast { id } => {
            state.dismiss_toast(id);
        }
        AppAction::UndoToast { id } => {
            if let Some(undo) = state.take_toast_undo(id) {
                match undo {
                    UndoAction::RestoreEntry { media_id, previous } => {
                        if let Some(idx) = ensure_media_in_library(state, media_id) {
                            let current = state.media[idx].list_entry.take();
                            state.media[idx].list_entry = previous.clone();
                            sync_entry_across_caches(state, media_id, previous.as_ref());
                            match (previous, current) {
                                (Some(prev_entry), rollback) => {
                                    queue_mutation(
                                        state,
                                        effects,
                                        crate::api::mutations::RemoteMutation::SaveEntry {
                                            media_id,
                                            entry: prev_entry,
                                            rollback,
                                        },
                                    );
                                }
                                (None, Some(cur_entry)) => {
                                    if let Some(entry_id) = cur_entry.id {
                                        let media_type = state.media[idx].media_type;
                                        queue_mutation(
                                            state,
                                            effects,
                                            crate::api::mutations::RemoteMutation::DeleteEntry {
                                                media_id,
                                                entry_id,
                                                media_type,
                                                rollback: cur_entry,
                                            },
                                        );
                                    } else {
                                        state
                                            .pending_delete_after_save
                                            .insert(media_id, cur_entry);
                                    }
                                }
                                (None, None) => {}
                            }
                        }
                    }
                }
            }
        }
        AppAction::RetryToast { id } => {
            if let Some(mutation) = state.take_toast_retry(id) {
                reapply_mutation_optimistic(state, &mutation);
                queue_mutation(state, effects, mutation);
            }
        }
        _ => unreachable!(),
    }
}

pub(super) fn queue_mutation(
    state: &mut AppState,
    effects: &mut Vec<AppEffect>,
    mutation: crate::api::mutations::RemoteMutation,
) -> bool {
    if !matches!(
        state.auth_status,
        crate::api::auth::AuthStatus::SignedIn { .. }
    ) {
        if let crate::api::mutations::RemoteMutation::SaveEntry { media_id, .. } = &mutation {
            state.pending_delete_after_save.remove(media_id);
        }
        return true;
    }
    if state.settings.offline_read_only || !state.host_online {
        rollback_mutation(state, &mutation);
        let msg = if state.settings.offline_read_only {
            "Disable Offline Read-Only to sync changes to AniList."
        } else {
            "No network connection. Change was not synced."
        };
        state.push_toast_with_retry("Offline Guard", msg, NoticeTone::Warning, Some(mutation));
        return false;
    }
    if let crate::api::mutations::RemoteMutation::SaveEntry { media_id, .. } = &mutation {
        state.pending_delete_after_save.remove(media_id);
    }
    effects.push(AppEffect::ExecuteMutation(mutation));
    true
}

pub(super) fn ensure_media_in_library(state: &mut AppState, media_id: i32) -> Option<usize> {
    if let Some(idx) = state.media.iter().position(|m| m.id == media_id) {
        return Some(idx);
    }
    let found = state.find_media(media_id)?.clone();
    let idx = state.media.len();
    state.media.push(found);
    Some(idx)
}

fn for_each_media_copy(state: &mut AppState, media_id: i32, mut f: impl FnMut(&mut crate::model::Media)) {
    for m in state.media.iter_mut().filter(|m| m.id == media_id) {
        f(m);
    }
    for m in state.browse_live_items.iter_mut().filter(|m| m.id == media_id) {
        f(m);
    }
    for (items, _) in state.browse_cache.values_mut() {
        for m in items.iter_mut().filter(|m| m.id == media_id) {
            f(m);
        }
    }
    for d in state.detail_cache.values_mut() {
        for rel in &mut d.relations {
            if rel.media.id == media_id {
                f(&mut rel.media);
            }
        }
        for rec in &mut d.recommendations {
            if rec.id == media_id {
                f(rec);
            }
        }
    }
    for ch in state.character_cache.values_mut() {
        for app in &mut ch.appearances {
            if app.media.id == media_id {
                f(&mut app.media);
            }
        }
    }
    for st in state.staff_cache.values_mut() {
        for vc in &mut st.voiced_characters {
            if vc.media.id == media_id {
                f(&mut vc.media);
            }
        }
        for pc in &mut st.production_credits {
            if pc.media.id == media_id {
                f(&mut pc.media);
            }
        }
    }
    for st in state.studio_cache.values_mut() {
        for m in st.media.iter_mut().filter(|m| m.id == media_id) {
            f(m);
        }
    }
}

pub(super) fn sync_entry_across_caches(
    state: &mut AppState,
    media_id: i32,
    entry: Option<&MediaListEntry>,
) {
    for_each_media_copy(state, media_id, |m| {
        m.list_entry = entry.cloned();
    });
}

pub(super) fn sync_entries_for_media_type_across_caches(
    state: &mut AppState,
    media_type: crate::model::MediaType,
    removed_ids: &[i32],
) {
    let AppState {
        media,
        browse_live_items,
        browse_cache,
        detail_cache,
        character_cache,
        staff_cache,
        studio_cache,
        ..
    } = state;
    let mut updates: std::collections::HashMap<i32, Option<&MediaListEntry>> =
        std::collections::HashMap::with_capacity(media.len() + removed_ids.len());
    for &id in removed_ids {
        updates.insert(id, None);
    }
    for m in media.iter() {
        if m.media_type == media_type {
            updates.insert(m.id, m.list_entry.as_ref());
        }
    }
    if updates.is_empty() {
        return;
    }
    let apply = |m: &mut crate::model::Media| {
        if let Some(entry) = updates.get(&m.id) {
            m.list_entry = entry.cloned();
        }
    };
    for m in browse_live_items.iter_mut() {
        apply(m);
    }
    for (items, _) in browse_cache.values_mut() {
        for m in items.iter_mut() {
            apply(m);
        }
    }
    for d in detail_cache.values_mut() {
        for rel in &mut d.relations {
            apply(&mut rel.media);
        }
        for rec in &mut d.recommendations {
            apply(rec);
        }
    }
    for ch in character_cache.values_mut() {
        for app in &mut ch.appearances {
            apply(&mut app.media);
        }
    }
    for st in staff_cache.values_mut() {
        for vc in &mut st.voiced_characters {
            apply(&mut vc.media);
        }
        for pc in &mut st.production_credits {
            apply(&mut pc.media);
        }
    }
    for st in studio_cache.values_mut() {
        for m in st.media.iter_mut() {
            apply(m);
        }
    }
}

fn sync_entry_id_across_caches(state: &mut AppState, media_id: i32, entry_id: i32) {
    for_each_media_copy(state, media_id, |m| {
        if let Some(e) = &mut m.list_entry {
            e.id = Some(entry_id);
        }
    });
}

pub(super) fn sync_favourite_media_across_caches(
    state: &mut AppState,
    media_id: i32,
    is_favourite: bool,
    favourites: i32,
) {
    for_each_media_copy(state, media_id, |m| {
        m.is_favourite = is_favourite;
        m.favourites = favourites;
    });
}

fn rollback_mutation(state: &mut AppState, mutation: &crate::api::mutations::RemoteMutation) {
    use crate::api::mutations::RemoteMutation;
    match mutation {
        RemoteMutation::SaveEntry {
            media_id,
            rollback,
            ..
        } => {
            if rollback.is_none() {
                state.pending_delete_after_save.remove(media_id);
            }
            sync_entry_across_caches(state, *media_id, rollback.as_ref());
        }
        RemoteMutation::DeleteEntry {
            media_id,
            rollback,
            ..
        } => {
            sync_entry_across_caches(state, *media_id, Some(rollback));
        }
        RemoteMutation::ToggleFavouriteMedia {
            media_id,
            rollback_fav,
            rollback_count,
            ..
        } => {
            sync_favourite_media_across_caches(state, *media_id, *rollback_fav, *rollback_count);
        }
        RemoteMutation::ToggleFavouriteCharacter {
            id,
            rollback_fav,
            rollback_count,
        } => {
            if let Some(ch) = state.characters.iter_mut().find(|c| c.id == *id) {
                ch.is_favourite = *rollback_fav;
                ch.favourites = *rollback_count;
            }
            if let Some(live) = state.character_cache.get_mut(id) {
                live.is_favourite = *rollback_fav;
                live.favourites = *rollback_count;
            }
        }
        RemoteMutation::ToggleFavouriteStaff {
            id,
            rollback_fav,
            rollback_count,
        } => {
            if let Some(st) = state.staff.iter_mut().find(|s| s.id == *id) {
                st.is_favourite = *rollback_fav;
                st.favourites = *rollback_count;
            }
            if let Some(live) = state.staff_cache.get_mut(id) {
                live.is_favourite = *rollback_fav;
                live.favourites = *rollback_count;
            }
        }
        RemoteMutation::ToggleFavouriteStudio {
            id,
            rollback_fav,
            rollback_count,
        } => {
            if let Some(st) = state.studios.iter_mut().find(|s| s.id == *id) {
                st.is_favourite = *rollback_fav;
                st.favourites = *rollback_count;
            }
            for cached in state.studio_cache.values_mut().filter(|c| c.id == *id) {
                cached.is_favourite = *rollback_fav;
                cached.favourites = *rollback_count;
            }
        }
        RemoteMutation::PostActivity { local_id, .. } => {
            state.feed.retain(|i| i.id != *local_id);
        }
        RemoteMutation::ToggleLike {
            id,
            rollback_liked,
            rollback_count,
            ..
        } => {
            if let Some(item) = state.feed.iter_mut().find(|i| i.id == *id) {
                item.is_liked = *rollback_liked;
                item.like_count = *rollback_count;
            }
        }
        RemoteMutation::MarkNotificationsRead {
            rollback_unread_ids,
        } => {
            for item in &mut state.feed {
                if rollback_unread_ids.contains(&item.id) {
                    item.unread = true;
                }
            }
        }
        RemoteMutation::UpdateCustomLists {
            rollback,
            rollback_anime,
            rollback_manga,
            ..
        } => {
            state.custom_lists = rollback.clone();
            state.anime_custom_lists = rollback_anime.clone();
            state.manga_custom_lists = rollback_manga.clone();
            state.settings.custom_lists = Some(rollback.clone());
        }
    }
}

fn reapply_mutation_optimistic(
    state: &mut AppState,
    mutation: &crate::api::mutations::RemoteMutation,
) {
    use crate::api::mutations::RemoteMutation;
    match mutation {
        RemoteMutation::SaveEntry {
            media_id, entry, ..
        } => {
            let _ = ensure_media_in_library(state, *media_id);
            sync_entry_across_caches(state, *media_id, Some(entry));
        }
        RemoteMutation::DeleteEntry { media_id, .. } => {
            sync_entry_across_caches(state, *media_id, None);
        }
        RemoteMutation::ToggleFavouriteMedia {
            media_id,
            rollback_fav,
            rollback_count,
            ..
        } => {
            let next_fav = !rollback_fav;
            let next_count = if next_fav {
                rollback_count.saturating_add(1)
            } else {
                rollback_count.saturating_sub(1)
            };
            sync_favourite_media_across_caches(state, *media_id, next_fav, next_count);
        }
        RemoteMutation::ToggleFavouriteCharacter {
            id,
            rollback_fav,
            rollback_count,
        } => {
            let next_fav = !rollback_fav;
            let next_count = if next_fav {
                rollback_count.saturating_add(1)
            } else {
                rollback_count.saturating_sub(1)
            };
            if let Some(ch) = state.characters.iter_mut().find(|c| c.id == *id) {
                ch.is_favourite = next_fav;
                ch.favourites = next_count;
            }
            if let Some(live) = state.character_cache.get_mut(id) {
                live.is_favourite = next_fav;
                live.favourites = next_count;
            }
        }
        RemoteMutation::ToggleFavouriteStaff {
            id,
            rollback_fav,
            rollback_count,
        } => {
            let next_fav = !rollback_fav;
            let next_count = if next_fav {
                rollback_count.saturating_add(1)
            } else {
                rollback_count.saturating_sub(1)
            };
            if let Some(st) = state.staff.iter_mut().find(|s| s.id == *id) {
                st.is_favourite = next_fav;
                st.favourites = next_count;
            }
            if let Some(live) = state.staff_cache.get_mut(id) {
                live.is_favourite = next_fav;
                live.favourites = next_count;
            }
        }
        RemoteMutation::ToggleFavouriteStudio {
            id,
            rollback_fav,
            rollback_count,
        } => {
            let next_fav = !rollback_fav;
            let next_count = if next_fav {
                rollback_count.saturating_add(1)
            } else {
                rollback_count.saturating_sub(1)
            };
            if let Some(st) = state.studios.iter_mut().find(|s| s.id == *id) {
                st.is_favourite = next_fav;
                st.favourites = next_count;
            }
            for cached in state.studio_cache.values_mut().filter(|c| c.id == *id) {
                cached.is_favourite = next_fav;
                cached.favourites = next_count;
            }
        }
        RemoteMutation::PostActivity { local_id, text } => {
            if !state.feed.iter().any(|i| i.id == *local_id) {
                let author = match &state.auth_status {
                    crate::api::auth::AuthStatus::SignedIn { username, .. } => username.clone(),
                    _ => "Guest".to_owned(),
                };
                state.feed.insert(
                    0,
                    FeedItem {
                        id: *local_id,
                        server_id: None,
                        kind: FeedKind::Activity,
                        author,
                        message: text.clone(),
                        time_label: "Just now".to_owned(),
                        media_id: None,
                        unread: false,
                        like_count: 0,
                        is_liked: false,
                    },
                );
            }
        }
        RemoteMutation::ToggleLike { id, .. } => {
            if let Some(item) = state.feed.iter_mut().find(|i| i.id == *id) {
                item.is_liked = !item.is_liked;
                item.like_count = if item.is_liked {
                    item.like_count.saturating_add(1)
                } else {
                    item.like_count.saturating_sub(1)
                };
            }
        }
        RemoteMutation::MarkNotificationsRead { .. } => {
            for item in &mut state.feed {
                item.unread = false;
            }
        }
        RemoteMutation::UpdateCustomLists {
            lists,
            anime_lists,
            manga_lists,
            ..
        } => {
            state.custom_lists = lists.clone();
            state.anime_custom_lists = anime_lists.clone();
            state.manga_custom_lists = manga_lists.clone();
            state.settings.custom_lists = Some(lists.clone());
        }
    }
}

