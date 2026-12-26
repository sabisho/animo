//! Optimistic list-entry, progress, favourite, and edit-draft action handlers.

use crate::helpers::{
    create_entry_with_defaults, normalize_auto_entry, preferred_title, status_text, total_of,
    unit_label,
};
use crate::model::{EditEntryDraft, ListStatus, MediaListEntry, NoticeTone, Overlay, UndoAction};
use crate::router::Route;
use crate::state::AppState;

use super::browse_fetch::queue_browse_fetch;
use super::mutation_sync::{
    ensure_media_in_library, queue_mutation, sync_entry_across_caches,
    sync_favourite_media_across_caches,
};
use super::{AppAction, AppEffect, MAX_ENTRY_NOTES_BYTES, truncate_utf8_bytes};

pub(super) fn handle(state: &mut AppState, action: AppAction, effects: &mut Vec<AppEffect>) {
    match action {
        // Entry mutations
        AppAction::AddToPlanning { media_id } => {
            let now = state.bump_clock();
            let today = state.today;
            let settings = state.settings.clone();
            let lang = settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let (prev, title, label, new_entry) = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.clone();
                    let title = preferred_title(m, lang).to_owned();
                    let label = status_text(ListStatus::Planning, m.media_type);
                    let new_entry = create_entry_with_defaults(
                        ListStatus::Planning,
                        0,
                        &settings,
                        today,
                        now,
                    );
                    m.list_entry = Some(new_entry.clone());
                    (prev, title, label, new_entry)
                };
                sync_entry_across_caches(state, media_id, Some(&new_entry));
                let queued = queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::SaveEntry {
                        media_id,
                        entry: new_entry,
                        rollback: prev.clone(),
                    },
                );
                if queued {
                    state.push_toast(
                        format!("Added to {label}"),
                        title,
                        NoticeTone::Success,
                        Some(UndoAction::RestoreEntry {
                            media_id,
                            previous: prev,
                        }),
                    );
                }
            }
        }
        AppAction::StartEntry { media_id } => {
            let now = state.bump_clock();
            let today = state.today;
            let settings = state.settings.clone();
            let lang = settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let (prev, title, label, entry) = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.clone();
                    let title = preferred_title(m, lang).to_owned();
                    let max = total_of(m);
                    let mut entry = prev.clone().unwrap_or_else(|| {
                        create_entry_with_defaults(ListStatus::Current, 0, &settings, today, now)
                    });
                    entry.status = ListStatus::Current;
                    normalize_auto_entry(&mut entry, max, &settings, today, now);
                    let label = status_text(entry.status, m.media_type);
                    m.list_entry = Some(entry.clone());
                    (prev, title, label, entry)
                };
                sync_entry_across_caches(state, media_id, Some(&entry));
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::SaveEntry {
                        media_id,
                        entry,
                        rollback: prev.clone(),
                    },
                ) {
                    state.push_toast(
                        format!("Moved to {label}"),
                        title,
                        NoticeTone::Success,
                        Some(UndoAction::RestoreEntry {
                            media_id,
                            previous: prev,
                        }),
                    );
                }
            }
        }
        AppAction::IncrementProgress { media_id } => {
            let now = state.bump_clock();
            let today = state.today;
            let settings = state.settings.clone();
            let lang = settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let outcome = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.clone();
                    let title = preferred_title(m, lang).to_owned();
                    let max = total_of(m);
                    let unit = unit_label(m.media_type);
                    let mut entry = prev.clone().unwrap_or_else(|| {
                        create_entry_with_defaults(ListStatus::Current, 0, &settings, today, now)
                    });
                    let next_prog = match max {
                        Some(limit) => entry.progress.saturating_add(1).min(limit),
                        None => entry.progress.saturating_add(1),
                    };
                    if next_prog == entry.progress && entry.status == ListStatus::Completed {
                        None
                    } else {
                        entry.progress = next_prog;
                        let auto_completed =
                            normalize_auto_entry(&mut entry, max, &settings, today, now);
                        let msg = if auto_completed {
                            format!("{title} marked Completed ({next_prog} {unit})")
                        } else {
                            match max {
                                Some(limit) => {
                                    format!("{title} → {next_prog:02} / {limit:02} {unit}")
                                }
                                None => format!("{title} → {next_prog:02} {unit}"),
                            }
                        };
                        m.list_entry = Some(entry.clone());
                        Some((prev, auto_completed, msg, entry))
                    }
                };
                let Some((prev, auto_completed, msg, entry)) = outcome else {
                    return;
                };
                sync_entry_across_caches(state, media_id, Some(&entry));
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::SaveEntry {
                        media_id,
                        entry,
                        rollback: prev.clone(),
                    },
                ) {
                    state.push_toast(
                        if auto_completed {
                            "Completed"
                        } else {
                            "Progress Updated"
                        },
                        msg,
                        NoticeTone::Success,
                        Some(UndoAction::RestoreEntry {
                            media_id,
                            previous: prev,
                        }),
                    );
                }
            }
        }
        AppAction::DecrementProgress { media_id } => {
            let now = state.bump_clock();
            let lang = state.settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let outcome = {
                    let m = &mut state.media[idx];
                    if let Some(prev) = m.list_entry.clone()
                        && prev.progress > 0
                    {
                        let mut next = prev.clone();
                        next.progress -= 1;
                        next.updated_at = now;
                        let title = preferred_title(m, lang).to_owned();
                        let unit = unit_label(m.media_type);
                        let msg = format!("{title} → {:02} {unit}", next.progress);
                        m.list_entry = Some(next.clone());
                        Some((prev, next, msg))
                    } else {
                        None
                    }
                };
                if let Some((prev, next, msg)) = outcome {
                    sync_entry_across_caches(state, media_id, Some(&next));
                    if queue_mutation(
                        state,
                        effects,
                        crate::api::mutations::RemoteMutation::SaveEntry {
                            media_id,
                            entry: next,
                            rollback: Some(prev.clone()),
                        },
                    ) {
                        state.push_toast(
                            "Progress Updated",
                            msg,
                            NoticeTone::Success,
                            Some(UndoAction::RestoreEntry {
                                media_id,
                                previous: Some(prev),
                            }),
                        );
                    }
                }
            }
        }
        AppAction::CompleteEntry { media_id } => {
            let now = state.bump_clock();
            let today = state.today;
            let settings = state.settings.clone();
            let lang = settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let (prev, title, entry) = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.clone();
                    let title = preferred_title(m, lang).to_owned();
                    let max = total_of(m);
                    let mut entry = prev.clone().unwrap_or_else(|| {
                        create_entry_with_defaults(ListStatus::Completed, 0, &settings, today, now)
                    });
                    entry.status = ListStatus::Completed;
                    normalize_auto_entry(&mut entry, max, &settings, today, now);
                    m.list_entry = Some(entry.clone());
                    (prev, title, entry)
                };
                sync_entry_across_caches(state, media_id, Some(&entry));
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::SaveEntry {
                        media_id,
                        entry,
                        rollback: prev.clone(),
                    },
                ) {
                    state.push_toast(
                        "Completed",
                        title,
                        NoticeTone::Success,
                        Some(UndoAction::RestoreEntry {
                            media_id,
                            previous: prev,
                        }),
                    );
                }
            }
        }
        AppAction::SetEntryStatus { media_id, status } => {
            let now = state.bump_clock();
            let today = state.today;
            let settings = state.settings.clone();
            let lang = settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let (prev, title, label, entry) = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.clone();
                    let title = preferred_title(m, lang).to_owned();
                    let max = total_of(m);
                    let mut entry = prev.clone().unwrap_or_else(|| {
                        create_entry_with_defaults(status, 0, &settings, today, now)
                    });
                    entry.status = status;
                    normalize_auto_entry(&mut entry, max, &settings, today, now);
                    let label = status_text(entry.status, m.media_type);
                    m.list_entry = Some(entry.clone());
                    (prev, title, label, entry)
                };
                sync_entry_across_caches(state, media_id, Some(&entry));
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::SaveEntry {
                        media_id,
                        entry,
                        rollback: prev.clone(),
                    },
                ) {
                    state.push_toast(
                        format!("Moved to {label}"),
                        title,
                        NoticeTone::Success,
                        Some(UndoAction::RestoreEntry {
                            media_id,
                            previous: prev,
                        }),
                    );
                }
            }
        }
        AppAction::SetEntryScore { media_id, score } => {
            let now = state.bump_clock();
            let today = state.today;
            let settings = state.settings.clone();
            let lang = settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let (prev, title, entry) = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.clone();
                    let title = preferred_title(m, lang).to_owned();
                    let mut entry = prev.clone().unwrap_or_else(|| {
                        create_entry_with_defaults(ListStatus::Current, 0, &settings, today, now)
                    });
                    entry.score = score.clamp(0, 100);
                    entry.updated_at = now;
                    m.list_entry = Some(entry.clone());
                    (prev, title, entry)
                };
                sync_entry_across_caches(state, media_id, Some(&entry));
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::SaveEntry {
                        media_id,
                        entry,
                        rollback: prev.clone(),
                    },
                ) {
                    state.push_toast(
                        "Score Updated",
                        title,
                        NoticeTone::Success,
                        Some(UndoAction::RestoreEntry {
                            media_id,
                            previous: prev,
                        }),
                    );
                }
            }
        }
        AppAction::ToggleFavouriteMedia { media_id } => {
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let (rollback_fav, rollback_count, media_type, next_fav, next_count) = {
                    let m = &mut state.media[idx];
                    let rollback_fav = m.is_favourite;
                    let rollback_count = m.favourites;
                    let media_type = m.media_type;
                    m.is_favourite = !m.is_favourite;
                    m.favourites = if m.is_favourite {
                        m.favourites.saturating_add(1)
                    } else {
                        m.favourites.saturating_sub(1)
                    };
                    (
                        rollback_fav,
                        rollback_count,
                        media_type,
                        m.is_favourite,
                        m.favourites,
                    )
                };
                sync_favourite_media_across_caches(state, media_id, next_fav, next_count);
                queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::ToggleFavouriteMedia {
                        media_id,
                        media_type,
                        rollback_fav,
                        rollback_count,
                    },
                );
            }
        }
        AppAction::ToggleFavouriteCharacter { id } => {
            if let Some(ch) = state.characters.iter_mut().find(|c| c.id == id) {
                let rollback_fav = ch.is_favourite;
                let rollback_count = ch.favourites;
                ch.is_favourite = !ch.is_favourite;
                ch.favourites = if ch.is_favourite {
                    ch.favourites.saturating_add(1)
                } else {
                    ch.favourites.saturating_sub(1)
                };
                if let Some(live) = state.character_cache.get_mut(&id) {
                    live.is_favourite = ch.is_favourite;
                    live.favourites = ch.favourites;
                }
                queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::ToggleFavouriteCharacter {
                        id,
                        rollback_fav,
                        rollback_count,
                    },
                );
            } else if let Some(live) = state.character_cache.get_mut(&id) {
                let rollback_fav = live.is_favourite;
                let rollback_count = live.favourites;
                live.is_favourite = !live.is_favourite;
                live.favourites = if live.is_favourite {
                    live.favourites.saturating_add(1)
                } else {
                    live.favourites.saturating_sub(1)
                };
                queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::ToggleFavouriteCharacter {
                        id,
                        rollback_fav,
                        rollback_count,
                    },
                );
            }
        }
        AppAction::ToggleFavouriteStaff { id } => {
            if let Some(st) = state.staff.iter_mut().find(|s| s.id == id) {
                let rollback_fav = st.is_favourite;
                let rollback_count = st.favourites;
                st.is_favourite = !st.is_favourite;
                st.favourites = if st.is_favourite {
                    st.favourites.saturating_add(1)
                } else {
                    st.favourites.saturating_sub(1)
                };
                if let Some(live) = state.staff_cache.get_mut(&id) {
                    live.is_favourite = st.is_favourite;
                    live.favourites = st.favourites;
                }
                queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::ToggleFavouriteStaff {
                        id,
                        rollback_fav,
                        rollback_count,
                    },
                );
            } else if let Some(live) = state.staff_cache.get_mut(&id) {
                let rollback_fav = live.is_favourite;
                let rollback_count = live.favourites;
                live.is_favourite = !live.is_favourite;
                live.favourites = if live.is_favourite {
                    live.favourites.saturating_add(1)
                } else {
                    live.favourites.saturating_sub(1)
                };
                queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::ToggleFavouriteStaff {
                        id,
                        rollback_fav,
                        rollback_count,
                    },
                );
            }
        }
        AppAction::ToggleFavouriteStudio { id } => {
            if let Some(st) = state.studios.iter_mut().find(|s| s.id == id) {
                let rollback_fav = st.is_favourite;
                let rollback_count = st.favourites;
                st.is_favourite = !st.is_favourite;
                st.favourites = if st.is_favourite {
                    st.favourites.saturating_add(1)
                } else {
                    st.favourites.saturating_sub(1)
                };
                for cached in state.studio_cache.values_mut().filter(|c| c.id == id) {
                    cached.is_favourite = st.is_favourite;
                    cached.favourites = st.favourites;
                }
                queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::ToggleFavouriteStudio {
                        id,
                        rollback_fav,
                        rollback_count,
                    },
                );
            } else if let Some((rollback_fav, rollback_count)) = state
                .studio_cache
                .values()
                .find(|c| c.id == id)
                .map(|c| (c.is_favourite, c.favourites))
            {
                let next_fav = !rollback_fav;
                let next_count = if next_fav {
                    rollback_count.saturating_add(1)
                } else {
                    rollback_count.saturating_sub(1)
                };
                for cached in state.studio_cache.values_mut().filter(|c| c.id == id) {
                    cached.is_favourite = next_fav;
                    cached.favourites = next_count;
                }
                queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::ToggleFavouriteStudio {
                        id,
                        rollback_fav,
                        rollback_count,
                    },
                );
            }
        }
        AppAction::JumpToBrowseGenre { media_type, genre } => {
            state.browse_media_type = media_type;
            state.browse_filters.clear();
            state.browse_filters.genres = vec![genre];
            state.browse_page = 1;
            let target_y = state.nav.navigate_top_level(Route::Browse, 0.0);
            effects.push(AppEffect::ScrollToY(target_y));
            queue_browse_fetch(state, effects);
        }
        AppAction::JumpToBrowseCountry {
            media_type,
            country,
        } => {
            state.browse_media_type = media_type;
            state.browse_filters.clear();
            state.browse_filters.country = Some(country);
            state.browse_page = 1;
            let target_y = state.nav.navigate_top_level(Route::Browse, 0.0);
            effects.push(AppEffect::ScrollToY(target_y));
            queue_browse_fetch(state, effects);
        }
        AppAction::JumpToBrowseSource { media_type, source } => {
            state.browse_media_type = media_type;
            state.browse_filters.clear();
            state.browse_filters.source = Some(source);
            state.browse_page = 1;
            let target_y = state.nav.navigate_top_level(Route::Browse, 0.0);
            effects.push(AppEffect::ScrollToY(target_y));
            queue_browse_fetch(state, effects);
        }
        AppAction::OpenEditEntry {
            media_id,
            return_focus,
        } => {
            if let Some(m) = state.find_media(media_id) {
                let draft = match &m.list_entry {
                    Some(e) => EditEntryDraft {
                        media_id,
                        is_new: false,
                        status: e.status,
                        progress: e.progress,
                        progress_volumes: e.progress_volumes,
                        score: e.score,
                        repeat: e.repeat,
                        private: e.private,
                        started_at: e.started_at,
                        completed_at: e.completed_at,
                        notes: e.notes.clone(),
                    },
                    None => EditEntryDraft {
                        media_id,
                        is_new: true,
                        status: ListStatus::Current,
                        progress: 0,
                        progress_volumes: 0,
                        score: 0,
                        repeat: 0,
                        private: state.settings.default_private,
                        started_at: None,
                        completed_at: None,
                        notes: String::new(),
                    },
                };
                state.edit_draft = Some(draft);
                state.open_overlay(Overlay::EditEntry { media_id }, return_focus);
            }
        }
        AppAction::UpdateEditDraft(draft) => {
            state.edit_draft = Some(draft);
        }
        AppAction::SaveEditEntry => {
            let Some(draft) = state.edit_draft.take() else {
                return;
            };
            let now = state.bump_clock();
            let today = state.today;
            let settings = state.settings.clone();
            let lang = settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, draft.media_id) {
                let (prev, title, entry) = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.clone();
                    let title = preferred_title(m, lang).to_owned();
                    let max = total_of(m);
                    let mut entry = MediaListEntry {
                        id: prev.as_ref().and_then(|e| e.id),
                        status: draft.status,
                        progress: draft.progress.max(0),
                        progress_volumes: draft.progress_volumes.max(0),
                        score: draft.score.clamp(0, 100),
                        repeat: draft.repeat.max(0),
                        private: draft.private,
                        started_at: draft.started_at,
                        completed_at: draft.completed_at,
                        updated_at: now,
                        notes: truncate_utf8_bytes(&draft.notes, MAX_ENTRY_NOTES_BYTES).to_owned(),
                    };
                    if let Some(limit) = max {
                        entry.progress = entry.progress.min(limit);
                    }
                    normalize_auto_entry(&mut entry, max, &settings, today, now);
                    m.list_entry = Some(entry.clone());
                    (prev, title, entry)
                };
                sync_entry_across_caches(state, draft.media_id, Some(&entry));
                if queue_mutation(
                    state,
                    effects,
                    crate::api::mutations::RemoteMutation::SaveEntry {
                        media_id: draft.media_id,
                        entry,
                        rollback: prev.clone(),
                    },
                ) {
                    state.push_toast(
                        "Entry Saved",
                        title,
                        NoticeTone::Success,
                        Some(UndoAction::RestoreEntry {
                            media_id: draft.media_id,
                            previous: prev,
                        }),
                    );
                }
            }
            if let Some(slot) = state.close_overlay() {
                effects.push(AppEffect::RestoreFocus(slot));
            }
        }
        AppAction::RemoveEntry { media_id } => {
            let lang = state.settings.title_lang;
            if let Some(idx) = ensure_media_in_library(state, media_id) {
                let (prev, title, media_type) = {
                    let m = &mut state.media[idx];
                    let prev = m.list_entry.take();
                    let title = preferred_title(m, lang).to_owned();
                    (prev, title, m.media_type)
                };
                if let Some(ref prev_entry) = prev {
                    sync_entry_across_caches(state, media_id, None);
                    let ok = if let Some(entry_id) = prev_entry.id {
                        queue_mutation(
                            state,
                            effects,
                            crate::api::mutations::RemoteMutation::DeleteEntry {
                                media_id,
                                entry_id,
                                media_type,
                                rollback: prev_entry.clone(),
                            },
                        )
                    } else {
                        state
                            .pending_delete_after_save
                            .insert(media_id, prev_entry.clone());
                        true
                    };
                    if ok {
                        state.push_toast(
                            "Entry Removed",
                            title,
                            NoticeTone::Warning,
                            Some(UndoAction::RestoreEntry {
                                media_id,
                                previous: prev,
                            }),
                        );
                    }
                }
            }
            if matches!(state.overlay, Some(Overlay::EditEntry { media_id: id }) if id == media_id)
                && let Some(slot) = state.close_overlay()
            {
                effects.push(AppEffect::RestoreFocus(slot));
            }
        }

        _ => unreachable!(),
    }
}
