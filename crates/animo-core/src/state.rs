//! Pure, headless application state owned by `animo-core`.
//!
//! Deliberately excludes all UI-chrome/ephemeral state (scroll widget handles, breakpoints, nav
//! animations, sidebar width/collapse, dropdown open flags, calendar popup state). Every UI crate
//! keeps its own `UiState` beside `AppState`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Maximum number of cached `Browse` pages retained in memory (LRU eviction).
pub const BROWSE_CACHE_MAX_ENTRIES: usize = 32;

/// Maximum number of cached `Media Detail` payloads retained in memory (LRU eviction).
pub const DETAIL_CACHE_MAX_ENTRIES: usize = 16;

use crate::actions::FocusSlot;
use crate::api::auth::AuthStatus;
use crate::api::RateLimitState;
use crate::fixtures::{
    synthetic_characters, synthetic_custom_lists, synthetic_feed, synthetic_media,
    synthetic_schedule, synthetic_staff, synthetic_studios,
};
use crate::helpers::{cmp_ignore_case, matches_media_query_prelower, preferred_title};
use crate::model::{
    BROWSE_PER_PAGE, BrowseFilters, BrowseListMode, BrowseSort, Character, CharacterDetailData,
    CustomList, EditEntryDraft, FeedItem, FeedKind, FeedTab, LIST_PER_PAGE, ListSort, ListStatus,
    MAX_TOASTS, Media, MediaDetailData, MediaStatus, MediaType, NoticeTone, Overlay, PageInfo,
    ScheduleSlot, Settings, SettingsTab, SimpleDate, Staff, StaffDetailData, Studio,
    StudioDetailData, StudioSort, ToastItem, UndoAction, WeekdayKey, paginate_slice,
};
use crate::router::NavStack;

/// Root domain state shared across every swappable UI skin.
#[derive(Clone, Debug)]
pub struct AppState {
    pub nav: NavStack,
    pub settings: Settings,
    pub list_media_type: MediaType,
    pub list_status: ListStatus,
    pub list_query: String,
    pub list_sort: ListSort,
    pub list_page: u32,
    pub studio_page: u32,
    pub studio_sort: StudioSort,
    pub studio_main_only: bool,
    pub studio_cache: BTreeMap<String, StudioDetailData>,
    pub studio_cache_order: VecDeque<String>,
    pub studio_loading_key: Option<String>,
    pub studio_error: Option<(i32, String)>,
    pub stats_favs_page: u32,
    pub detail_recs_page: u32,
    pub browse_media_type: MediaType,
    pub browse_filters: BrowseFilters,
    pub browse_page: u32,
    pub browse_page_info: PageInfo,
    pub browse_live_items: Vec<Media>,
    pub browse_live_active: bool,
    pub browse_loading: bool,
    pub browse_cache: BTreeMap<String, (Vec<Media>, PageInfo)>,
    pub browse_cache_order: VecDeque<String>,
    pub detail_cache: BTreeMap<i32, MediaDetailData>,
    pub detail_cache_order: VecDeque<i32>,
    pub detail_loading_id: Option<i32>,
    pub detail_error: Option<(i32, String)>,
    pub character_cache: BTreeMap<i32, CharacterDetailData>,
    pub character_cache_order: VecDeque<i32>,
    pub character_loading_id: Option<i32>,
    pub character_error: Option<(i32, String)>,
    pub staff_cache: BTreeMap<i32, StaffDetailData>,
    pub staff_cache_order: VecDeque<i32>,
    pub staff_loading_id: Option<i32>,
    pub staff_error: Option<(i32, String)>,
    pub catalog_search_query: String,
    pub catalog_search_type: Option<MediaType>,
    pub edit_draft: Option<EditEntryDraft>,
    pub overlay: Option<Overlay>,
    pub overlay_return_focus: Option<FocusSlot>,
    pub toasts: Vec<ToastItem>,
    pub next_toast_id: u64,
    pub today: SimpleDate,
    pub next_updated_at: i64,
    pub media: Vec<Media>,
    pub characters: Vec<Character>,
    pub staff: Vec<Staff>,
    pub studios: Vec<Studio>,
    pub schedule_day: WeekdayKey,
    pub schedule_my_list_only: bool,
    pub schedule: Vec<ScheduleSlot>,
    pub stats_media_type: MediaType,
    pub feed_tab: FeedTab,
    pub feed_error: Option<String>,
    pub feed_loading: bool,
    pub feed_live_loaded: bool,
    pub feed: Vec<FeedItem>,
    pub next_feed_id: u64,
    pub settings_tab: SettingsTab,
    pub custom_lists: Vec<CustomList>,
    pub custom_list_error: Option<String>,
    pub rate_limit: RateLimitState,
    pub host_online: bool,
    pub auth_status: AuthStatus,
    pub in_flight_requests: BTreeSet<String>,
    pub browse_fetched_at: BTreeMap<String, u64>,
    pub detail_fetched_at: BTreeMap<i32, u64>,
    pub character_fetched_at: BTreeMap<i32, u64>,
    pub staff_fetched_at: BTreeMap<i32, u64>,
    pub studio_fetched_at: BTreeMap<String, u64>,
    pub feed_fetched_at: Option<u64>,
    pub synced_list_fetched_at: [Option<u64>; 2],
}

