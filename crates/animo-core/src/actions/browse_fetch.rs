//! Browse pagination, live dossier fetches, and Feed loading handlers.

use crate::model::{MediaStatus, MediaType, NoticeTone};
use crate::state::AppState;

use super::{AppAction, AppEffect};

pub(super) fn handle(state: &mut AppState, action: AppAction, effects: &mut Vec<AppEffect>) {
    match action {
        // Browse controls
        AppAction::SetBrowseMediaType(mt) => {
            state.browse_media_type = mt;
            state.browse_filters.format = None;
            state.browse_filters.season = if mt == MediaType::Anime {
                Some(state.today.current_season())
            } else {
                None
            };
            state.browse_filters.year = if mt == MediaType::Anime {
                Some(state.today.year)
            } else {
                None
            };
            state.browse_filters.status = if mt == MediaType::Anime {
                Some(MediaStatus::Releasing)
            } else {
                None
            };
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseQuery(q) => {
            state.browse_filters.query = q;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseSort(sort) => {
            state.browse_filters.sort = sort;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::ToggleBrowseGenre(genre) => {
            if let Some(pos) = state
                .browse_filters
                .genres
                .iter()
                .position(|g| g.eq_ignore_ascii_case(&genre))
            {
                state.browse_filters.genres.remove(pos);
            } else {
                state.browse_filters.genres.push(genre);
            }
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseYear(year) => {
            state.browse_filters.year = year;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseSeason(season) => {
            state.browse_filters.season = season;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseFormat(fmt) => {
            state.browse_filters.format = fmt;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseStatus(st) => {
            state.browse_filters.status = st;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseCountry(country) => {
            state.browse_filters.country = country;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseSource(src) => {
            state.browse_filters.source = src;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseListMode(mode) => {
            state.browse_filters.list_mode = mode;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseLicensedOnly(on) => {
            state.browse_filters.licensed_only = on;
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowseMinScore(score) => {
            state.browse_filters.min_score = score.clamp(0, 90);
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::ClearBrowseFilters => {
            state.browse_filters.clear();
            state.browse_page = 1;
            queue_browse_fetch(state, effects);
        }
        AppAction::SetBrowsePage(page) => {
            let next = page.max(1);
            if next != state.browse_page || !state.browse_live_active {
                state.browse_page = next;
                effects.push(AppEffect::ScrollToY(0.0));
                queue_browse_fetch(state, effects);
            }
        }
        AppAction::RequestBrowsePage => {
            queue_browse_fetch(state, effects);
        }
        AppAction::ApplyBrowsePage {
            cache_key,
            items,
            page_info,
            rate_limit,
        } => {
            state.rate_limit = rate_limit;
            state.end_in_flight(&format!("browse|{cache_key}"));
            state
                .browse_fetched_at
                .insert(cache_key.clone(), crate::cache::unix_now_secs());
            if state.browse_cache_key(state.browse_page) == cache_key {
                state.browse_loading = false;
                state.browse_cache_insert(cache_key, items.clone(), page_info);
                state.browse_live_items = items;
                state.browse_page_info = page_info;
                state.browse_live_active = true;
            } else {
                state.browse_cache_insert(cache_key, items, page_info);
            }
        }
        AppAction::BrowseFetchFailed { cache_key, message } => {
            state.end_in_flight(&format!("browse|{cache_key}"));
            if state.browse_cache_key(state.browse_page) == cache_key {
                state.browse_loading = false;
                state.push_toast("Browse Fetch Failed", message, NoticeTone::Warning, None);
            }
        }
        AppAction::FetchMediaDetail { media_id } => {
            if !state.settings.offline_read_only
                && state.host_online
                && state.begin_in_flight(format!("detail|{media_id}"))
            {
                state.detail_loading_id = Some(media_id);
                state.detail_error = None;
                effects.push(AppEffect::FetchMediaDetail { media_id });
            }
        }
        AppAction::ApplyMediaDetail {
            media_id,
            mut data,
            rate_limit,
        } => {
            state.rate_limit = rate_limit;
            state.end_in_flight(&format!("detail|{media_id}"));
            if state.detail_loading_id == Some(media_id) {
                state.detail_loading_id = None;
            }
            if state.detail_error.as_ref().is_some_and(|(id, _)| *id == media_id) {
                state.detail_error = None;
            }
            if let Some(m) = state.media.iter_mut().find(|m| m.id == media_id)
                && !data.tags.is_empty()
            {
                m.tags = data.tags.clone();
            }
            for rel in &mut data.relations {
                if let Some(lm) = state.media.iter().find(|m| m.id == rel.media.id) {
                    rel.media.list_entry = lm.list_entry.clone();
                }
            }
            for rec in &mut data.recommendations {
                if let Some(lm) = state.media.iter().find(|m| m.id == rec.id) {
                    rec.list_entry = lm.list_entry.clone();
                }
            }
            state
                .detail_fetched_at
                .insert(media_id, crate::cache::unix_now_secs());
            state.detail_cache_insert(media_id, data);
        }
        AppAction::MediaDetailFailed { media_id, message } => {
            state.end_in_flight(&format!("detail|{media_id}"));
            if state.detail_loading_id == Some(media_id) {
                state.detail_loading_id = None;
            }
            state.detail_error = Some((media_id, message));
        }
        AppAction::FetchCharacterDetail { id } => {
            if !state.settings.offline_read_only
                && state.host_online
                && state.begin_in_flight(format!("char|{id}"))
            {
                state.character_loading_id = Some(id);
                state.character_error = None;
                effects.push(AppEffect::FetchCharacterDetail { id });
            }
        }
        AppAction::ApplyCharacterDetail {
            id,
            data,
            rate_limit,
        } => {
            state.rate_limit = rate_limit;
            state.end_in_flight(&format!("char|{id}"));
            if state.character_loading_id == Some(id) {
                state.character_loading_id = None;
            }
            if state
                .character_error
                .as_ref()
                .is_some_and(|(eid, _)| *eid == id)
            {
                state.character_error = None;
            }
            state
                .character_fetched_at
                .insert(id, crate::cache::unix_now_secs());
            state.character_cache_insert(id, data);
        }
        AppAction::CharacterDetailFailed { id, message } => {
            state.end_in_flight(&format!("char|{id}"));
            if state.character_loading_id == Some(id) {
                state.character_loading_id = None;
            }
            state.character_error = Some((id, message));
        }
        AppAction::FetchStaffDetail { id } => {
            if !state.settings.offline_read_only
                && state.host_online
                && state.begin_in_flight(format!("staff|{id}"))
            {
                state.staff_loading_id = Some(id);
                state.staff_error = None;
                effects.push(AppEffect::FetchStaffDetail { id });
            }
        }
        AppAction::ApplyStaffDetail {
            id,
            data,
            rate_limit,
        } => {
            state.rate_limit = rate_limit;
            state.end_in_flight(&format!("staff|{id}"));
            if state.staff_loading_id == Some(id) {
                state.staff_loading_id = None;
            }
            if state
                .staff_error
                .as_ref()
                .is_some_and(|(eid, _)| *eid == id)
            {
                state.staff_error = None;
            }
            state
                .staff_fetched_at
                .insert(id, crate::cache::unix_now_secs());
            state.staff_cache_insert(id, data);
        }
        AppAction::StaffDetailFailed { id, message } => {
            state.end_in_flight(&format!("staff|{id}"));
            if state.staff_loading_id == Some(id) {
                state.staff_loading_id = None;
            }
            state.staff_error = Some((id, message));
        }
        AppAction::FetchFeed => {
            if let crate::api::auth::AuthStatus::SignedIn { viewer_id, .. } = state.auth_status
                && !state.settings.offline_read_only
                && state.host_online
                && state.begin_in_flight(format!("feed|{viewer_id}"))
            {
                state.feed_loading = true;
                state.feed_error = None;
                effects.push(AppEffect::FetchFeed {
                    viewer_id,
                    title_lang: state.settings.title_lang,
                });
            }
        }
        AppAction::ApplyFeed { items, rate_limit } => {
            state.rate_limit = rate_limit;
            state.in_flight_requests.retain(|k| !k.starts_with("feed|"));
            state.feed_loading = false;
            state.feed_live_loaded = true;
            state.feed_error = None;
            state.feed_fetched_at = Some(crate::cache::unix_now_secs());
            state.feed = items;
        }
        AppAction::FeedFetchFailed(msg) => {
            state.in_flight_requests.retain(|k| !k.starts_with("feed|"));
            state.feed_loading = false;
            state.feed_error = Some(msg);
        }

        _ => unreachable!(),
    }
}

pub(super) fn queue_browse_fetch(state: &mut AppState, effects: &mut Vec<AppEffect>) {
    if state.settings.offline_read_only {
        return;
    }
    let key = state.browse_cache_key(state.browse_page);
    if let Some((items, info)) = state.browse_cache_get(&key) {
        state.browse_live_items = items;
        state.browse_page_info = info;
        state.browse_live_active = true;
        state.browse_loading = false;
        if let Some(&ts) = state.browse_fetched_at.get(&key) {
            let decision = crate::cache::evaluate_swr_refresh(
                ts,
                crate::cache::unix_now_secs(),
                crate::cache::TTL_BROWSE_SECS,
                state.rate_limit.remaining,
            );
            if matches!(
                decision,
                crate::cache::RefreshDecision::Fresh
                    | crate::cache::RefreshDecision::ServeStale
                    | crate::cache::RefreshDecision::Paused
            ) {
                return;
            }
        } else {
            return;
        }
    }
    if state.rate_limit.remaining <= 2 {
        state.push_toast(
            "Rate Limit Pause",
            "Waiting for AniList API quota to reset before fetching next page.",
            NoticeTone::Warning,
            None,
        );
        return;
    }
    let in_flight_key = format!("browse|{key}");
    if state.is_in_flight(&in_flight_key) {
        return;
    }
    // `rune::Latest` supersedes any older Browse request silently, so drop previous `browse|*`
    // keys to prevent cancelled queries from leaking in `in_flight_requests`.
    state.in_flight_requests.retain(|k| !k.starts_with("browse|"));
    state.begin_in_flight(in_flight_key);
    state.browse_loading = true;
    effects.push(AppEffect::FetchBrowsePage {
        cache_key: key,
        media_type: state.browse_media_type,
        filters: state.browse_filters.clone(),
        page: state.browse_page,
        per_page: crate::model::BROWSE_PER_PAGE,
    });
}
