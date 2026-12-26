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
    MAX_TOASTS, Media, MediaDetailData, MediaListEntry, MediaStatus, MediaType, NoticeTone, Overlay, PageInfo,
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
    /// Distinct custom list names returned by AniList per media type so updates preserve
    /// separate Anime vs Manga custom list sets.
    pub anime_custom_lists: Option<Vec<String>>,
    pub manga_custom_lists: Option<Vec<String>>,
    pub custom_list_error: Option<String>,
    pub rate_limit: RateLimitState,
    pub host_online: bool,
    pub auth_status: AuthStatus,
    pub in_flight_requests: BTreeSet<String>,
    /// Transient media IDs whose optimistic unsaved entry (`id: None`) was removed/undone while
    /// an initial `SaveMediaListEntry` may still be in flight; stores the removed entry as real
    /// rollback payload and deletes once the server returns `id`.
    pub pending_delete_after_save: BTreeMap<i32, MediaListEntry>,
    pub browse_fetched_at: BTreeMap<String, u64>,
    pub detail_fetched_at: BTreeMap<i32, u64>,
    pub character_fetched_at: BTreeMap<i32, u64>,
    pub staff_fetched_at: BTreeMap<i32, u64>,
    pub studio_fetched_at: BTreeMap<String, u64>,
    pub feed_fetched_at: Option<u64>,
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
            anime_custom_lists: None,
            manga_custom_lists: None,
            custom_list_error: None,
            rate_limit: RateLimitState::default(),
            host_online: true,
            auth_status: AuthStatus::SignedOut,
            in_flight_requests: BTreeSet::new(),
            pending_delete_after_save: BTreeMap::new(),
            browse_fetched_at: BTreeMap::new(),
            detail_fetched_at: BTreeMap::new(),
            character_fetched_at: BTreeMap::new(),
            staff_fetched_at: BTreeMap::new(),
            studio_fetched_at: BTreeMap::new(),
            feed_fetched_at: None,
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

    /// Returns schedule slots paired with their resolved [`Media`] (honoring `My List Only`),
    /// looking up `find_media` at most once per slot.
    pub fn filtered_schedule_with_media(&self) -> Vec<(&ScheduleSlot, Option<&Media>)> {
        self.schedule
            .iter()
            .filter(|slot| slot.day == self.schedule_day)
            .filter_map(|slot| {
                let media = self.find_media(slot.media_id);
                if self.schedule_my_list_only && !media.is_some_and(|m| m.list_entry.is_some()) {
                    return None;
                }
                Some((slot, media))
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

    /// Deterministic cache key covering the active `Browse` query, filters, sort, adult flag, and page.
    pub fn browse_cache_key(&self, page: u32) -> String {
        let f = &self.browse_filters;
        format!(
            "{:?}|{:?}|{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{:?}|{}|{}|a{}|p{}",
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
            u8::from(self.settings.show_adult_content),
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
            BrowseSort::Popularity => items.sort_by_key(|a| std::cmp::Reverse(a.popularity)),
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


mod caches;

#[cfg(test)]
mod tests;