impl Default for AppState {
    fn default() -> Self {
        let today = SimpleDate::today_utc();
        Self {
            nav: NavStack::default(),
            settings: Settings::default(),
            list_media_type: MediaType::Anime,
            list_status: ListStatus::Current,
            list_query: String::new(),
            list_sort: ListSort::Updated,
            list_page: 1,
            studio_page: 1,
            studio_sort: StudioSort::default(),
            studio_main_only: true,
            studio_cache: BTreeMap::new(),
            studio_cache_order: VecDeque::new(),
            studio_loading_key: None,
            studio_error: None,
            stats_favs_page: 1,
            detail_recs_page: 1,
            browse_media_type: MediaType::Anime,
            browse_filters: BrowseFilters {
                status: Some(MediaStatus::Releasing),
                season: Some(today.current_season()),
                year: Some(today.year),
                ..BrowseFilters::default()
            },
            browse_page: 1,
            browse_page_info: PageInfo {
                current_page: 1,
                last_page: 1,
                has_next_page: false,
                total: 0,
            },
            browse_live_items: Vec::new(),
            browse_live_active: false,
            browse_loading: false,
            browse_cache: BTreeMap::new(),
            browse_cache_order: VecDeque::new(),
            detail_cache: BTreeMap::new(),
            detail_cache_order: VecDeque::new(),
            detail_loading_id: None,
            detail_error: None,
            character_cache: BTreeMap::new(),
            character_cache_order: VecDeque::new(),
            character_loading_id: None,
            character_error: None,
            staff_cache: BTreeMap::new(),
            staff_cache_order: VecDeque::new(),
            staff_loading_id: None,
            staff_error: None,
            catalog_search_query: String::new(),
            catalog_search_type: None,
            edit_draft: None,
            overlay: None,
            overlay_return_focus: None,
            toasts: Vec::new(),
            next_toast_id: 1,
            today,
            next_updated_at: 1_766_800_000,
            media: synthetic_media(),
            characters: synthetic_characters(),
            staff: synthetic_staff(),
            studios: synthetic_studios(),
            schedule_day: WeekdayKey::Fri,
            schedule_my_list_only: false,
            schedule: synthetic_schedule(),
            stats_media_type: MediaType::Anime,
            feed_tab: FeedTab::All,
            feed_error: None,
            feed_loading: false,
            feed_live_loaded: false,
            feed: synthetic_feed(),
            next_feed_id: 10,
            settings_tab: SettingsTab::Account,
            custom_lists: synthetic_custom_lists(),
            custom_list_error: None,
            rate_limit: RateLimitState::default(),
            host_online: true,
            auth_status: AuthStatus::SignedOut,
            in_flight_requests: BTreeSet::new(),
            browse_fetched_at: BTreeMap::new(),
            detail_fetched_at: BTreeMap::new(),
            character_fetched_at: BTreeMap::new(),
            staff_fetched_at: BTreeMap::new(),
            studio_fetched_at: BTreeMap::new(),
            feed_fetched_at: None,
            synced_list_fetched_at: [None, None],
        }
    }
}

impl AppState {
    /// Marks a GraphQL request key as in-flight; returns `false` if already running (dedupe).
    pub fn begin_in_flight(&mut self, key: impl Into<String>) -> bool {
        self.in_flight_requests.insert(key.into())
    }

    pub fn end_in_flight(&mut self, key: &str) {
        self.in_flight_requests.remove(key);
    }

    pub fn is_in_flight(&self, key: &str) -> bool {
        self.in_flight_requests.contains(key)
    }

    /// Returns schedule slots for the selected day (honoring `My List Only`).
    pub fn filtered_schedule(&self) -> Vec<&ScheduleSlot> {
        self.schedule
            .iter()
            .filter(|slot| slot.day == self.schedule_day)
            .filter(|slot| {
                !self.schedule_my_list_only
                    || self
                        .find_media(slot.media_id)
                        .is_some_and(|m| m.list_entry.is_some())
            })
            .collect()
    }

    /// Returns feed items matching the selected [`FeedTab`].
    pub fn filtered_feed(&self) -> Vec<&FeedItem> {
        self.feed
            .iter()
            .filter(|item| match self.feed_tab {
                FeedTab::All => true,
                FeedTab::Airing => item.kind == FeedKind::Airing,
                FeedTab::Activity => item.kind == FeedKind::Activity,
                FeedTab::Mentions => item.kind == FeedKind::Mention,
            })
            .collect()
    }

    pub fn unread_feed_count(&self) -> usize {
        self.feed.iter().filter(|i| i.unread).count()
    }
    /// Looks up a media item by id across library, live Browse results, and cached detail /
    /// character / staff relations and recommendations so every AniList link opens cleanly.
    pub fn find_media(&self, id: i32) -> Option<&Media> {
        self.media
            .iter()
            .find(|m| m.id == id)
            .or_else(|| self.browse_live_items.iter().find(|m| m.id == id))
            .or_else(|| {
                self.detail_cache.values().find_map(|d| {
                    d.relations
                        .iter()
                        .map(|r| &r.media)
                        .chain(d.recommendations.iter())
                        .find(|m| m.id == id)
                })
            })
            .or_else(|| {
                self.character_cache.values().find_map(|c| {
                    c.appearances
                        .iter()
                        .map(|a| &a.media)
                        .find(|m| m.id == id)
                })
            })
            .or_else(|| {
                self.staff_cache.values().find_map(|st| {
                    st.voiced_characters
                        .iter()
                        .map(|v| &v.media)
                        .chain(st.production_credits.iter().map(|p| &p.media))
                        .find(|m| m.id == id)
                })
            })
            .or_else(|| {
                self.studio_cache
                    .values()
                    .find_map(|st| st.media.iter().find(|m| m.id == id))
            })
    }

    pub fn studio_cache_key(&self, id: i32, page: u32) -> String {
        format!(
            "studio|{id}|p{}|{:?}|m{}",
            page.max(1),
            self.studio_sort,
            u8::from(self.studio_main_only)
        )
    }

    pub fn studio_cache_insert(&mut self, key: String, data: StudioDetailData) {
        if let Some(pos) = self.studio_cache_order.iter().position(|k| k == &key) {
            self.studio_cache_order.remove(pos);
        }
        self.studio_cache.insert(key.clone(), data);
        self.studio_cache_order.push_back(key);
        while self.studio_cache_order.len() > DETAIL_CACHE_MAX_ENTRIES {
            if let Some(oldest) = self.studio_cache_order.pop_front() {
                self.studio_cache.remove(&oldest);
            }
        }
    }

    pub fn character_cache_insert(&mut self, id: i32, data: CharacterDetailData) {
        if let Some(pos) = self.character_cache_order.iter().position(|&k| k == id) {
            self.character_cache_order.remove(pos);
        }
        self.character_cache.insert(id, data);
        self.character_cache_order.push_back(id);
        while self.character_cache_order.len() > DETAIL_CACHE_MAX_ENTRIES {
            if let Some(oldest) = self.character_cache_order.pop_front() {
                self.character_cache.remove(&oldest);
            }
        }
    }

