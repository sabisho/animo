//! Typed UI-to-Core command contract (`AppAction`) and Core-to-UI instructions (`AppEffect`).
//!
//! Every skin / design-language crate interacts with `animo-core` through [`dispatch`].

mod browse_fetch;
mod list_mutations;
mod mutation_sync;
mod session;

const MAX_CUSTOM_LISTS: usize = 50;

use crate::model::{
    BrowseListMode, BrowseSort, DensityChoice, EditEntryDraft, FeedItem, FeedTab, ListSort,
    ListStatus, MediaFormat, MediaSeason, MediaStatus, MediaType, NoticeTone, Overlay, ScoreFormat,
    SettingsTab, ThemeChoice, TitleLang, UndoAction, WeekdayKey,
};
use crate::router::{DetailTab, Route};
use crate::state::AppState;

const MAX_CUSTOM_LIST_NAME_CHARS: usize = 64;
const MAX_ENTRY_NOTES_BYTES: usize = 4096;
const MAX_ACTIVITY_TEXT_BYTES: usize = 2048;

fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Logical UI control slot that can receive focus return after an overlay closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusSlot {
    CatalogSearchTrigger,
    EditCard(i32),
    Custom(&'static str),
}

/// Commands emitted by any UI crate into `animo-core`.
#[derive(Clone, Debug, PartialEq)]
pub enum AppAction {
    NavigateTopLevel {
        route: Route,
        current_scroll_y: f32,
    },
    OpenDossier {
        route: Route,
        current_scroll_y: f32,
    },
    GoBack,
    RecordScroll {
        offset_y: f32,
    },
    SelectDetailTab(DetailTab),
    OpenOverlay {
        overlay: Overlay,
        return_focus: Option<FocusSlot>,
    },
    CloseOverlay,
    ToggleTheme {
        currently_dark: bool,
    },

    // My List controls
    SetListMediaType(MediaType),
    SetListStatus(ListStatus),
    SetListQuery(String),
    SetListSort(ListSort),
    SetListPage(u32),
    SetStudioPage(u32),
    SetStudioSort(crate::model::StudioSort),
    ToggleStudioMainOnly,
    FetchStudioDetail {
        id: i32,
        page: u32,
    },
    ApplyStudioDetail {
        cache_key: String,
        id: i32,
        data: crate::model::StudioDetailData,
        rate_limit: crate::api::RateLimitState,
    },
    StudioDetailFailed {
        id: i32,
        cache_key: String,
        message: String,
    },
    OpenExternalUrl(String),
    SetStatsFavsPage(u32),
    SetDetailRecsPage(u32),

    // Browse controls
    SetBrowseMediaType(MediaType),
    SetBrowseQuery(String),
    SetBrowseSort(BrowseSort),
    ToggleBrowseGenre(String),
    SetBrowseYear(Option<i32>),
    SetBrowseSeason(Option<MediaSeason>),
    SetBrowseFormat(Option<MediaFormat>),
    SetBrowseStatus(Option<MediaStatus>),
    SetBrowseCountry(Option<String>),
    SetBrowseSource(Option<String>),
    SetBrowseListMode(BrowseListMode),
    SetBrowseLicensedOnly(bool),
    SetBrowseMinScore(i32),
    ClearBrowseFilters,
    SetBrowsePage(u32),
    RequestBrowsePage,
    ApplyBrowsePage {
        cache_key: String,
        items: Vec<crate::model::Media>,
        page_info: crate::model::PageInfo,
        rate_limit: crate::api::RateLimitState,
    },
    BrowseFetchFailed {
        cache_key: String,
        message: String,
    },
    FetchMediaDetail {
        media_id: i32,
    },
    ApplyMediaDetail {
        media_id: i32,
        data: crate::model::MediaDetailData,
        rate_limit: crate::api::RateLimitState,
    },
    MediaDetailFailed {
        media_id: i32,
        message: String,
    },
    FetchCharacterDetail {
        id: i32,
    },
    ApplyCharacterDetail {
        id: i32,
        data: crate::model::CharacterDetailData,
        rate_limit: crate::api::RateLimitState,
    },
    CharacterDetailFailed {
        id: i32,
        message: String,
    },
    FetchStaffDetail {
        id: i32,
    },
    ApplyStaffDetail {
        id: i32,
        data: crate::model::StaffDetailData,
        rate_limit: crate::api::RateLimitState,
    },
    StaffDetailFailed {
        id: i32,
        message: String,
    },
    FetchFeed,
    ApplyFeed {
        items: Vec<FeedItem>,
        rate_limit: crate::api::RateLimitState,
    },
    FeedFetchFailed(String),

    // Dossier Catalog Search overlay
    SetCatalogSearchQuery(String),
    SetCatalogSearchType(Option<MediaType>),

    // List entry mutations (optimistic + undo toast + normalize_auto_entry)
    AddToPlanning {
        media_id: i32,
    },
    StartEntry {
        media_id: i32,
    },
    IncrementProgress {
        media_id: i32,
    },
    DecrementProgress {
        media_id: i32,
    },
    CompleteEntry {
        media_id: i32,
    },
    SetEntryStatus {
        media_id: i32,
        status: ListStatus,
    },
    SetEntryScore {
        media_id: i32,
        score: i32,
    },
    ToggleFavouriteMedia {
        media_id: i32,
    },
    ToggleFavouriteCharacter {
        id: i32,
    },
    ToggleFavouriteStaff {
        id: i32,
    },
    ToggleFavouriteStudio {
        id: i32,
    },
    JumpToBrowseGenre {
        media_type: MediaType,
        genre: String,
    },
    JumpToBrowseCountry {
        media_type: MediaType,
        country: String,
    },
    JumpToBrowseSource {
        media_type: MediaType,
        source: String,
    },
    OpenEditEntry {
        media_id: i32,
        return_focus: Option<FocusSlot>,
    },
    UpdateEditDraft(EditEntryDraft),
    SaveEditEntry,
    RemoveEntry {
        media_id: i32,
    },

    // Schedule, Stats, Feed, Settings
    SetScheduleDay(WeekdayKey),
    SetScheduleMyListOnly(bool),
    SetStatsMediaType(MediaType),
    SetFeedTab(FeedTab),
    MarkAllFeedRead,
    ToggleFeedLike {
        id: u64,
    },
    PostActivity {
        text: String,
    },
    SetSettingsTab(SettingsTab),
    SetTitleLang(TitleLang),
    SetScoreFormat(ScoreFormat),
    SetThemeChoice(ThemeChoice),
    SetDensityChoice(DensityChoice),
    ToggleDefaultPrivate,
    ToggleAutoStartDate,
    ToggleAutoComplete,
    ToggleReducedMotion,
    ToggleWeekStartsSunday,
    ToggleOfflineReadOnly,
    ToggleNotifyAiring,
    ToggleNotifySocial,
    ToggleFollowersOnlyFeed,
    ToggleHideSpoilersDefault,
    ToggleShowAdultContent,
    ResetSettingsDefaults,
    AddCustomList {
        name: String,
    },
    ToggleCustomListPublic {
        index: usize,
    },
    ConfirmDeleteCustomList {
        index: usize,
    },
    UpdateRateLimit(crate::api::RateLimitState),
    SetHostOnline(bool),
    ClearCache,
    StartLoopbackSignIn,
    CancelSignIn,
    AuthSucceeded {
        username: String,
        viewer_id: i32,
        avatar_url: Option<String>,
        from_restore: bool,
    },
    AuthFailed(String),
    SyncAccountData,
    ApplySyncedList {
        media_type: MediaType,
        items: Vec<crate::model::Media>,
        custom_list_names: Vec<String>,
        rate_limit: crate::api::RateLimitState,
        from_cache: bool,
    },
    SyncFailed {
        message: String,
        unauthorized: bool,
    },
    SignOut,

    // Remote mutation reconciliation & toast timers
    MutationSucceeded(crate::api::mutations::MutationResult),
    MutationFailed {
        mutation: crate::api::mutations::RemoteMutation,
        message: String,
        unauthorized: bool,
    },
    TickToasts {
        dt_secs: f32,
    },

    // Toasts
    PushToast {
        title: String,
        message: String,
        tone: NoticeTone,
        undo: Option<UndoAction>,
    },
    DismissToast {
        id: u64,
    },
    UndoToast {
        id: u64,
    },
    RetryToast {
        id: u64,
    },
}

/// Side-effect instructions returned by [`dispatch`] for the active UI shell/host to execute.
#[derive(Clone, Debug, PartialEq)]
pub enum AppEffect {
    ScrollToY(f32),
    RestoreFocus(FocusSlot),
    PersistSettings,
    PersistSyncedList {
        media_type: MediaType,
    },
    ClearCache,
    OpenExternalUrl(String),
    StartLoopbackAuth,
    SyncAccountData { viewer_id: i32 },
    ExecuteMutation(crate::api::mutations::RemoteMutation),
    FetchBrowsePage {
        cache_key: String,
        media_type: MediaType,
        filters: crate::model::BrowseFilters,
        page: u32,
        per_page: u32,
    },
    FetchMediaDetail {
        media_id: i32,
    },
    FetchCharacterDetail {
        id: i32,
    },
    FetchStaffDetail {
        id: i32,
    },
    FetchStudioDetail {
        cache_key: String,
        id: i32,
        page: u32,
        sort: crate::model::StudioSort,
        main_only: bool,
    },
    FetchFeed {
        viewer_id: i32,
        title_lang: TitleLang,
    },
    DeleteStoredToken,
    DeleteSyncedLists,
}


/// Executes a typed [`AppAction`] against [`AppState`] and returns the resulting [`AppEffect`]s.
pub fn dispatch(state: &mut AppState, action: AppAction) -> Vec<AppEffect> {
    let mut effects = Vec::new();
    match action {
        AppAction::NavigateTopLevel {
            route,
            current_scroll_y,
        } => {
            if !route.is_dossier() {
                let target_y = state.nav.navigate_top_level(route, current_scroll_y);
                effects.push(AppEffect::ScrollToY(target_y));
                if route == Route::Browse
                    && !state.browse_live_active
                    && !state.browse_loading
                {
                    browse_fetch::queue_browse_fetch(state, &mut effects);
                }
                if route == Route::Feed
                    && let crate::api::auth::AuthStatus::SignedIn { viewer_id, .. } =
                        state.auth_status
                    && !state.feed_live_loaded
                    && !state.feed_loading
                    && !state.settings.offline_read_only
                    && state.host_online
                {
                    state.feed_loading = true;
                    state.feed_error = None;
                    effects.push(AppEffect::FetchFeed {
                        viewer_id,
                        title_lang: state.settings.title_lang,
                    });
                }
            }
        }
        AppAction::OpenDossier {
            route,
            current_scroll_y,
        } => {
            if route.is_dossier() {
                state.studio_page = 1;
                state.detail_recs_page = 1;
                state.nav.push_dossier(route, current_scroll_y);
                effects.push(AppEffect::ScrollToY(0.0));
                let is_live_ctx = matches!(
                    state.auth_status,
                    crate::api::auth::AuthStatus::SignedIn { .. }
                );
                match route {
                    Route::Detail { media_id }
                        if !state.settings.offline_read_only
                            && state.host_online
                            && (is_live_ctx || media_id > 1000) =>
                    {
                        let status = state.find_media(media_id).map(|m| m.status);
                        let ttl = crate::cache::detail_ttl_secs(status);
                        let needs_fetch = !state.detail_cache.contains_key(&media_id)
                            || state.detail_fetched_at.get(&media_id).is_some_and(|&ts| {
                                crate::cache::evaluate_swr_refresh(
                                    ts,
                                    crate::cache::unix_now_secs(),
                                    ttl,
                                    state.rate_limit.remaining,
                                ) == crate::cache::RefreshDecision::Revalidate
                            });
                        if needs_fetch && state.begin_in_flight(format!("detail|{media_id}")) {
                            if !state.detail_cache.contains_key(&media_id) {
                                state.detail_loading_id = Some(media_id);
                            }
                            state.detail_error = None;
                            effects.push(AppEffect::FetchMediaDetail { media_id });
                        }
                    }
                    Route::Character { id }
                        if !state.settings.offline_read_only
                            && state.host_online
                            && (is_live_ctx || id > 1000) =>
                    {
                        let needs_fetch = !state.character_cache.contains_key(&id)
                            || state.character_fetched_at.get(&id).is_some_and(|&ts| {
                                crate::cache::evaluate_swr_refresh(
                                    ts,
                                    crate::cache::unix_now_secs(),
                                    crate::cache::TTL_ENTITY_SECS,
                                    state.rate_limit.remaining,
                                ) == crate::cache::RefreshDecision::Revalidate
                            });
                        if needs_fetch && state.begin_in_flight(format!("char|{id}")) {
                            if !state.character_cache.contains_key(&id) {
                                state.character_loading_id = Some(id);
                            }
                            state.character_error = None;
                            effects.push(AppEffect::FetchCharacterDetail { id });
                        }
                    }
                    Route::Staff { id }
                        if !state.settings.offline_read_only
                            && state.host_online
                            && (is_live_ctx || id > 1000) =>
                    {
                        let needs_fetch = !state.staff_cache.contains_key(&id)
                            || state.staff_fetched_at.get(&id).is_some_and(|&ts| {
                                crate::cache::evaluate_swr_refresh(
                                    ts,
                                    crate::cache::unix_now_secs(),
                                    crate::cache::TTL_ENTITY_SECS,
                                    state.rate_limit.remaining,
                                ) == crate::cache::RefreshDecision::Revalidate
                            });
                        if needs_fetch && state.begin_in_flight(format!("staff|{id}")) {
                            if !state.staff_cache.contains_key(&id) {
                                state.staff_loading_id = Some(id);
                            }
                            state.staff_error = None;
                            effects.push(AppEffect::FetchStaffDetail { id });
                        }
                    }
                    Route::Studio { id }
                        if !state.settings.offline_read_only
                            && state.host_online
                            && (is_live_ctx || id > 1000) =>
                    {
                        let cache_key = state.studio_cache_key(id, 1);
                        let needs_fetch = !state.studio_cache.contains_key(&cache_key)
                            || state.studio_fetched_at.get(&cache_key).is_some_and(|&ts| {
                                crate::cache::evaluate_swr_refresh(
                                    ts,
                                    crate::cache::unix_now_secs(),
                                    crate::cache::TTL_ENTITY_SECS,
                                    state.rate_limit.remaining,
                                ) == crate::cache::RefreshDecision::Revalidate
                            });
                        if needs_fetch && state.begin_in_flight(format!("studio|{cache_key}")) {
                            if !state.studio_cache.contains_key(&cache_key) {
                                state.studio_loading_key = Some(cache_key.clone());
                            }
                            state.studio_error = None;
                            effects.push(AppEffect::FetchStudioDetail {
                                cache_key,
                                id,
                                page: 1,
                                sort: state.studio_sort,
                                main_only: state.studio_main_only,
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        AppAction::GoBack => {
            if let Some(restored_y) = state.nav.pop() {
                effects.push(AppEffect::ScrollToY(restored_y));
            }
        }
        AppAction::RecordScroll { offset_y } => {
            state.nav.record_scroll(offset_y);
        }
        AppAction::SelectDetailTab(tab) => {
            state.nav.detail_tab = tab;
            if let Route::Detail { media_id } = state.nav.current
                && !state.settings.offline_read_only
                && state.host_online
                && !state.detail_cache.contains_key(&media_id)
                && state.detail_loading_id != Some(media_id)
                && (matches!(state.auth_status, crate::api::auth::AuthStatus::SignedIn { .. })
                    || media_id > 1000)
                && state.begin_in_flight(format!("detail|{media_id}"))
            {
                state.detail_loading_id = Some(media_id);
                state.detail_error = None;
                effects.push(AppEffect::FetchMediaDetail { media_id });
            }
        }
        AppAction::OpenOverlay {
            overlay,
            return_focus,
        } => {
            state.open_overlay(overlay, return_focus);
        }
        AppAction::CloseOverlay => {
            if let Some(slot) = state.close_overlay() {
                effects.push(AppEffect::RestoreFocus(slot));
            }
        }
        AppAction::ToggleTheme { currently_dark } => {
            state.settings.theme = state.settings.theme.toggled_from(currently_dark);
            effects.push(AppEffect::PersistSettings);
        }

        // My List controls
        AppAction::SetListMediaType(mt) => {
            state.list_media_type = mt;
            state.list_page = 1;
        }
        AppAction::SetListStatus(status) => {
            state.list_status = status;
            state.list_page = 1;
        }
        AppAction::SetListQuery(q) => {
            state.list_query = q;
            state.list_page = 1;
        }
        AppAction::SetListSort(sort) => {
            state.list_sort = sort;
            state.list_page = 1;
        }
        AppAction::SetListPage(page) => {
            state.list_page = page.max(1);
            effects.push(AppEffect::ScrollToY(0.0));
        }
        AppAction::SetStudioPage(page) => {
            state.studio_page = page.max(1);
            effects.push(AppEffect::ScrollToY(0.0));
            if let Route::Studio { id } = state.nav.current
                && !state.settings.offline_read_only
                && state.host_online
                && (matches!(state.auth_status, crate::api::auth::AuthStatus::SignedIn { .. })
                    || id > 1000)
            {
                let cache_key = state.studio_cache_key(id, state.studio_page);
                if !state.studio_cache.contains_key(&cache_key)
                    && state.begin_in_flight(format!("studio|{cache_key}"))
                {
                    state.studio_loading_key = Some(cache_key.clone());
                    state.studio_error = None;
                    effects.push(AppEffect::FetchStudioDetail {
                        cache_key,
                        id,
                        page: state.studio_page,
                        sort: state.studio_sort,
                        main_only: state.studio_main_only,
                    });
                }
            }
        }
        AppAction::SetStudioSort(sort) => {
            state.studio_sort = sort;
            state.studio_page = 1;
            if let Route::Studio { id } = state.nav.current
                && !state.settings.offline_read_only
                && state.host_online
                && (matches!(state.auth_status, crate::api::auth::AuthStatus::SignedIn { .. })
                    || id > 1000)
            {
                let cache_key = state.studio_cache_key(id, 1);
                if !state.studio_cache.contains_key(&cache_key)
                    && state.begin_in_flight(format!("studio|{cache_key}"))
                {
                    state.studio_loading_key = Some(cache_key.clone());
                    state.studio_error = None;
                    effects.push(AppEffect::FetchStudioDetail {
                        cache_key,
                        id,
                        page: 1,
                        sort: state.studio_sort,
                        main_only: state.studio_main_only,
                    });
                }
            }
        }
        AppAction::ToggleStudioMainOnly => {
            state.studio_main_only = !state.studio_main_only;
            state.studio_page = 1;
            if let Route::Studio { id } = state.nav.current
                && !state.settings.offline_read_only
                && state.host_online
                && (matches!(state.auth_status, crate::api::auth::AuthStatus::SignedIn { .. })
                    || id > 1000)
            {
                let cache_key = state.studio_cache_key(id, 1);
                if !state.studio_cache.contains_key(&cache_key)
                    && state.begin_in_flight(format!("studio|{cache_key}"))
                {
                    state.studio_loading_key = Some(cache_key.clone());
                    state.studio_error = None;
                    effects.push(AppEffect::FetchStudioDetail {
                        cache_key,
                        id,
                        page: 1,
                        sort: state.studio_sort,
                        main_only: state.studio_main_only,
                    });
                }
            }
        }
        AppAction::FetchStudioDetail { id, page } => {
            if !state.settings.offline_read_only && state.host_online {
                let cache_key = state.studio_cache_key(id, page);
                if state.begin_in_flight(format!("studio|{cache_key}")) {
                    state.studio_loading_key = Some(cache_key.clone());
                    state.studio_error = None;
                    effects.push(AppEffect::FetchStudioDetail {
                        cache_key,
                        id,
                        page: page.max(1),
                        sort: state.studio_sort,
                        main_only: state.studio_main_only,
                    });
                }
            }
        }
        AppAction::ApplyStudioDetail {
            cache_key,
            id,
            data,
            rate_limit,
        } => {
            state.rate_limit = rate_limit;
            state.end_in_flight(&format!("studio|{cache_key}"));
            if state.studio_loading_key.as_deref() == Some(cache_key.as_str()) {
                state.studio_loading_key = None;
            }
            if state.studio_error.as_ref().is_some_and(|(eid, _)| *eid == id) {
                state.studio_error = None;
            }
            state
                .studio_fetched_at
                .insert(cache_key.clone(), crate::cache::unix_now_secs());
            state.studio_cache_insert(cache_key, data);
        }
        AppAction::StudioDetailFailed {
            id,
            cache_key,
            message,
        } => {
            state.end_in_flight(&format!("studio|{cache_key}"));
            if state.studio_loading_key.as_deref() == Some(cache_key.as_str()) {
                state.studio_loading_key = None;
            }
            state.studio_error = Some((id, message));
        }
        AppAction::OpenExternalUrl(url) => {
            if crate::api::is_safe_https_url(&url) {
                effects.push(AppEffect::OpenExternalUrl(url));
            }
        }
        AppAction::SetStatsFavsPage(page) => {
            state.stats_favs_page = page.max(1);
        }
        AppAction::SetDetailRecsPage(page) => {
            state.detail_recs_page = page.max(1);
        }

        action @ (AppAction::SetBrowseMediaType(_)
        | AppAction::SetBrowseQuery(_)
        | AppAction::SetBrowseSort(_)
        | AppAction::ToggleBrowseGenre(_)
        | AppAction::SetBrowseYear(_)
        | AppAction::SetBrowseSeason(_)
        | AppAction::SetBrowseFormat(_)
        | AppAction::SetBrowseStatus(_)
        | AppAction::SetBrowseCountry(_)
        | AppAction::SetBrowseSource(_)
        | AppAction::SetBrowseListMode(_)
        | AppAction::SetBrowseLicensedOnly(_)
        | AppAction::SetBrowseMinScore(_)
        | AppAction::ClearBrowseFilters
        | AppAction::SetBrowsePage(_)
        | AppAction::RequestBrowsePage
        | AppAction::ApplyBrowsePage { .. }
        | AppAction::BrowseFetchFailed { .. }
        | AppAction::FetchMediaDetail { .. }
        | AppAction::ApplyMediaDetail { .. }
        | AppAction::MediaDetailFailed { .. }
        | AppAction::FetchCharacterDetail { .. }
        | AppAction::ApplyCharacterDetail { .. }
        | AppAction::CharacterDetailFailed { .. }
        | AppAction::FetchStaffDetail { .. }
        | AppAction::ApplyStaffDetail { .. }
        | AppAction::StaffDetailFailed { .. }
        | AppAction::FetchFeed
        | AppAction::ApplyFeed { .. }
        | AppAction::FeedFetchFailed(_)) => browse_fetch::handle(state, action, &mut effects),
        // Catalog Search overlay
        AppAction::SetCatalogSearchQuery(q) => state.catalog_search_query = q,
        AppAction::SetCatalogSearchType(mt) => state.catalog_search_type = mt,

        action @ (AppAction::AddToPlanning { .. }
        | AppAction::StartEntry { .. }
        | AppAction::IncrementProgress { .. }
        | AppAction::DecrementProgress { .. }
        | AppAction::CompleteEntry { .. }
        | AppAction::SetEntryStatus { .. }
        | AppAction::SetEntryScore { .. }
        | AppAction::ToggleFavouriteMedia { .. }
        | AppAction::ToggleFavouriteCharacter { .. }
        | AppAction::ToggleFavouriteStaff { .. }
        | AppAction::ToggleFavouriteStudio { .. }
        | AppAction::JumpToBrowseGenre { .. }
        | AppAction::JumpToBrowseCountry { .. }
        | AppAction::JumpToBrowseSource { .. }
        | AppAction::OpenEditEntry { .. }
        | AppAction::UpdateEditDraft(_)
        | AppAction::SaveEditEntry
        | AppAction::RemoveEntry { .. }) => list_mutations::handle(state, action, &mut effects),
        action @ (AppAction::SetScheduleDay(_)
        | AppAction::SetScheduleMyListOnly(_)
        | AppAction::SetStatsMediaType(_)
        | AppAction::SetFeedTab(_)
        | AppAction::MarkAllFeedRead
        | AppAction::ToggleFeedLike { .. }
        | AppAction::PostActivity { .. }
        | AppAction::SetSettingsTab(_)
        | AppAction::SetTitleLang(_)
        | AppAction::SetScoreFormat(_)
        | AppAction::SetThemeChoice(_)
        | AppAction::SetDensityChoice(_)
        | AppAction::ToggleDefaultPrivate
        | AppAction::ToggleAutoStartDate
        | AppAction::ToggleAutoComplete
        | AppAction::ToggleReducedMotion
        | AppAction::ToggleWeekStartsSunday
        | AppAction::ToggleOfflineReadOnly
        | AppAction::ToggleNotifyAiring
        | AppAction::ToggleNotifySocial
        | AppAction::ToggleFollowersOnlyFeed
        | AppAction::ToggleHideSpoilersDefault
        | AppAction::ToggleShowAdultContent
        | AppAction::ResetSettingsDefaults
        | AppAction::AddCustomList { .. }
        | AppAction::ToggleCustomListPublic { .. }
        | AppAction::ConfirmDeleteCustomList { .. }
        | AppAction::UpdateRateLimit(_)
        | AppAction::SetHostOnline(_)
        | AppAction::ClearCache
        | AppAction::StartLoopbackSignIn
        | AppAction::CancelSignIn
        | AppAction::AuthSucceeded { .. }
        | AppAction::AuthFailed(_)
        | AppAction::SyncAccountData
        | AppAction::ApplySyncedList { .. }
        | AppAction::SyncFailed { .. }
        | AppAction::SignOut) => session::handle(state, action, &mut effects),
        action @ (AppAction::MutationSucceeded(_)
        | AppAction::MutationFailed { .. }
        | AppAction::TickToasts { .. }
        | AppAction::PushToast { .. }
        | AppAction::DismissToast { .. }
        | AppAction::UndoToast { .. }
        | AppAction::RetryToast { .. }) => mutation_sync::handle(state, action, &mut effects),
    }
    effects
}
