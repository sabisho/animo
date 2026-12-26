//! Typed UI-to-Core command contract (`AppAction`) and Core-to-UI instructions (`AppEffect`).
//!
//! Every skin / design-language crate interacts with `animo-core` through [`dispatch`].

use crate::helpers::{
    create_entry_with_defaults, normalize_auto_entry, preferred_title, status_text, total_of,
    unit_label,
};
use crate::model::{
    BrowseListMode, BrowseSort, CustomList, DensityChoice, EditEntryDraft, FeedItem, FeedKind,
    FeedTab, ListSort, ListStatus, MediaFormat, MediaListEntry, MediaSeason, MediaStatus,
    MediaType, NoticeTone, Overlay, ScoreFormat, Settings, SettingsTab, ThemeChoice, TitleLang,
    UndoAction, WeekdayKey,
};
use crate::router::{DetailTab, Route};
use crate::state::AppState;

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
    BrowseFetchFailed(String),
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
    SetClientId(String),
    StartSignIn,
    SubmitAccessToken(String),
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
    SetAuthStatus(crate::api::auth::AuthStatus),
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
        items: Vec<crate::model::Media>,
        custom_list_names: Vec<String>,
    },
    ClearCache,
    OpenExternalUrl(String),
    StartLoopbackAuth,
    VerifyAndStoreToken(crate::api::auth::SecretToken),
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
                    && !state.settings.offline_read_only
                {
                    let key = state.browse_cache_key(state.browse_page);
                    if let Some((items, info)) = state.browse_cache_get(&key) {
                        state.browse_live_items = items;
                        state.browse_page_info = info;
                        state.browse_live_active = true;
                    } else {
                        state.browse_loading = true;
                        effects.push(AppEffect::FetchBrowsePage {
                            cache_key: key,
                            media_type: state.browse_media_type,
                            filters: state.browse_filters.clone(),
                            page: state.browse_page,
                            per_page: crate::model::BROWSE_PER_PAGE,
                        });
                    }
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
                if !state.studio_cache.contains_key(&cache_key) {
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
                if !state.studio_cache.contains_key(&cache_key) {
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
                if !state.studio_cache.contains_key(&cache_key) {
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
            if url.starts_with("https://") {
                effects.push(AppEffect::OpenExternalUrl(url));
            }
        }
        AppAction::SetStatsFavsPage(page) => {
            state.stats_favs_page = page.max(1);
        }
        AppAction::SetDetailRecsPage(page) => {
            state.detail_recs_page = page.max(1);
        }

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
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseQuery(q) => {
            state.browse_filters.query = q;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseSort(sort) => {
            state.browse_filters.sort = sort;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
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
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseYear(year) => {
            state.browse_filters.year = year;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseSeason(season) => {
            state.browse_filters.season = season;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseFormat(fmt) => {
            state.browse_filters.format = fmt;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseStatus(st) => {
            state.browse_filters.status = st;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseCountry(country) => {
            state.browse_filters.country = country;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseSource(src) => {
            state.browse_filters.source = src;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseListMode(mode) => state.browse_filters.list_mode = mode,
        AppAction::SetBrowseLicensedOnly(on) => {
            state.browse_filters.licensed_only = on;
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowseMinScore(score) => {
            state.browse_filters.min_score = score.clamp(0, 90);
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::ClearBrowseFilters => {
            state.browse_filters.clear();
            state.browse_page = 1;
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::SetBrowsePage(page) => {
            let next = page.max(1);
            if next != state.browse_page || !state.browse_live_active {
                state.browse_page = next;
                effects.push(AppEffect::ScrollToY(0.0));
                queue_browse_fetch(state, &mut effects);
            }
        }
        AppAction::RequestBrowsePage => {
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::ApplyBrowsePage {
            cache_key,
            items,
            page_info,
            rate_limit,
        } => {
            state.rate_limit = rate_limit;
            state.end_in_flight(&format!("browse|{cache_key}"));
            state.browse_loading = false;
            state
                .browse_fetched_at
                .insert(cache_key.clone(), crate::cache::unix_now_secs());
            state.browse_cache_insert(cache_key.clone(), items.clone(), page_info);
            if state.browse_cache_key(state.browse_page) == cache_key {
                state.browse_live_items = items;
                state.browse_page_info = page_info;
                state.browse_live_active = true;
            }
        }
        AppAction::BrowseFetchFailed(msg) => {
            state.in_flight_requests.retain(|k| !k.starts_with("browse|"));
            state.browse_loading = false;
            state.push_toast("Browse Fetch Failed", msg, NoticeTone::Warning, None);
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

        // Catalog Search overlay
        AppAction::SetCatalogSearchQuery(q) => state.catalog_search_query = q,
        AppAction::SetCatalogSearchType(mt) => state.catalog_search_type = mt,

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
                    &mut effects,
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
                    &mut effects,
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
                        Some(limit) => (entry.progress + 1).min(limit),
                        None => entry.progress + 1,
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
                    return effects;
                };
                sync_entry_across_caches(state, media_id, Some(&entry));
                if queue_mutation(
                    state,
                    &mut effects,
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
                        &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
                    &mut effects,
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
            queue_browse_fetch(state, &mut effects);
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
            queue_browse_fetch(state, &mut effects);
        }
        AppAction::JumpToBrowseSource { media_type, source } => {
            state.browse_media_type = media_type;
            state.browse_filters.clear();
            state.browse_filters.source = Some(source);
            state.browse_page = 1;
            let target_y = state.nav.navigate_top_level(Route::Browse, 0.0);
            effects.push(AppEffect::ScrollToY(target_y));
            queue_browse_fetch(state, &mut effects);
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
                return effects;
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
                        notes: draft.notes,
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
                    &mut effects,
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
                            &mut effects,
                            crate::api::mutations::RemoteMutation::DeleteEntry {
                                media_id,
                                entry_id,
                                media_type,
                                rollback: prev_entry.clone(),
                            },
                        )
                    } else {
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
                &mut effects,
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
                queue_mutation(
                    state,
                    &mut effects,
                    crate::api::mutations::RemoteMutation::ToggleLike {
                        id,
                        rollback_liked,
                        rollback_count,
                    },
                );
            }
        }
        AppAction::PostActivity { text } => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                state.feed_error = Some("Write a short status message before posting.".to_owned());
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
                    &mut effects,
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
                queue_browse_fetch(state, &mut effects);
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
                state.custom_lists.push(CustomList {
                    name: trimmed.to_owned(),
                    is_public: !state.settings.default_private,
                });
                let lists = state.custom_lists.clone();
                state.settings.custom_lists = Some(lists.clone());
                if queue_mutation(
                    state,
                    &mut effects,
                    crate::api::mutations::RemoteMutation::UpdateCustomLists { lists, rollback },
                ) {
                    effects.push(AppEffect::PersistSettings);
                    state.push_toast(
                        "Custom List Added",
                        trimmed.to_owned(),
                        NoticeTone::Success,
                        None,
                    );
                }
            }
        }
        AppAction::ToggleCustomListPublic { index } => {
            if index < state.custom_lists.len() {
                let rollback = state.custom_lists.clone();
                state.custom_lists[index].is_public = !state.custom_lists[index].is_public;
                let lists = state.custom_lists.clone();
                state.settings.custom_lists = Some(lists.clone());
                if queue_mutation(
                    state,
                    &mut effects,
                    crate::api::mutations::RemoteMutation::UpdateCustomLists { lists, rollback },
                ) {
                    effects.push(AppEffect::PersistSettings);
                }
            }
        }
        AppAction::ConfirmDeleteCustomList { index } => {
            if index < state.custom_lists.len() {
                let rollback = state.custom_lists.clone();
                let removed = state.custom_lists.remove(index);
                let lists = state.custom_lists.clone();
                state.settings.custom_lists = Some(lists.clone());
                if queue_mutation(
                    state,
                    &mut effects,
                    crate::api::mutations::RemoteMutation::UpdateCustomLists { lists, rollback },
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
        AppAction::SetClientId(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                state.settings.anilist_client_id.clear();
                effects.push(AppEffect::PersistSettings);
            } else {
                match crate::api::auth::validate_client_id(trimmed) {
                    Ok(valid) => {
                        state.settings.anilist_client_id = valid.to_owned();
                        effects.push(AppEffect::PersistSettings);
                    }
                    Err(msg) => {
                        state.push_toast("Invalid Client ID", msg, NoticeTone::Warning, None);
                    }
                }
            }
        }
        AppAction::StartSignIn => {
            match crate::api::auth::build_implicit_authorize_url(&state.settings.anilist_client_id)
            {
                Ok(url) => {
                    state.auth_status = crate::api::auth::AuthStatus::Authorizing;
                    effects.push(AppEffect::OpenExternalUrl(url));
                }
                Err(msg) => {
                    state.push_toast("Client ID Required", msg, NoticeTone::Warning, None);
                }
            }
        }
        AppAction::SubmitAccessToken(raw) => {
            match crate::api::auth::SecretToken::parse_owned(raw) {
                Ok(secret) => {
                    state.auth_status = crate::api::auth::AuthStatus::Verifying;
                    effects.push(AppEffect::VerifyAndStoreToken(secret));
                }
                Err(msg) => {
                    state.push_toast("Invalid Token", msg, NoticeTone::Warning, None);
                }
            }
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
            // Replace entries for the synced media type while keeping other cached types intact.
            state.media.retain(|m| m.media_type != media_type);
            state.media.extend(items);
            // Mirror `list_entry` status across Browse and cached dossiers.
            let synced_entries: Vec<(i32, Option<MediaListEntry>)> = state
                .media
                .iter()
                .filter(|m| m.media_type == media_type)
                .map(|m| (m.id, m.list_entry.clone()))
                .collect();
            for (mid, entry) in synced_entries {
                sync_entry_across_caches(state, mid, entry.as_ref());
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
                let saved_items: Vec<crate::model::Media> = state
                    .media
                    .iter()
                    .filter(|m| m.media_type == media_type)
                    .cloned()
                    .collect();
                effects.push(AppEffect::PersistSyncedList {
                    media_type,
                    items: saved_items,
                    custom_list_names,
                });
            }
        }
        AppAction::SyncFailed {
            message,
            unauthorized,
        } => {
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
                state.push_toast("Sync Failed", message, NoticeTone::Warning, None);
            }
        }
        AppAction::SetAuthStatus(status) => {
            state.auth_status = status;
        }
        AppAction::SignOut => {
            state.auth_status = crate::api::auth::AuthStatus::SignedOut;
            clear_personal_state_on_sign_out(state);
            effects.push(AppEffect::DeleteStoredToken);
            effects.push(AppEffect::DeleteSyncedLists);
            state.push_toast(
                "Signed Out",
                "Removed token and local account cache.",
                NoticeTone::Info,
                None,
            );
        }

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
                        sync_entry_id_across_caches(state, media_id, eid);
                    }
                    if let Some(mt) = state.find_media(media_id).map(|m| m.media_type) {
                        let items: Vec<crate::model::Media> = state
                            .media
                            .iter()
                            .filter(|m| m.media_type == mt)
                            .cloned()
                            .collect();
                        let custom_list_names: Vec<String> = state
                            .custom_lists
                            .iter()
                            .map(|l| l.name.clone())
                            .collect();
                        effects.push(AppEffect::PersistSyncedList {
                            media_type: mt,
                            items,
                            custom_list_names,
                        });
                    }
                }
                MutationResult::EntryDeleted {
                    media_type,
                    rate_limit,
                } => {
                    state.rate_limit = rate_limit;
                    let custom_list_names: Vec<String> = state
                        .custom_lists
                        .iter()
                        .map(|l| l.name.clone())
                        .collect();
                    let items: Vec<crate::model::Media> = state
                        .media
                        .iter()
                        .filter(|m| m.media_type == media_type)
                        .cloned()
                        .collect();
                    effects.push(AppEffect::PersistSyncedList {
                        media_type,
                        items,
                        custom_list_names,
                    });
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
                        item.id = sid;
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
                                        &mut effects,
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
                                            &mut effects,
                                            crate::api::mutations::RemoteMutation::DeleteEntry {
                                                media_id,
                                                entry_id,
                                                media_type,
                                                rollback: cur_entry,
                                            },
                                        );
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
                queue_mutation(state, &mut effects, mutation);
            }
        }
    }
    effects
}

fn queue_mutation(
    state: &mut AppState,
    effects: &mut Vec<AppEffect>,
    mutation: crate::api::mutations::RemoteMutation,
) -> bool {
    if !matches!(
        state.auth_status,
        crate::api::auth::AuthStatus::SignedIn { .. }
    ) {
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
    effects.push(AppEffect::ExecuteMutation(mutation));
    true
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
    state.synced_list_fetched_at = [None, None];
}

fn clear_personal_state_on_sign_out(state: &mut AppState) {
    clear_in_memory_caches(state);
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

fn ensure_media_in_library(state: &mut AppState, media_id: i32) -> Option<usize> {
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

fn sync_entry_across_caches(
    state: &mut AppState,
    media_id: i32,
    entry: Option<&MediaListEntry>,
) {
    for_each_media_copy(state, media_id, |m| {
        m.list_entry = entry.cloned();
    });
}

fn sync_entry_id_across_caches(state: &mut AppState, media_id: i32, entry_id: i32) {
    for_each_media_copy(state, media_id, |m| {
        if let Some(e) = &mut m.list_entry {
            e.id = Some(entry_id);
        }
    });
}

fn sync_favourite_media_across_caches(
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
        RemoteMutation::UpdateCustomLists { rollback, .. } => {
            state.custom_lists = rollback.clone();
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
        RemoteMutation::UpdateCustomLists { lists, .. } => {
            state.custom_lists = lists.clone();
            state.settings.custom_lists = Some(lists.clone());
        }
    }
}

fn queue_browse_fetch(state: &mut AppState, effects: &mut Vec<AppEffect>) {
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
    if !state.begin_in_flight(format!("browse|{key}")) {
        return;
    }
    state.browse_loading = true;
    effects.push(AppEffect::FetchBrowsePage {
        cache_key: key,
        media_type: state.browse_media_type,
        filters: state.browse_filters.clone(),
        page: state.browse_page,
        per_page: crate::model::BROWSE_PER_PAGE,
    });
}