    pub fn staff_cache_insert(&mut self, id: i32, data: StaffDetailData) {
        if let Some(pos) = self.staff_cache_order.iter().position(|&k| k == id) {
            self.staff_cache_order.remove(pos);
        }
        self.staff_cache.insert(id, data);
        self.staff_cache_order.push_back(id);
        while self.staff_cache_order.len() > DETAIL_CACHE_MAX_ENTRIES {
            if let Some(oldest) = self.staff_cache_order.pop_front() {
                self.staff_cache.remove(&oldest);
            }
        }
    }

    /// Inserts a fetched [`MediaDetailData`] into the bounded LRU cache (`DETAIL_CACHE_MAX_ENTRIES`).
    pub fn detail_cache_insert(&mut self, media_id: i32, data: MediaDetailData) {
        if let Some(pos) = self.detail_cache_order.iter().position(|&k| k == media_id) {
            self.detail_cache_order.remove(pos);
        }
        self.detail_cache.insert(media_id, data);
        self.detail_cache_order.push_back(media_id);
        while self.detail_cache_order.len() > DETAIL_CACHE_MAX_ENTRIES {
            if let Some(oldest) = self.detail_cache_order.pop_front() {
                self.detail_cache.remove(&oldest);
            }
        }
    }

    /// Looks up a cached `Browse` page and promotes it to most-recently-used.
    pub fn browse_cache_get(&mut self, key: &str) -> Option<(Vec<Media>, PageInfo)> {
        let val = self.browse_cache.get(key).cloned()?;
        if let Some(pos) = self.browse_cache_order.iter().position(|k| k == key) {
            self.browse_cache_order.remove(pos);
        }
        self.browse_cache_order.push_back(key.to_owned());
        Some(val)
    }

    /// Inserts a `Browse` page into the bounded LRU cache (`BROWSE_CACHE_MAX_ENTRIES`).
    pub fn browse_cache_insert(&mut self, key: String, items: Vec<Media>, info: PageInfo) {
        if let Some(pos) = self.browse_cache_order.iter().position(|k| k == &key) {
            self.browse_cache_order.remove(pos);
        }
        self.browse_cache.insert(key.clone(), (items, info));
        self.browse_cache_order.push_back(key);
        while self.browse_cache_order.len() > BROWSE_CACHE_MAX_ENTRIES {
            if let Some(oldest) = self.browse_cache_order.pop_front() {
                self.browse_cache.remove(&oldest);
            }
        }
    }

    /// Deterministic cache key covering the active `Browse` query, filters, sort, and page.
    pub fn browse_cache_key(&self, page: u32) -> String {
        let f = &self.browse_filters;
        format!(
            "{:?}|{:?}|{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{:?}|{}|{}|p{}",
            self.browse_media_type,
            f.sort,
            f.query.trim().to_lowercase(),
            f.genres,
            f.year,
            f.season,
            f.format,
            f.status,
            f.country.as_deref().unwrap_or(""),
            f.source.as_deref().unwrap_or(""),
            f.list_mode,
            f.licensed_only,
            f.min_score,
            page.max(1)
        )
    }

    /// Returns the items shown on the current `Browse` page (live paged slice when loaded,
    /// otherwise the locally filtered synthetic/offline page slice of [`BROWSE_PER_PAGE`]).
    pub fn current_browse_page_items(&self) -> (Vec<&Media>, PageInfo) {
        if self.browse_live_active {
            return (self.browse_live_items.iter().collect(), self.browse_page_info);
        }
        paginate_slice(self.filtered_browse(), self.browse_page, BROWSE_PER_PAGE)
    }

    /// Returns the fixed-size visible slice of `My List` (`LIST_PER_PAGE`, clamped cleanly) so
    /// large libraries (e.g. 300+ entries) stay silky-smooth to render and scroll.
    pub fn current_list_page_items(&self) -> (Vec<&Media>, PageInfo) {
        paginate_slice(self.filtered_my_list(), self.list_page, LIST_PER_PAGE)
    }

    pub fn find_character(&self, id: i32) -> Option<&Character> {
        self.characters.iter().find(|c| c.id == id)
    }

    pub fn find_staff(&self, id: i32) -> Option<&Staff> {
        self.staff.iter().find(|s| s.id == id)
    }

    pub fn find_studio(&self, id: i32) -> Option<&Studio> {
        self.studios.iter().find(|st| st.id == id)
    }

    pub fn find_studio_by_name(&self, name: &str) -> Option<&Studio> {
        self.studios
            .iter()
            .find(|st| st.name.eq_ignore_ascii_case(name))
    }

    pub fn media_for_studio(&self, studio_name: &str) -> Vec<&Media> {
        self.media
            .iter()
            .filter(|m| m.studio.eq_ignore_ascii_case(studio_name))
            .collect()
    }

    /// Monotonic local timestamp counter for deterministic `Last Updated` sorting.
    pub fn bump_clock(&mut self) -> i64 {
        let now = self.next_updated_at;
        self.next_updated_at = self.next_updated_at.saturating_add(1);
        now
    }

