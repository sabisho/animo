//! Settings, Schedule, Stats, Feed, custom-list, OAuth session, and cache action handlers.

use crate::model::{CustomList, FeedItem, FeedKind, FeedTab, MediaType, NoticeTone, Overlay, Settings};
use crate::router::Route;
use crate::state::AppState;

use super::browse_fetch::queue_browse_fetch;
use super::mutation_sync::{queue_mutation, sync_entries_for_media_type_across_caches};
use super::{
    AppAction, AppEffect, MAX_ACTIVITY_TEXT_BYTES, MAX_CUSTOM_LIST_NAME_CHARS, MAX_CUSTOM_LISTS,
};

pub(super) fn handle(state: &mut AppState, action: AppAction, effects: &mut Vec<AppEffect>) {
    match action {
        // Schedule, Stats, Feed, Settings
        AppAction::SetScheduleDay(day) => state.schedule_day = day,
        AppAction::SetScheduleMyListOnly(on) => state.schedule_my_list_only = on,
        AppAction::SetStatsMediaType(mt) => {
            state.stats_media_type = mt;
            state.stats_favs_page = 1;
        }
        AppAction::SetFeedTab(tab) => state.feed_tab = tab,
        AppAction::MarkAllFeedRead => {
            let rollback_unread_ids: Vec<u64> = state
                .feed
                .iter()
                .filter(|i| i.unread)
                .map(|i| i.id)
                .collect();
            for item in &mut state.feed {
                item.unread = false;
            }
            if queue_mutation(
                state,
                effects,
                crate::api::mutations::RemoteMutation::MarkNotificationsRead {
                    rollback_unread_ids,
                },
            ) {
                state.push_toast(
                    "Notifications Cleared",
                    "All items marked as read.",
                    NoticeTone::Success,
                    None,
                );
            }
        }
        AppAction::ToggleFeedLike { id } => {
            if let Some(item) = state.feed.iter_mut().find(|i| i.id == id) {
                let rollback_liked = item.is_liked;
                let rollback_count = item.like_count;
                item.is_liked = !item.is_liked;
                if item.is_liked {
                    item.like_count = item.like_count.saturating_add(1);
                } else {
                    item.like_count = item.like_count.saturating_sub(1);
                }
                if let Some(server_id) = item.server_id {
                    queue_mutation(
                        state,
                        effects,
                        crate::api::mutations::RemoteMutation::ToggleLike {
                            id,
                            server_id,
                            rollback_liked,
                            rollback_count,
                        },
                    );
                }
            }
        }
        AppAction::PostActivity { text } => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                state.feed_error = Some("Write a short status message before posting.".to_owned());
            } else if trimmed.len() > MAX_ACTIVITY_TEXT_BYTES {
                state.feed_error = Some(format!(
                    "Status message is too long (max {MAX_ACTIVITY_TEXT_BYTES} bytes)."
                ));
            } else {
                state.feed_error = None;
                let id = state.next_feed_id;
                state.next_feed_id = state.next_feed_id.saturating_add(1);
                let author = match &state.auth_status {
                    crate::api::auth::AuthStatus::SignedIn { username, .. } => username.clone(),
                    _ => "Guest".to_owned(),
                };
                state.feed.insert(
                    0,
                    FeedItem {
                        id,
                        server_id: None,
                        kind: FeedKind::Activity,
                        author,
                        message: trimmed.to_owned(),
                        time_label: "Just now".to_owned(),
                        media_id: None,
                        unread: false,
                        like_count: 0,
                        is_liked: false,
                    },
                );
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::PostActivity {
                        local_id: id,
                        text: trimmed.to_owned(),
                    },
                ) {
                    state.push_toast("Status Posted", "Added to your Feed.", NoticeTone::Success, None);
                }
            }
        }
        AppAction::SetSettingsTab(tab) => state.settings_tab = tab,
        AppAction::SetTitleLang(lang) => {
            state.settings.title_lang = lang;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::SetScoreFormat(fmt) => {
            state.settings.score_format = fmt;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::SetThemeChoice(choice) => {
            state.settings.theme = choice;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::SetDensityChoice(density) => {
            state.settings.density = density;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleDefaultPrivate => {
            state.settings.default_private = !state.settings.default_private;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleAutoStartDate => {
            state.settings.auto_start_date = !state.settings.auto_start_date;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleAutoComplete => {
            state.settings.auto_complete = !state.settings.auto_complete;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleReducedMotion => {
            state.settings.reduced_motion = !state.settings.reduced_motion;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleWeekStartsSunday => {
            state.settings.week_starts_sunday = !state.settings.week_starts_sunday;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleOfflineReadOnly => {
            state.settings.offline_read_only = !state.settings.offline_read_only;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleNotifyAiring => {
            state.settings.notify_airing = !state.settings.notify_airing;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleNotifySocial => {
            state.settings.notify_social = !state.settings.notify_social;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleFollowersOnlyFeed => {
            state.settings.followers_only_feed = !state.settings.followers_only_feed;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleHideSpoilersDefault => {
            state.settings.hide_spoilers_default = !state.settings.hide_spoilers_default;
            effects.push(AppEffect::PersistSettings);
        }
        AppAction::ToggleShowAdultContent => {
            state.settings.show_adult_content = !state.settings.show_adult_content;
            state.browse_cache.clear();
            state.browse_cache_order.clear();
            state.browse_fetched_at.clear();
            state.in_flight_requests.retain(|k| !k.starts_with("browse|"));
            state.browse_live_active = false;
            state.browse_page = 1;
            effects.push(AppEffect::PersistSettings);
            if state.nav.current == Route::Browse {
                queue_browse_fetch(state, effects);
            }
        }
        AppAction::ResetSettingsDefaults => {
            state.settings = Settings::default();
            effects.push(AppEffect::PersistSettings);
            state.push_toast(
                "Defaults Restored",
                "All preferences reset to defaults.",
                NoticeTone::Info,
                None,
            );
        }
        AppAction::AddCustomList { name } => {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                state.custom_list_error = Some("Enter a custom list name first.".to_owned());
            } else if trimmed.chars().count() > MAX_CUSTOM_LIST_NAME_CHARS {
                state.custom_list_error = Some(format!(
                    "Custom list name must be {MAX_CUSTOM_LIST_NAME_CHARS} characters or fewer."
                ));
            } else if state.custom_lists.len() >= MAX_CUSTOM_LISTS {
                state.custom_list_error = Some(format!(
                    "You can have at most {MAX_CUSTOM_LISTS} custom lists."
                ));
            } else if state
                .custom_lists
                .iter()
                .any(|l| l.name.eq_ignore_ascii_case(trimmed))
            {
                state.custom_list_error =
                    Some("A custom list with that name already exists.".to_owned());
            } else {
                state.custom_list_error = None;
                let rollback = state.custom_lists.clone();
                let rollback_anime = state.anime_custom_lists.clone();
                let rollback_manga = state.manga_custom_lists.clone();
                let new_name = trimmed.to_owned();
                state.custom_lists.push(CustomList {
                    name: new_name.clone(),
                    is_public: !state.settings.default_private,
                });
                if let Some(a) = &mut state.anime_custom_lists
                    && !a.iter().any(|x| x.eq_ignore_ascii_case(&new_name))
                {
                    a.push(new_name.clone());
                }
                if let Some(m) = &mut state.manga_custom_lists
                    && !m.iter().any(|x| x.eq_ignore_ascii_case(&new_name))
                {
                    m.push(new_name.clone());
                }
                let lists = state.custom_lists.clone();
                let anime_lists = state.anime_custom_lists.clone();
                let manga_lists = state.manga_custom_lists.clone();
                state.settings.custom_lists = Some(lists.clone());
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::UpdateCustomLists {
                        lists,
                        rollback,
                        anime_lists,
                        manga_lists,
                        rollback_anime,
                        rollback_manga,
                    },
                ) {
                    effects.push(AppEffect::PersistSettings);
                    state.push_toast(
                        "Custom List Added",
                        new_name,
                        NoticeTone::Success,
                        None,
                    );
                }
            }
        }
        AppAction::ToggleCustomListPublic { index } => {
            if index < state.custom_lists.len() {
                state.custom_lists[index].is_public = !state.custom_lists[index].is_public;
                let lists = state.custom_lists.clone();
                state.settings.custom_lists = Some(lists);
                // Visibility flag is local-only; do not overwrite AniList's custom list arrays.
                effects.push(AppEffect::PersistSettings);
            }
        }
        AppAction::ConfirmDeleteCustomList { index } => {
            if index < state.custom_lists.len() {
                let rollback = state.custom_lists.clone();
                let rollback_anime = state.anime_custom_lists.clone();
                let rollback_manga = state.manga_custom_lists.clone();
                let removed = state.custom_lists.remove(index);
                if let Some(a) = &mut state.anime_custom_lists {
                    a.retain(|x| !x.eq_ignore_ascii_case(&removed.name));
                }
                if let Some(m) = &mut state.manga_custom_lists {
                    m.retain(|x| !x.eq_ignore_ascii_case(&removed.name));
                }
                let lists = state.custom_lists.clone();
                let anime_lists = state.anime_custom_lists.clone();
                let manga_lists = state.manga_custom_lists.clone();
                state.settings.custom_lists = Some(lists.clone());
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::UpdateCustomLists {
                        lists,
                        rollback,
                        anime_lists,
                        manga_lists,
                        rollback_anime,
                        rollback_manga,
                    },
                ) {
                    effects.push(AppEffect::PersistSettings);
                    state.push_toast(
                        "Custom List Deleted",
                        removed.name,
                        NoticeTone::Warning,
                        None,
                    );
                }
            }
            if matches!(state.overlay, Some(Overlay::ConfirmDeleteCustomList { .. }))
                && let Some(slot) = state.close_overlay()
            {
                effects.push(AppEffect::RestoreFocus(slot));
            }
        }
        AppAction::UpdateRateLimit(rl) => {
            state.rate_limit = rl;
        }
        AppAction::SetHostOnline(online) => {
            state.host_online = online;
        }
        AppAction::ClearCache => {
            clear_in_memory_caches(state);
            effects.push(AppEffect::ClearCache);
            state.push_toast(
                "Cache Cleared",
                "Local JSON, in-memory, and poster caches removed.",
                NoticeTone::Info,
                None,
            );
        }
        AppAction::StartLoopbackSignIn => {
            state.auth_status = crate::api::auth::AuthStatus::Authorizing;
            effects.push(AppEffect::StartLoopbackAuth);
        }
        AppAction::CancelSignIn => {
            state.auth_status = crate::api::auth::AuthStatus::SignedOut;
        }
        AppAction::AuthSucceeded {
            username,
            viewer_id,
            avatar_url,
            from_restore,
        } => {
            let greeting = format!("Connected as {username}");
            state.auth_status = crate::api::auth::AuthStatus::SignedIn {
                username,
                viewer_id,
                avatar_url,
            };
            if !from_restore {
                state.push_toast(
                    "Signed In",
                    format!("{greeting}."),
                    NoticeTone::Success,
                    None,
                );
            }
            if !state.settings.offline_read_only {
                if !state.feed_live_loaded {
                    state.feed.clear();
                }
                effects.push(AppEffect::SyncAccountData { viewer_id });
                effects.push(AppEffect::FetchFeed {
                    viewer_id,
                    title_lang: state.settings.title_lang,
                });
                state.feed_loading = true;
            }
        }
        AppAction::AuthFailed(msg) => {
            state.auth_status = crate::api::auth::AuthStatus::SignedOut;
            state.push_toast("Sign In Failed", msg, NoticeTone::Danger, None);
        }
        AppAction::SyncAccountData => {
            if let crate::api::auth::AuthStatus::SignedIn { viewer_id, .. } = state.auth_status {
                if state.settings.offline_read_only {
                    state.push_toast(
                        "Offline Read-Only",
                        "Disable Offline Read-Only to sync live AniList data.",
                        NoticeTone::Warning,
                        None,
                    );
                } else {
                    effects.push(AppEffect::SyncAccountData { viewer_id });
                }
            }
        }
        AppAction::ApplySyncedList {
            media_type,
            items,
            custom_list_names,
            rate_limit,
            from_cache,
        } => {
            state.rate_limit = rate_limit;
            // Track IDs that previously had a list_entry for this media_type so removed items
            // are cleared from browse/detail/character/staff/studio caches in one pass.
            let incoming_ids: std::collections::HashSet<i32> =
                items.iter().map(|m| m.id).collect();
            let removed_ids: Vec<i32> = state
                .media
                .iter()
                .filter(|m| {
                    m.media_type == media_type
                        && m.list_entry.is_some()
                        && !incoming_ids.contains(&m.id)
                })
                .map(|m| m.id)
                .collect();
            // Replace entries for the synced media type while keeping other cached types intact.
            state.media.retain(|m| m.media_type != media_type);
            state.media.extend(items);
            // Mirror `list_entry` status across Browse and cached dossiers in one pass without
            // cloning every `MediaListEntry` up front.
            sync_entries_for_media_type_across_caches(state, media_type, &removed_ids);
            match media_type {
                MediaType::Anime => state.anime_custom_lists = Some(custom_list_names.clone()),
                MediaType::Manga => state.manga_custom_lists = Some(custom_list_names.clone()),
            }
            for name in &custom_list_names {
                if !state
                    .custom_lists
                    .iter()
                    .any(|l| l.name.eq_ignore_ascii_case(name))
                {
                    state.custom_lists.push(CustomList {
                        name: name.clone(),
                        is_public: !state.settings.default_private,
                    });
                }
            }
            if !from_cache {
                effects.push(AppEffect::PersistSyncedList { media_type });
            }
        }
        AppAction::SyncFailed {
            message,
            unauthorized,
        } => {
            if unauthorized {
                state.auth_status = crate::api::auth::AuthStatus::SignedOut;
                clear_personal_state_on_sign_out(state);
                effects.push(AppEffect::PersistSettings);
                effects.push(AppEffect::DeleteSyncedLists);
                effects.push(AppEffect::DeleteStoredToken);
                state.push_toast(
                    "Session Expired",
                    "AniList rejected your token. Please sign in again.",
                    NoticeTone::Danger,
                    None,
                );
            } else {
                state.push_toast("Sync Failed", message, NoticeTone::Warning, None);
            }
        }
        AppAction::SignOut => {
            state.auth_status = crate::api::auth::AuthStatus::SignedOut;
            clear_personal_state_on_sign_out(state);
            effects.push(AppEffect::PersistSettings);
            effects.push(AppEffect::DeleteSyncedLists);
            effects.push(AppEffect::DeleteStoredToken);
            state.push_toast(
                "Signed Out",
                "Removed token and local account cache.",
                NoticeTone::Info,
                None,
            );
        }

        _ => unreachable!(),
    }
}

fn clear_in_memory_caches(state: &mut AppState) {
    state.in_flight_requests.clear();
    state.browse_cache.clear();
    state.browse_cache_order.clear();
    state.browse_fetched_at.clear();
    state.browse_live_items.clear();
    state.browse_live_active = false;
    state.detail_cache.clear();
    state.detail_cache_order.clear();
    state.detail_fetched_at.clear();
    state.detail_loading_id = None;
    state.detail_error = None;
    state.character_cache.clear();
    state.character_cache_order.clear();
    state.character_fetched_at.clear();
    state.character_loading_id = None;
    state.character_error = None;
    state.staff_cache.clear();
    state.staff_cache_order.clear();
    state.staff_fetched_at.clear();
    state.staff_loading_id = None;
    state.staff_error = None;
    state.studio_cache.clear();
    state.studio_cache_order.clear();
    state.studio_fetched_at.clear();
    state.studio_loading_key = None;
    state.studio_error = None;
    state.feed_fetched_at = None;
}

fn clear_personal_state_on_sign_out(state: &mut AppState) {
    clear_in_memory_caches(state);
    state.pending_delete_after_save.clear();
    state.toasts.clear();
    state.custom_lists.clear();
    state.anime_custom_lists = None;
    state.manga_custom_lists = None;
    state.settings.custom_lists = None;
    state.custom_list_error = None;
    state.list_query.clear();
    state.catalog_search_query.clear();
    state.browse_filters.query.clear();
    state.feed_tab = FeedTab::All;
    state.list_page = 1;
    state.browse_page = 1;
    state.studio_page = 1;
    // Reset library to clean public fixtures with zero personal entries or favourites so no
    // private/adult titles, notes, or scores can survive sign-out.
    state.media = crate::fixtures::synthetic_media();
    for m in &mut state.media {
        m.list_entry = None;
        m.is_favourite = false;
    }
    state.edit_draft = None;
    if matches!(state.overlay, Some(Overlay::EditEntry { .. })) {
        state.overlay = None;
        state.overlay_return_focus = None;
    }
    state.feed.clear();
    state.feed_live_loaded = false;
    state.feed_loading = false;
    state.feed_error = None;
}