    /// Counts entries across all 6 status tabs in a single pass over `self.media`.
    pub fn list_status_counts(&self, media_type: MediaType) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for m in &self.media {
            if m.media_type != media_type {
                continue;
            }
            if let Some(e) = &m.list_entry {
                match e.status {
                    ListStatus::Current => counts[0] += 1,
                    ListStatus::Planning => counts[1] += 1,
                    ListStatus::Completed => counts[2] += 1,
                    ListStatus::Paused => counts[3] += 1,
                    ListStatus::Dropped => counts[4] += 1,
                    ListStatus::Repeating => counts[5] += 1,
                    ListStatus::All => {}
                }
            }
        }
        counts
    }

    /// Counts entries in a given `(media_type, status)` bucket for the status rail.
    pub fn status_count(&self, media_type: MediaType, status: ListStatus) -> usize {
        self.media
            .iter()
            .filter(|m| m.media_type == media_type)
            .filter_map(|m| m.list_entry.as_ref())
            .filter(|e| status == ListStatus::All || e.status == status)
            .count()
    }

    /// Counts tracked airing titles for the `My List` header badge.
    pub fn airing_tracked_count(&self, media_type: MediaType) -> usize {
        self.media
            .iter()
            .filter(|m| m.media_type == media_type && m.list_entry.is_some() && m.next_airing.is_some())
            .count()
    }

    /// Sorted, filtered slice of `My List` items matching active type, status, query, and sort.
    pub fn filtered_my_list(&self) -> Vec<&Media> {
        let lang = self.settings.title_lang;
        let trimmed = self.list_query.trim();
        let query_lower = if trimmed.is_empty() {
            String::new()
        } else if trimmed.is_ascii() {
            trimmed.to_ascii_lowercase()
        } else {
            trimmed.to_lowercase()
        };
        let mut items: Vec<&Media> = self
            .media
            .iter()
            .filter(|m| m.media_type == self.list_media_type)
            .filter(|m| match &m.list_entry {
                Some(e) => self.list_status == ListStatus::All || e.status == self.list_status,
                None => false,
            })
            .filter(|m| {
                query_lower.is_empty()
                    || matches_media_query_prelower(m, trimmed, &query_lower, lang)
            })
            .collect();

        match self.list_sort {
            ListSort::Updated => items.sort_by(|a, b| {
                let ua = a.list_entry.as_ref().map_or(0, |e| e.updated_at);
                let ub = b.list_entry.as_ref().map_or(0, |e| e.updated_at);
                ub.cmp(&ua)
            }),
            ListSort::Score => items.sort_by(|a, b| {
                let sa = a.list_entry.as_ref().map_or(0, |e| e.score);
                let sb = b.list_entry.as_ref().map_or(0, |e| e.score);
                sb.cmp(&sa).then_with(|| b.average_score.cmp(&a.average_score))
            }),
            ListSort::Title => items.sort_by(|a, b| {
                cmp_ignore_case(preferred_title(a, lang), preferred_title(b, lang))
            }),
        }
        items
    }

    /// Sorted, filtered slice of `Browse` catalog items matching all active AniList-style filters.
    pub fn filtered_browse(&self) -> Vec<&Media> {
        let lang = self.settings.title_lang;
        let f = &self.browse_filters;
        let trimmed = f.query.trim();
        let query_lower = if trimmed.is_empty() {
            String::new()
        } else if trimmed.is_ascii() {
            trimmed.to_ascii_lowercase()
        } else {
            trimmed.to_lowercase()
        };
        let mut items: Vec<&Media> = self
            .media
            .iter()
            .filter(|m| m.media_type == self.browse_media_type)
            .filter(|m| {
                query_lower.is_empty()
                    || matches_media_query_prelower(m, trimmed, &query_lower, lang)
            })
            .filter(|m| f.genres.iter().all(|g| m.genres.iter().any(|mg| mg.eq_ignore_ascii_case(g))))
            .filter(|m| f.year.is_none_or(|y| m.season_year == Some(y)))
            .filter(|m| {
                self.browse_media_type != MediaType::Anime
                    || f.season.is_none_or(|s| m.season == Some(s))
            })
            .filter(|m| f.format.is_none_or(|fmt| m.format == fmt))
            .filter(|m| f.status.is_none_or(|st| m.status == st))
            .filter(|m| f.country.as_deref().is_none_or(|c| m.country.eq_ignore_ascii_case(c)))
            .filter(|m| f.source.as_deref().is_none_or(|src| m.source.eq_ignore_ascii_case(src)))
            .filter(|m| match f.list_mode {
                BrowseListMode::All => true,
                BrowseListMode::HideOnList => m.list_entry.is_none(),
                BrowseListMode::OnlyOnList => m.list_entry.is_some(),
            })
            .filter(|m| !f.licensed_only || m.is_licensed)
            .filter(|m| f.min_score <= 0 || m.average_score >= f.min_score)
            .collect();

        match f.sort {
            BrowseSort::Trending => items.sort_by_key(|a| std::cmp::Reverse(a.trending)),
            BrowseSort::Popularity => items.sort_by_key(|a| a.popularity),
            BrowseSort::Score => items.sort_by_key(|a| std::cmp::Reverse(a.average_score)),
            BrowseSort::Favourites => items.sort_by_key(|a| std::cmp::Reverse(a.favourites)),
            BrowseSort::StartDate => {
                items.sort_by_key(|a| std::cmp::Reverse(a.season_year.unwrap_or(0)))
            }
            BrowseSort::TitleRomaji => {
                items.sort_by(|a, b| cmp_ignore_case(&a.title.romaji, &b.title.romaji));
            }
        }
        items
    }

    /// Collects sorted distinct genres available for the active `Browse` media type.
    pub fn available_genres(&self, media_type: MediaType) -> Vec<String> {
        let mut set: BTreeSet<&str> = BTreeSet::new();
        for m in self.media.iter().filter(|m| m.media_type == media_type) {
            for g in &m.genres {
                set.insert(g.as_str());
            }
        }
        set.into_iter().map(str::to_owned).collect()
    }

    /// Collects sorted distinct years descending for the active `Browse` media type.
    pub fn available_years(&self, media_type: MediaType) -> Vec<i32> {
        let mut out: Vec<i32> = self
            .media
            .iter()
            .filter(|m| m.media_type == media_type)
            .filter_map(|m| m.season_year)
            .collect();
        out.sort_by(|a, b| b.cmp(a));
        out.dedup();
        out
    }

    /// Matches anime & manga titles for the dossier `Search AniList` overlay (never screen jumps).
    pub fn catalog_search_results(&self) -> Vec<&Media> {
        let lang = self.settings.title_lang;
        let trimmed = self.catalog_search_query.trim();
        let query_lower = if trimmed.is_empty() {
            String::new()
        } else if trimmed.is_ascii() {
            trimmed.to_ascii_lowercase()
        } else {
            trimmed.to_lowercase()
        };
        let mut seen: std::collections::HashSet<i32> = std::collections::HashSet::new();
        let mut out: Vec<&Media> = Vec::new();
        for m in self.media.iter().chain(self.browse_live_items.iter()) {
            if !self.catalog_search_type.is_none_or(|t| m.media_type == t) {
                continue;
            }
            if !query_lower.is_empty()
                && !matches_media_query_prelower(m, trimmed, &query_lower, lang)
            {
                continue;
            }
            if seen.insert(m.id) {
                out.push(m);
            }
        }
        out
    }

    /// Opens a core overlay and records which logical focus slot should receive focus on close.
    pub fn open_overlay(&mut self, overlay: Overlay, return_focus: Option<FocusSlot>) {
        self.overlay = Some(overlay);
        self.overlay_return_focus = return_focus;
    }

    /// Closes the active core overlay, returning its saved focus slot if any.
    pub fn close_overlay(&mut self) -> Option<FocusSlot> {
        if self.overlay.take().is_some() {
            self.edit_draft = None;
            self.overlay_return_focus.take()
        } else {
            None
        }
    }

    /// Pushes a toast and enforces the hard cap of [`MAX_TOASTS`] (`3`).
    pub fn push_toast(
        &mut self,
        title: impl Into<String>,
        message: impl Into<String>,
        tone: NoticeTone,
        undo: Option<UndoAction>,
    ) {
        self.push_toast_full(title, message, tone, undo, None);
    }

    /// Pushes a toast with an optional retryable [`RemoteMutation`] action.
    pub fn push_toast_with_retry(
        &mut self,
        title: impl Into<String>,
        message: impl Into<String>,
        tone: NoticeTone,
        retry: Option<crate::api::mutations::RemoteMutation>,
    ) {
        self.push_toast_full(title, message, tone, None, retry);
    }

    fn push_toast_full(
        &mut self,
        title: impl Into<String>,
        message: impl Into<String>,
        tone: NoticeTone,
        undo: Option<UndoAction>,
        retry: Option<crate::api::mutations::RemoteMutation>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id = self.next_toast_id.saturating_add(1);
        self.toasts.push(ToastItem {
            id,
            title: title.into(),
            message: message.into(),
            tone,
            undo,
            retry,
            remaining_secs: 4.5,
        });
        if self.toasts.len() > MAX_TOASTS {
            let overflow = self.toasts.len() - MAX_TOASTS;
            self.toasts.drain(0..overflow);
        }
    }

    /// Advances toast auto-dismiss timers by `dt_secs`. Returns `true` if any toast was removed.
    pub fn tick_toasts(&mut self, dt_secs: f32) -> bool {
        if !dt_secs.is_finite() || dt_secs <= 0.0 || self.toasts.is_empty() {
            return false;
        }
        let before = self.toasts.len();
        for t in &mut self.toasts {
            t.remaining_secs -= dt_secs;
        }
        self.toasts.retain(|t| t.remaining_secs > 0.0);
        self.toasts.len() != before
    }

    /// Removes a toast and returns its retry mutation, if present.
    pub fn take_toast_retry(
        &mut self,
        id: u64,
    ) -> Option<crate::api::mutations::RemoteMutation> {
        let pos = self.toasts.iter().position(|t| t.id == id)?;
        self.toasts.remove(pos).retry
    }

    /// Dismisses a single toast by id.
    pub fn dismiss_toast(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    /// Removes a toast and returns its undo descriptor, if present.
    pub fn take_toast_undo(&mut self, id: u64) -> Option<UndoAction> {
        let pos = self.toasts.iter().position(|t| t.id == id)?;
        self.toasts.remove(pos).undo
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::{AppAction, AppEffect, dispatch};
    use crate::model::{MediaFormat, MediaSeason, ScoreFormat};
    use crate::router::Route;

    #[test]
    fn dispatch_handles_navigation_overlay_and_back_scroll_restore() {
        let mut s = AppState::default();

        let fx = dispatch(
            &mut s,
            AppAction::OpenDossier {
                route: Route::Detail { media_id: 101 },
                current_scroll_y: 320.0,
            },
        );
        assert_eq!(fx, vec![AppEffect::ScrollToY(0.0)]);
        assert_eq!(s.nav.current, Route::Detail { media_id: 101 });
        assert_eq!(s.nav.origin_top_level, Route::MyList);

        dispatch(
            &mut s,
            AppAction::OpenOverlay {
                overlay: Overlay::CatalogSearch,
                return_focus: Some(FocusSlot::CatalogSearchTrigger),
            },
        );
        let fx_close = dispatch(&mut s, AppAction::CloseOverlay);
        assert_eq!(
            fx_close,
            vec![AppEffect::RestoreFocus(FocusSlot::CatalogSearchTrigger)]
        );
        assert!(s.overlay.is_none());

        let fx_back = dispatch(&mut s, AppAction::GoBack);
        assert_eq!(fx_back, vec![AppEffect::ScrollToY(320.0)]);
        assert_eq!(s.nav.current, Route::MyList);
        assert_eq!(dispatch(&mut s, AppAction::GoBack), vec![]);
    }

    #[test]
    fn toast_queue_is_capped_at_three() {
        let mut s = AppState::default();
        for i in 1..=5 {
            dispatch(
                &mut s,
                AppAction::PushToast {
                    title: format!("T{i}"),
                    message: format!("Message {i}"),
                    tone: NoticeTone::Success,
                    undo: None,
                },
            );
        }
        assert_eq!(s.toasts.len(), 3);
        assert_eq!(s.toasts[0].title, "T3");
        assert_eq!(s.toasts[2].title, "T5");
    }

    #[test]
    fn increment_start_plan_and_undo_preserve_defaults_and_history() {
        let mut s = AppState::default();
        s.settings.default_private = true;

        // Add unowned Movie #104 to Planning -> respects default_private!
        dispatch(&mut s, AppAction::AddToPlanning { media_id: 104 });
        let e104 = s.find_media(104).unwrap().list_entry.clone().unwrap();
        assert_eq!(e104.status, ListStatus::Planning);
        assert!(e104.private);
        let undo_id = s.toasts.last().unwrap().id;
        dispatch(&mut s, AppAction::UndoToast { id: undo_id });
        assert!(s.find_media(104).unwrap().list_entry.is_none());

        // Start Planning Movie #103 -> Watching
        dispatch(&mut s, AppAction::StartEntry { media_id: 103 });
        assert_eq!(
            s.find_media(103).unwrap().list_entry.as_ref().unwrap().status,
            ListStatus::Current
        );

        // Increment Orbital Drift (8 -> 9) and undo back to 8
        dispatch(&mut s, AppAction::IncrementProgress { media_id: 101 });
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );
        let inc_toast_id = s.toasts.last().unwrap().id;
        dispatch(&mut s, AppAction::UndoToast { id: inc_toast_id });
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );

        // Edit Entry save + score update
        dispatch(
            &mut s,
            AppAction::OpenEditEntry {
                media_id: 101,
                return_focus: None,
            },
        );
        let mut draft = s.edit_draft.clone().unwrap();
        draft.score = 95;
        draft.progress = 12; // auto_complete -> Completed!
        dispatch(&mut s, AppAction::UpdateEditDraft(draft));
        dispatch(&mut s, AppAction::SaveEditEntry);
        let updated = s.find_media(101).unwrap().list_entry.as_ref().unwrap();
        assert_eq!(updated.status, ListStatus::Completed);
        assert_eq!(updated.score, 95);
        assert!(s.overlay.is_none());
        assert_eq!(
            crate::helpers::format_score(updated.score, ScoreFormat::Point10Decimal),
            "9.5"
        );
    }

    #[test]
    fn browse_filters_narrow_and_clear_cleanly() {
        let mut s = AppState::default();
        assert_eq!(s.browse_filters.status, Some(MediaStatus::Releasing));
        assert_eq!(s.browse_filters.season, Some(s.today.current_season()));
        assert_eq!(s.browse_filters.year, Some(s.today.year));

        dispatch(&mut s, AppAction::ClearBrowseFilters);
        assert!(s.filtered_browse().len() >= 6);

        dispatch(
            &mut s,
            AppAction::SetBrowseFormat(Some(MediaFormat::Ona)),
        );
        dispatch(
            &mut s,
            AppAction::SetBrowseSeason(Some(MediaSeason::Summer)),
        );
        let filtered = s.filtered_browse();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, 106);

        dispatch(&mut s, AppAction::ClearBrowseFilters);
        assert!(s.filtered_browse().len() >= 6);
    }

    #[test]
    fn feed_and_custom_list_validation_and_confirm_delete_work() {
        let mut s = AppState::default();
        assert_eq!(s.unread_feed_count(), 2);

        dispatch(&mut s, AppAction::PostActivity { text: "   ".to_owned() });
        assert!(s.feed_error.is_some());

        dispatch(
            &mut s,
            AppAction::PostActivity {
                text: "Watching Orbital Drift tonight!".to_owned(),
            },
        );
        assert!(s.feed_error.is_none());
        assert_eq!(s.feed.len(), 4);

        dispatch(&mut s, AppAction::MarkAllFeedRead);
        assert_eq!(s.unread_feed_count(), 0);

        let before = s.custom_lists.len();
        dispatch(&mut s, AppAction::AddCustomList { name: "".to_owned() });
        assert!(s.custom_list_error.is_some());
        dispatch(
            &mut s,
            AppAction::AddCustomList {
                name: "Weekend Picks".to_owned(),
            },
        );
        assert_eq!(s.custom_lists.len(), before + 1);
        dispatch(&mut s, AppAction::ConfirmDeleteCustomList { index: 0 });
        assert_eq!(s.custom_lists.len(), before);
    }

    #[test]
    fn list_pagination_slices_large_libraries_and_resets_on_filter_change() {
        let mut s = AppState::default();
        let template = s.media[0].clone();
        s.media.clear();
        for i in 0..331 {
            let mut m = template.clone();
            m.id = 10_000 + i;
            if let Some(e) = &mut m.list_entry {
                e.status = ListStatus::Planning;
                e.progress = 0;
            }
            s.media.push(m);
        }
        s.list_status = ListStatus::Planning;

        let (p1, info1) = s.current_list_page_items();
        assert_eq!(p1.len(), LIST_PER_PAGE as usize);
        assert_eq!(info1.total, 331);
        assert_eq!(info1.current_page, 1);
        assert_eq!(info1.last_page, 14);
        assert!(info1.has_next_page);

        let fx = dispatch(&mut s, AppAction::SetListPage(999));
        assert!(fx.contains(&AppEffect::ScrollToY(0.0)));
        let (last, info_last) = s.current_list_page_items();
        assert_eq!(info_last.current_page, 14);
        assert_eq!(last.len(), 331 - 13 * 24);
        assert!(!info_last.has_next_page);

        dispatch(&mut s, AppAction::SetListQuery("orbital".to_owned()));
        assert_eq!(s.list_page, 1);
        dispatch(&mut s, AppAction::SetListPage(3));
        dispatch(&mut s, AppAction::SetListSort(ListSort::Title));
        assert_eq!(s.list_page, 1);
    }

    #[test]
    fn signed_in_mutations_queue_offline_guard_rollback_retry_and_toast_expiry() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::RemoteMutation;

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 99,
                avatar_url: None,
            },
            host_online: true,
            ..AppState::default()
        };

        // 1. Online IncrementProgress emits ExecuteMutation(SaveEntry)
        let fx = dispatch(&mut s, AppAction::IncrementProgress { media_id: 101 });
        let save_mut = fx
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected ExecuteMutation(SaveEntry)");
        assert!(matches!(save_mut, RemoteMutation::SaveEntry { media_id: 101, .. }));
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );

        // 2. MutationFailed rolls back optimistic state and attaches Retry toast
        dispatch(
            &mut s,
            AppAction::MutationFailed {
                mutation: save_mut,
                message: "timeout".to_owned(),
                unauthorized: false,
            },
        );
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );
        let retry_toast_id = s.toasts.last().unwrap().id;
        assert!(s.toasts.last().unwrap().retry.is_some());

        // 3. Offline guard rejects retry and keeps state rolled back
        dispatch(&mut s, AppAction::SetHostOnline(false));
        let fx_off = dispatch(&mut s, AppAction::RetryToast { id: retry_toast_id });
        assert!(!fx_off.iter().any(|e| matches!(e, AppEffect::ExecuteMutation(_))));
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );
        let retry_toast_id_2 = s.toasts.last().unwrap().id;

        // 4. Going back online and retrying re-applies optimistically and emits ExecuteMutation
        dispatch(&mut s, AppAction::SetHostOnline(true));
        let fx_retry = dispatch(&mut s, AppAction::RetryToast { id: retry_toast_id_2 });
        assert!(fx_retry.iter().any(|e| matches!(e, AppEffect::ExecuteMutation(_))));
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );

        // 5. Toast auto-dismiss expires after remaining_secs
        assert!(!s.toasts.is_empty());
        dispatch(&mut s, AppAction::TickToasts { dt_secs: 5.0 });
        assert!(s.toasts.is_empty());
    }

    #[test]
    fn browse_cache_evicts_least_recently_used_at_cap() {
        let mut s = AppState::default();
        for i in 0..(BROWSE_CACHE_MAX_ENTRIES + 5) {
            s.browse_cache_insert(format!("k{i}"), Vec::new(), PageInfo::default());
        }
        assert_eq!(s.browse_cache.len(), BROWSE_CACHE_MAX_ENTRIES);
        assert!(!s.browse_cache.contains_key("k0"));
        assert!(!s.browse_cache.contains_key("k4"));
        assert!(s.browse_cache.contains_key("k5"));

        // Touch k5 so k6 becomes the LRU entry to evict next.
        assert!(s.browse_cache_get("k5").is_some());
        s.browse_cache_insert("k_new".to_owned(), Vec::new(), PageInfo::default());
        assert_eq!(s.browse_cache.len(), BROWSE_CACHE_MAX_ENTRIES);
        assert!(s.browse_cache.contains_key("k5"));
        assert!(!s.browse_cache.contains_key("k6"));
    }

    #[test]
    fn live_browse_media_mutations_sync_across_caches_and_rollback() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::{MutationResult, RemoteMutation};

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 42,
                avatar_url: None,
            },
            ..Default::default()
        };
        let mut live_item = s.media[0].clone();
        live_item.id = 99_999;
        live_item.list_entry = None;
        live_item.is_favourite = false;
        live_item.favourites = 100;

        let ck = s.browse_cache_key(1);
        s.browse_live_items = vec![live_item.clone()];
        s.browse_live_active = true;
        s.browse_cache_insert(ck.clone(), vec![live_item.clone()], PageInfo::default());
        let mut det = MediaDetailData::default();
        det.recommendations.push(live_item.clone());
        s.detail_cache_insert(101, det);

        // 1. AddToPlanning works on a live Browse title NOT in `state.media`
        let fx = dispatch(&mut s, AppAction::AddToPlanning { media_id: 99_999 });
        let save_mut = fx
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected ExecuteMutation(SaveEntry)");
        assert!(matches!(save_mut, RemoteMutation::SaveEntry { media_id: 99_999, .. }));
        assert_eq!(
            s.media.iter().find(|m| m.id == 99_999).unwrap().list_entry.as_ref().unwrap().status,
            ListStatus::Planning
        );
        assert_eq!(
            s.browse_live_items[0].list_entry.as_ref().unwrap().status,
            ListStatus::Planning
        );
        assert_eq!(
            s.browse_cache.get(&ck).unwrap().0[0].list_entry.as_ref().unwrap().status,
            ListStatus::Planning
        );
        assert_eq!(
            s.detail_cache.get(&101).unwrap().recommendations[0]
                .list_entry
                .as_ref()
                .unwrap()
                .status,
            ListStatus::Planning
        );

        // 2. EntrySaved stamps entry id across all caches
        dispatch(
            &mut s,
            AppAction::MutationSucceeded(MutationResult::EntrySaved {
                media_id: 99_999,
                entry_id: Some(777),
                rate_limit: RateLimitState::default(),
            }),
        );
        assert_eq!(
            s.browse_live_items[0].list_entry.as_ref().unwrap().id,
            Some(777)
        );
        assert_eq!(
            s.browse_cache.get(&ck).unwrap().0[0].list_entry.as_ref().unwrap().id,
            Some(777)
        );

        // 3. ToggleFavouriteMedia works and rolls back across caches
        let fx_fav = dispatch(&mut s, AppAction::ToggleFavouriteMedia { media_id: 99_999 });
        let fav_mut = fx_fav
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected ToggleFavouriteMedia mutation");
        assert!(s.browse_live_items[0].is_favourite);
        assert_eq!(s.browse_live_items[0].favourites, 101);
        dispatch(
            &mut s,
            AppAction::MutationFailed {
                mutation: fav_mut,
                message: "boom".to_owned(),
                unauthorized: false,
            },
        );
        assert!(!s.browse_live_items[0].is_favourite);
        assert_eq!(s.browse_live_items[0].favourites, 100);

        // 4. RemoveEntry clears list_entry across all caches
        dispatch(&mut s, AppAction::RemoveEntry { media_id: 99_999 });
        assert!(s.media.iter().find(|m| m.id == 99_999).unwrap().list_entry.is_none());
        assert!(s.browse_live_items[0].list_entry.is_none());
        assert!(s.browse_cache.get(&ck).unwrap().0[0].list_entry.is_none());
        assert!(s.detail_cache.get(&101).unwrap().recommendations[0].list_entry.is_none());
    }

    #[test]
    fn browse_min_score_jump_filters_and_adult_toggle_trigger_fetch() {
        let mut s = AppState {
            browse_page: 3,
            ..Default::default()
        };
        s.nav.current = Route::Browse;

        let fx_score = dispatch(&mut s, AppAction::SetBrowseMinScore(80));
        assert_eq!(s.browse_page, 1);
        assert!(fx_score.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));

        s.browse_page = 2;
        let fx_genre = dispatch(
            &mut s,
            AppAction::JumpToBrowseGenre {
                media_type: MediaType::Anime,
                genre: "Action".to_owned(),
            },
        );
        assert_eq!(s.browse_page, 1);
        assert!(fx_genre.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));

        s.browse_page = 2;
        let fx_adult = dispatch(&mut s, AppAction::ToggleShowAdultContent);
        assert_eq!(s.browse_page, 1);
        assert!(s.settings.show_adult_content);
        assert!(fx_adult.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));
    }

    #[test]
    fn custom_lists_persist_sync_rollback_and_retry() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::RemoteMutation;

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 42,
                avatar_url: None,
            },
            ..Default::default()
        };
        let initial_len = s.custom_lists.len();

        // 1. AddCustomList persists locally + emits UpdateCustomLists mutation.
        let fx_add = dispatch(
            &mut s,
            AppAction::AddCustomList {
                name: "Weekend Picks".to_owned(),
            },
        );
        assert!(fx_add.contains(&AppEffect::PersistSettings));
        let add_mut = fx_add
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected UpdateCustomLists mutation on add");
        assert!(matches!(add_mut, RemoteMutation::UpdateCustomLists { .. }));
        assert_eq!(s.custom_lists.len(), initial_len + 1);
        assert_eq!(
            s.settings.custom_lists.as_ref().map(Vec::len),
            Some(initial_len + 1)
        );

        // 2. MutationFailed rolls back both `custom_lists` and `settings.custom_lists`.
        let fx_fail = dispatch(
            &mut s,
            AppAction::MutationFailed {
                mutation: add_mut,
                message: "server error".to_owned(),
                unauthorized: false,
            },
        );
        assert!(fx_fail.contains(&AppEffect::PersistSettings));
        assert_eq!(s.custom_lists.len(), initial_len);
        assert_eq!(
            s.settings.custom_lists.as_ref().map(Vec::len),
            Some(initial_len)
        );
        let retry_id = s.toasts.last().unwrap().id;
        let fx_retry = dispatch(&mut s, AppAction::RetryToast { id: retry_id });
        assert!(fx_retry.iter().any(|e| matches!(
            e,
            AppEffect::ExecuteMutation(RemoteMutation::UpdateCustomLists { .. })
        )));
        assert_eq!(s.custom_lists.len(), initial_len + 1);

        // 3. ToggleCustomListPublic persists + emits UpdateCustomLists and rolls back when offline.
        let idx = s.custom_lists.len() - 1;
        let was_public = s.custom_lists[idx].is_public;
        let fx_toggle = dispatch(&mut s, AppAction::ToggleCustomListPublic { index: idx });
        assert!(fx_toggle.contains(&AppEffect::PersistSettings));
        assert!(fx_toggle.iter().any(|e| matches!(
            e,
            AppEffect::ExecuteMutation(RemoteMutation::UpdateCustomLists { .. })
        )));
        assert_eq!(s.custom_lists[idx].is_public, !was_public);

        dispatch(&mut s, AppAction::SetHostOnline(false));
        let fx_off = dispatch(&mut s, AppAction::ConfirmDeleteCustomList { index: idx });
        assert!(!fx_off.iter().any(|e| matches!(e, AppEffect::ExecuteMutation(_))));
        assert!(!fx_off.contains(&AppEffect::PersistSettings));
        assert_eq!(s.custom_lists.len(), initial_len + 1);
    }

    #[test]
    fn entry_deleted_persists_only_changed_media_type() {
        use crate::api::mutations::MutationResult;

        let mut s = AppState::default();
        let fx = dispatch(
            &mut s,
            AppAction::MutationSucceeded(MutationResult::EntryDeleted {
                media_type: MediaType::Manga,
                rate_limit: RateLimitState::default(),
            }),
        );
        let persisted: Vec<MediaType> = fx
            .into_iter()
            .filter_map(|e| match e {
                AppEffect::PersistSyncedList { media_type, .. } => Some(media_type),
                _ => None,
            })
            .collect();
        assert_eq!(persisted, vec![MediaType::Manga]);
    }

    #[test]
    fn clear_cache_resets_all_in_memory_caches() {
        let mut s = AppState::default();
        s.browse_cache_insert("b1".to_owned(), Vec::new(), PageInfo::default());
        s.browse_live_items.push(s.media[0].clone());
        s.browse_live_active = true;
        s.detail_cache_insert(101, MediaDetailData::default());
        s.character_cache_insert(301, CharacterDetailData::default());
        s.staff_cache_insert(401, StaffDetailData::default());
        s.studio_cache_insert("s1".to_owned(), StudioDetailData::default());

        let fx = dispatch(&mut s, AppAction::ClearCache);
        assert!(fx.contains(&AppEffect::ClearCache));
        assert!(s.browse_cache.is_empty());
        assert!(s.browse_cache_order.is_empty());
        assert!(s.browse_live_items.is_empty());
        assert!(!s.browse_live_active);
        assert!(s.detail_cache.is_empty());
        assert!(s.character_cache.is_empty());
        assert!(s.staff_cache.is_empty());
        assert!(s.studio_cache.is_empty());
    }

    #[test]
    fn sign_out_emits_disk_wipe_and_clears_personal_state() {
        use crate::api::auth::AuthStatus;

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 42,
                avatar_url: None,
            },
            ..Default::default()
        };
        s.detail_cache_insert(101, MediaDetailData::default());
        s.browse_cache_insert("b1".to_owned(), Vec::new(), PageInfo::default());
        s.feed_live_loaded = true;
        assert!(s.media.iter().any(|m| m.list_entry.is_some()));

        let fx = dispatch(&mut s, AppAction::SignOut);
        assert!(fx.contains(&AppEffect::DeleteStoredToken));
        assert!(fx.contains(&AppEffect::DeleteSyncedLists));
        assert_eq!(s.auth_status, AuthStatus::SignedOut);
        assert!(s.media.iter().all(|m| m.list_entry.is_none() && !m.is_favourite));
        assert!(s.feed.is_empty());
        assert!(!s.feed_live_loaded);
        assert!(s.detail_cache.is_empty());
        assert!(s.browse_cache.is_empty());
    }

    #[test]
    fn in_flight_request_deduplication_prevents_duplicate_fetches() {
        let mut s = AppState::default();
        let fx1 = dispatch(&mut s, AppAction::FetchMediaDetail { media_id: 101 });
        assert_eq!(fx1, vec![AppEffect::FetchMediaDetail { media_id: 101 }]);

        // Second identical request while in-flight is deduplicated cleanly.
        let fx2 = dispatch(&mut s, AppAction::FetchMediaDetail { media_id: 101 });
        assert!(fx2.is_empty());

        // Completing or failing clears the in-flight marker so retries work.
        dispatch(
            &mut s,
            AppAction::MediaDetailFailed {
                media_id: 101,
                message: "timeout".to_owned(),
            },
        );
        let fx3 = dispatch(&mut s, AppAction::FetchMediaDetail { media_id: 101 });
        assert_eq!(fx3, vec![AppEffect::FetchMediaDetail { media_id: 101 }]);
    }
}
