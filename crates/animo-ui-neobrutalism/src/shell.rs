//! Neo-Brutalism v3.2 host wrapper, `UiState`, `AppShell` wiring, `overlay_host`, and `Escape`.
//!
//! Notice the clean boundary:
//! - `AppHostState.core` holds pure `animo_core::AppState` (shared across any skin).
//! - `AppHostState.ui` holds all Neo-Brutalism-specific shell/animation/ephemeral chrome state.
//! - UI actions call [`dispatch_action`], which runs `animo_core::dispatch` and applies any
//!   returned [`AppEffect`]s (scrolling, focus return, etc.) to this skin's widgets.

use std::cell::Cell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use animo_core::{
    AniListClient, ApiError, AppAction, AppEffect, AppState, BrowseFilters, CREDENTIAL_ACCOUNT,
    CREDENTIAL_SERVICE, CharacterDetailData, DEFAULT_CLIENT_ID, FeedItem, FocusSlot, LocalStore,
    Media, MediaDetailData, MediaType, MutationResult, Overlay, PageInfo, RateLimitState,
    RefreshDecision, RemoteMutation, Route, SecretToken, Settings, StaffDetailData,
    StudioDetailData, TTL_BROWSE_SECS, TTL_ENTITY_SECS, TTL_FEED_SECS,
    build_implicit_authorize_url, detail_ttl_secs, dispatch, entity_cache_key,
    evaluate_swr_refresh, execute_remote_mutation, fetch_image_bytes, poster_cache_key,
    unix_now_secs,
};
use animo_tls::NativeTlsConnector;
use neo_brutalism_rune::{
    AppShellConfig, Breakpoint, BreakpointState, ButtonConfig, ButtonVariant, CalendarViewMode,
    NavChoreography, NavItem, NavItemStyle, ScrollState, ThemeContext, app_shell_full, button,
    overlay_host, resolve_breakpoint, resolve_breakpoint_hysteresis, schedule_animation_frame,
    snap_dp, toast_with_action,
};
use rune::{
    Color, Cx, El, Image, ImageCache, Key, KeyEvent, Latest, ScrollPos, Shape, SurfaceFit,
    TextEdit, Tx, Waker, col, el,
};

use crate::components::top_bar;
use crate::theme::{
    MAX_CONTENT_WIDTH_DP, active_skin, focus_slot_key, to_density, to_mode_override, to_toast_tone,
    topbar_h_dp,
};
use crate::views::{
    browse_view, catalog_search_overlay, character_view, confirm_delete_list_overlay,
    cover_lightbox_overlay, detail_view, edit_entry_overlay, feed_view, my_list_view,
    schedule_view, settings_view, staff_view, stats_view, studio_view,
};

/// Stable scroll-container key used by this skin's `AppShell`.
pub const CONTENT_SCROLL_KEY: &str = "animo-scroll-content";

const BROWSE_DEBOUNCE: Duration = Duration::from_millis(280);

fn noop_waker() -> Waker {
    Arc::new(|| {})
}

/// In-memory cache of the active OAuth2 Bearer token so background API workers avoid blocking
/// on OS Secret Service / D-Bus IPC on every GraphQL request.
pub type SessionTokenCache = Arc<Mutex<Option<SecretToken>>>;

#[inline]
fn read_session_token(cache: &SessionTokenCache) -> Option<SecretToken> {
    cache.lock().ok().and_then(|g| g.clone())
}

#[inline]
fn read_or_load_session_token(cache: &SessionTokenCache) -> Result<Option<SecretToken>, String> {
    if let Some(tok) = read_session_token(cache) {
        return Ok(Some(tok));
    }
    let creds = rune::credentials::Credentials::system();
    match creds.read_account(CREDENTIAL_SERVICE, CREDENTIAL_ACCOUNT) {
        Ok(Some(c)) => match SecretToken::from_secret_bytes(c.secret()) {
            Ok(tok) => {
                if let Ok(mut g) = cache.lock() {
                    *g = Some(tok.clone());
                }
                Ok(Some(tok))
            }
            Err(msg) => Err(msg),
        },
        Ok(None) => Ok(None),
        Err(err) => Err(format!("OS vault error: {err}")),
    }
}

/// Waker-backed queue for off-UI background worker events (replaces polled `mpsc::Receiver`).
#[derive(Clone)]
pub struct BgQueue {
    events: Arc<Mutex<VecDeque<BgEvent>>>,
    waker: Arc<Mutex<Waker>>,
}

impl Default for BgQueue {
    fn default() -> Self {
        Self::new(noop_waker())
    }
}

impl BgQueue {
    pub fn new(waker: Waker) -> Self {
        Self {
            events: Arc::new(Mutex::new(VecDeque::new())),
            waker: Arc::new(Mutex::new(waker)),
        }
    }

    pub fn set_waker(&self, waker: Waker) {
        if let Ok(mut guard) = self.waker.lock() {
            *guard = waker;
        }
    }

    pub fn send(&self, event: BgEvent) {
        if let Ok(mut q) = self.events.lock() {
            q.push_back(event);
        }
        let wake = self.waker.lock().ok().map(|w| w.clone());
        if let Some(wake) = wake {
            wake();
        }
    }

    pub fn drain(&self) -> Vec<BgEvent> {
        self.events
            .lock()
            .map(|mut q| q.drain(..).collect())
            .unwrap_or_default()
    }
}

/// Maximum decoded poster covers kept resident in RAM (LRU eviction).
pub const COVER_IMAGE_LRU_CAP: usize = 100;

/// Maximum decoded character/staff portraits kept resident in RAM (LRU eviction).
pub const ENTITY_IMAGE_LRU_CAP: usize = 40;

/// Quiet window before coalesced dirty list/settings writes flush to disk.
pub const DISK_FLUSH_DEBOUNCE_SECS: f64 = 2.0;

/// Bounded LRU cache for decoded GPU images (no interior mutability; promote via [`touch`]).
pub struct LruCache<K, V> {
    cap: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn touch(&mut self, key: &K) {
        if self.map.contains_key(key) {
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                self.order.remove(pos);
            }
            self.order.push_back(key.clone());
        }
    }

    /// Inserts `(key, value)`, promoting it to MRU and returning the evicted LRU key if over cap.
    pub fn insert(&mut self, key: K, value: V) -> Option<K> {
        if let Some(pos) = self.order.iter().position(|k| k == &key) {
            self.order.remove(pos);
        }
        self.map.insert(key.clone(), value);
        self.order.push_back(key);
        if self.order.len() > self.cap
            && let Some(oldest) = self.order.pop_front()
        {
            self.map.remove(&oldest);
            return Some(oldest);
        }
        None
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }
}

/// Persistent `rune::task::serve` worker count for off-UI image decoding/fetching.
pub const IMAGE_WORKER_LANES: usize = 3;

enum ImageJob {
    Avatar {
        viewer_id: i32,
        url: String,
        offline: bool,
        epoch: u64,
        epoch_ref: Arc<AtomicU64>,
        sender: BgQueue,
    },
    Entity {
        key: String,
        url: String,
        offline: bool,
        epoch: u64,
        epoch_ref: Arc<AtomicU64>,
        sender: BgQueue,
    },
    Cover {
        media_id: i32,
        url: String,
        offline: bool,
        epoch: u64,
        epoch_ref: Arc<AtomicU64>,
        sender: BgQueue,
    },
}

/// Bounded round-robin pool of persistent `rune::task::serve` workers preventing thread churn
/// when scrolling rapidly through large poster grids.
#[derive(Default)]
pub struct ImageWorkerPool {
    lanes: Vec<Sender<ImageJob>>,
    next_lane: usize,
}

impl ImageWorkerPool {
    fn ensure_started(&mut self) {
        if !self.lanes.is_empty() {
            return;
        }
        for idx in 0..IMAGE_WORKER_LANES {
            let (tx, rx) = mpsc::channel::<ImageJob>();
            let name = match idx {
                0 => "animo-img-0",
                1 => "animo-img-1",
                _ => "animo-img-2",
            };
            let started = rune::task::serve(name, rx, |job| {
                // Keep a single cache-only LocalStore (never reads/parses prefs.json) and TLS
                // connector alive across every job on this worker thread.
                thread_local! {
                    static WORKER_STORE: Option<LocalStore> = LocalStore::open_cache_default();
                    static WORKER_TLS: Arc<NativeTlsConnector> = Arc::new(NativeTlsConnector);
                }
                let tls = WORKER_TLS.with(Arc::clone);
                WORKER_STORE.with(|store| {
                    match job {
                        ImageJob::Avatar {
                            viewer_id,
                            url,
                            offline,
                            epoch,
                            epoch_ref,
                            sender,
                        } => {
                            let disk_key = entity_cache_key("avatar", viewer_id, &url);
                            if let Some(cached) =
                                store.as_ref().and_then(|st| st.read_named_image_bytes(&disk_key))
                            {
                                sender.send(BgEvent::AvatarBytesReady { bytes: cached });
                                return;
                            }
                            if offline {
                                sender.send(BgEvent::AvatarFailed);
                                return;
                            }
                            match fetch_image_bytes(&url, tls) {
                                Ok(bytes) => {
                                    if epoch_ref.load(Ordering::Relaxed) == epoch
                                        && let Some(st) = store.as_ref()
                                    {
                                        let _ = st.write_named_image_bytes(&disk_key, &bytes);
                                    }
                                    sender.send(BgEvent::AvatarBytesReady { bytes });
                                }
                                Err(_) => sender.send(BgEvent::AvatarFailed),
                            }
                        }
                        ImageJob::Entity {
                            key,
                            url,
                            offline,
                            epoch,
                            epoch_ref,
                            sender,
                        } => {
                            let disk_key = format!("{key}_{}", animo_core::short_url_hash(&url));
                            if let Some(cached) =
                                store.as_ref().and_then(|st| st.read_named_image_bytes(&disk_key))
                            {
                                sender.send(BgEvent::EntityImageBytesReady {
                                    key,
                                    epoch,
                                    bytes: cached,
                                });
                                return;
                            }
                            if offline {
                                sender.send(BgEvent::EntityImageFailed { key, epoch });
                                return;
                            }
                            match fetch_image_bytes(&url, tls) {
                                Ok(bytes) => {
                                    if epoch_ref.load(Ordering::Relaxed) == epoch
                                        && let Some(st) = store.as_ref()
                                    {
                                        let _ = st.write_named_image_bytes(&disk_key, &bytes);
                                    }
                                    sender.send(BgEvent::EntityImageBytesReady {
                                        key,
                                        epoch,
                                        bytes,
                                    });
                                }
                                Err(_) => sender.send(BgEvent::EntityImageFailed { key, epoch }),
                            }
                        }
                        ImageJob::Cover {
                            media_id,
                            url,
                            offline,
                            epoch,
                            epoch_ref,
                            sender,
                        } => {
                            let disk_key = poster_cache_key(media_id, &url);
                            if let Some(cached) =
                                store.as_ref().and_then(|st| st.read_named_image_bytes(&disk_key))
                            {
                                sender.send(BgEvent::CoverBytesReady {
                                    media_id,
                                    epoch,
                                    bytes: cached,
                                });
                                return;
                            }
                            if offline {
                                sender.send(BgEvent::CoverFailed { media_id, epoch });
                                return;
                            }
                            match fetch_image_bytes(&url, tls) {
                                Ok(bytes) => {
                                    if epoch_ref.load(Ordering::Relaxed) == epoch
                                        && let Some(st) = store.as_ref()
                                    {
                                        let _ = st.write_named_image_bytes(&disk_key, &bytes);
                                    }
                                    sender.send(BgEvent::CoverBytesReady {
                                        media_id,
                                        epoch,
                                        bytes,
                                    });
                                }
                                Err(_) => sender.send(BgEvent::CoverFailed { media_id, epoch }),
                            }
                        }
                    }
                });
                ControlFlow::Continue(())
            });
            if started.is_ok() {
                self.lanes.push(tx);
            }
        }
    }

    fn enqueue(&mut self, job: ImageJob) {
        self.ensure_started();
        if self.lanes.is_empty() {
            return;
        }
        let idx = self.next_lane % self.lanes.len();
        self.next_lane = self.next_lane.wrapping_add(1);
        let _ = self.lanes[idx].send(job);
    }
}

/// Serialized off-UI disk write jobs executed strictly in order via `rune::task::serve`.
enum DiskIoJob {
    SaveSettings(Settings),
    SaveSyncedList {
        media_type: MediaType,
        items: Vec<Media>,
        custom_list_names: Vec<String>,
    },
    DeleteSyncedLists,
    ClearCache,
}

/// Lazy handle to the single `rune::task::serve` disk-persistence worker thread with
/// dirty-flag write coalescing (`DISK_FLUSH_DEBOUNCE_SECS` quiet window + immediate `Drop` flush).
///
/// Crucially, marking a list dirty sets only a boolean flag (`dirty_anime` / `dirty_manga`) so
/// rapid mutations (`+1 EP` bursts) perform **zero** `Vec<Media>` cloning until the quiet window
/// expires and a single snapshot is handed off to the background writer (and freed there).
#[derive(Default)]
pub struct DiskIoQueue {
    #[cfg_attr(test, allow(dead_code))]
    tx: Option<Sender<DiskIoJob>>,
    pub dirty_settings: Option<Settings>,
    pub dirty_anime: bool,
    pub dirty_manga: bool,
    dirty_deadline_secs: Option<f64>,
    #[cfg(test)]
    pub flushed_jobs_count: usize,
}

impl DiskIoQueue {
    #[cfg_attr(test, allow(dead_code))]
    fn ensure_started(&mut self) -> Option<&Sender<DiskIoJob>> {
        if self.tx.is_none() {
            let (tx, rx) = mpsc::channel::<DiskIoJob>();
            let mut store_opt: Option<LocalStore> = None;
            let started = rune::task::serve("animo-disk-io", rx, move |job| {
                // Keep one LocalStore alive inside this serial worker so prefs.json is not
                // re-read/re-parsed on every save.
                let store = match &mut store_opt {
                    Some(st) => st,
                    None => {
                        store_opt = LocalStore::open_default();
                        match &mut store_opt {
                            Some(st) => st,
                            None => return ControlFlow::Continue(()),
                        }
                    }
                };
                match job {
                    DiskIoJob::SaveSettings(settings) => {
                        let _ = store.save_settings(&settings);
                    }
                    DiskIoJob::SaveSyncedList {
                        media_type,
                        items,
                        custom_list_names,
                    } => {
                        let _ = store.save_synced_list(media_type, &items, &custom_list_names);
                    }
                    DiskIoJob::DeleteSyncedLists => {
                        let _ = store.delete_synced_lists();
                    }
                    DiskIoJob::ClearCache => {
                        let _ = store.clear_cache();
                    }
                }
                ControlFlow::Continue(())
            });
            if started.is_ok() {
                self.tx = Some(tx);
            }
        }
        self.tx.as_ref()
    }

    fn enqueue(&mut self, job: DiskIoJob) {
        #[cfg(test)]
        {
            let _ = &job;
            self.flushed_jobs_count += 1;
        }
        #[cfg(not(test))]
        if let Some(tx) = self.ensure_started() {
            let _ = tx.send(job);
        }
    }

    pub fn has_dirty(&self) -> bool {
        self.dirty_settings.is_some() || self.dirty_anime || self.dirty_manga
    }

    pub fn remaining_debounce(&self, now_secs: f64) -> Option<Duration> {
        let deadline = self.dirty_deadline_secs?;
        if !self.has_dirty() {
            return None;
        }
        let rem = (deadline - now_secs).max(0.0);
        Some(Duration::from_secs_f64(rem))
    }

    pub fn mark_settings_dirty(&mut self, settings: Settings, now_secs: f64) {
        self.dirty_settings = Some(settings);
        self.dirty_deadline_secs = Some(now_secs + DISK_FLUSH_DEBOUNCE_SECS);
    }

    pub fn mark_list_dirty(&mut self, media_type: MediaType, now_secs: f64) {
        match media_type {
            MediaType::Anime => self.dirty_anime = true,
            MediaType::Manga => self.dirty_manga = true,
        }
        self.dirty_deadline_secs = Some(now_secs + DISK_FLUSH_DEBOUNCE_SECS);
    }

    pub fn drop_pending_lists(&mut self) {
        self.dirty_anime = false;
        self.dirty_manga = false;
        if self.dirty_settings.is_none() {
            self.dirty_deadline_secs = None;
        }
    }

    /// Flushes dirty entries if `now_secs >= dirty_deadline_secs`. Returns `true` if flushed.
    pub fn flush_if_due(&mut self, core: &AppState, now_secs: f64) -> bool {
        if let Some(deadline) = self.dirty_deadline_secs
            && self.has_dirty()
            && now_secs >= deadline
        {
            self.flush_now(core);
            return true;
        }
        false
    }

    /// Immediately snapshots and enqueues all dirty settings and list flags in order.
    pub fn flush_now(&mut self, core: &AppState) {
        self.dirty_deadline_secs = None;
        if let Some(settings) = self.dirty_settings.take() {
            self.enqueue(DiskIoJob::SaveSettings(settings));
        }
        if self.dirty_anime || self.dirty_manga {
            let both = self.dirty_anime && self.dirty_manga;
            if both {
                self.dirty_anime = false;
                self.dirty_manga = false;
                let names: Vec<String> =
                    core.custom_lists.iter().map(|l| l.name.clone()).collect();
                let anime_items: Vec<Media> = core
                    .media
                    .iter()
                    .filter(|m| m.media_type == MediaType::Anime)
                    .cloned()
                    .collect();
                let manga_items: Vec<Media> = core
                    .media
                    .iter()
                    .filter(|m| m.media_type == MediaType::Manga)
                    .cloned()
                    .collect();
                self.enqueue(DiskIoJob::SaveSyncedList {
                    media_type: MediaType::Anime,
                    items: anime_items,
                    custom_list_names: names.clone(),
                });
                self.enqueue(DiskIoJob::SaveSyncedList {
                    media_type: MediaType::Manga,
                    items: manga_items,
                    custom_list_names: names,
                });
            } else {
                let mt = if self.dirty_anime {
                    self.dirty_anime = false;
                    MediaType::Anime
                } else {
                    self.dirty_manga = false;
                    MediaType::Manga
                };
                let custom_list_names: Vec<String> =
                    core.custom_lists.iter().map(|l| l.name.clone()).collect();
                let items: Vec<Media> = core
                    .media
                    .iter()
                    .filter(|m| m.media_type == mt)
                    .cloned()
                    .collect();
                self.enqueue(DiskIoJob::SaveSyncedList {
                    media_type: mt,
                    items,
                    custom_list_names,
                });
            }
        }
    }

    pub fn delete_synced_lists(&mut self) {
        self.drop_pending_lists();
        self.enqueue(DiskIoJob::DeleteSyncedLists);
    }

    pub fn clear_cache(&mut self) {
        self.drop_pending_lists();
        self.enqueue(DiskIoJob::ClearCache);
    }
}

impl Drop for DiskIoQueue {
    fn drop(&mut self) {
        if let Some(settings) = self.dirty_settings.take() {
            self.enqueue(DiskIoJob::SaveSettings(settings));
        }
    }
}

/// Latest-wins outcome returned by `rune::Latest` for debounced live Browse requests.
pub enum BrowseFetchOutcome {
    Loaded {
        cache_key: String,
        items: Vec<Media>,
        page_info: PageInfo,
        rate_limit: RateLimitState,
    },
    Failed(String),
}

/// Events sent from off-UI `rune::task::spawn` workers back to `poll()`.
pub enum BgEvent {
    AuthVerified {
        username: String,
        viewer_id: i32,
        avatar_url: Option<String>,
        from_restore: bool,
    },
    AuthFailed(String),
    AvatarBytesReady {
        bytes: Vec<u8>,
    },
    AvatarFailed,
    ListSynced {
        media_type: MediaType,
        items: Vec<Media>,
        custom_list_names: Vec<String>,
        rate_limit: RateLimitState,
        from_cache: bool,
    },
    SyncFailed {
        message: String,
        unauthorized: bool,
    },
    SyncFinished,
    CoverBytesReady {
        media_id: i32,
        epoch: u64,
        bytes: Vec<u8>,
    },
    CoverFailed {
        media_id: i32,
        epoch: u64,
    },
    BrowseCached {
        cache_key: String,
        items: Vec<Media>,
        page_info: PageInfo,
    },
    MediaDetailLoaded {
        media_id: i32,
        data: MediaDetailData,
        rate_limit: RateLimitState,
    },
    MediaDetailFailed {
        media_id: i32,
        message: String,
    },
    CharacterDetailLoaded {
        id: i32,
        data: CharacterDetailData,
        rate_limit: RateLimitState,
    },
    CharacterDetailFailed {
        id: i32,
        message: String,
    },
    StaffDetailLoaded {
        id: i32,
        data: StaffDetailData,
        rate_limit: RateLimitState,
    },
    StaffDetailFailed {
        id: i32,
        message: String,
    },
    StudioDetailLoaded {
        cache_key: String,
        id: i32,
        data: StudioDetailData,
        rate_limit: RateLimitState,
    },
    StudioDetailFailed {
        id: i32,
        cache_key: String,
        message: String,
    },
    FeedLoaded {
        items: Vec<FeedItem>,
        rate_limit: RateLimitState,
    },
    FeedFailed {
        message: String,
    },
    EntityImageBytesReady {
        key: String,
        epoch: u64,
        bytes: Vec<u8>,
    },
    EntityImageFailed {
        key: String,
        epoch: u64,
    },
    MutationSucceeded(MutationResult),
    MutationFailed {
        mutation: RemoteMutation,
        message: String,
        unauthorized: bool,
    },
}

/// Which date field inside `Edit Entry` currently owns the floating `DatePicker` popover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditDateTarget {
    Start,
    Completed,
}

/// Ephemeral UI-chrome state owned exclusively by `animo-ui-neobrutalism`.
pub struct UiState {
    pub bp_state: BreakpointState,
    pub choreography: NavChoreography,
    pub bp_initialized: Cell<bool>,
    pub last_viewport_w: Cell<f32>,
    pub last_scale_factor: Cell<f32>,
    pub last_covers_sig: u64,
    pub last_poll_secs: Option<f64>,
    pub sidebar_collapsed: bool,
    pub sidebar_width_dp: f32,
    pub scroll: ScrollState,
    pub open_dropdown_id: Option<String>,
    pub dropdown_hi: usize,
    pub calendar_open: bool,
    pub edit_date_picker_open: Option<EditDateTarget>,
    pub edit_date_visible_ym: (i32, u8),
    pub edit_date_view_mode: CalendarViewMode,
    pub browse_more_open: bool,
    pub browse_genres_open: bool,
    pub spoiler_tags_open: bool,
    pub char_spoiler_open: bool,
    pub open_review_idx: Option<usize>,
    pub detail_score_hover: Option<usize>,
    pub stats_score_hover: Option<usize>,
    pub stats_heatmap_hover: Option<usize>,
    pub list_search_edit: TextEdit,
    pub browse_search_edit: TextEdit,
    pub catalog_search_edit: TextEdit,
    pub edit_notes_edit: TextEdit,
    pub feed_composer_edit: TextEdit,
    pub custom_list_edit: TextEdit,
    pub client_id_edit: TextEdit,
    pub access_token_edit: TextEdit,
    pub advanced_auth_open: bool,
    pub syncing: bool,
    pub oauth_cancel: Option<Arc<AtomicBool>>,
    pub viewer_avatar: Option<Image>,
    pub viewer_avatar_pending: bool,
    pub viewer_avatar_attempted: bool,
    pub image_cache: ImageCache,
    pub cover_images: LruCache<i32, Image>,
    pub cover_pending: HashSet<i32>,
    pub cover_attempted: HashSet<i32>,
    pub entity_images: LruCache<String, Image>,
    pub entity_pending: HashSet<String>,
    pub entity_attempted: HashSet<String>,
    pub cache_epoch: Arc<AtomicU64>,
    pub token_cache: SessionTokenCache,
    pub bg: BgQueue,
    pub disk_io: DiskIoQueue,
    pub img_pool: ImageWorkerPool,
    pub browse_latest: Latest<BrowseFetchOutcome>,
}

impl Default for UiState {
    fn default() -> Self {
        let waker = noop_waker();
        Self {
            bp_state: BreakpointState::new(1280.0),
            choreography: NavChoreography::from_width(1280.0),
            bp_initialized: Cell::new(false),
            last_viewport_w: Cell::new(1280.0),
            last_scale_factor: Cell::new(1.0),
            last_covers_sig: 0,
            last_poll_secs: None,
            sidebar_collapsed: false,
            sidebar_width_dp: neo_brutalism_rune::SIDEBAR_WIDTH_DP,
            scroll: ScrollState::default(),
            open_dropdown_id: None,
            dropdown_hi: 0,
            calendar_open: false,
            edit_date_picker_open: None,
            edit_date_visible_ym: (2026, 12),
            edit_date_view_mode: CalendarViewMode::Days,
            browse_more_open: false,
            browse_genres_open: false,
            spoiler_tags_open: false,
            char_spoiler_open: false,
            open_review_idx: Some(0),
            detail_score_hover: None,
            stats_score_hover: None,
            stats_heatmap_hover: None,
            list_search_edit: TextEdit::new(""),
            browse_search_edit: TextEdit::new(""),
            catalog_search_edit: TextEdit::new(""),
            edit_notes_edit: TextEdit::new(""),
            feed_composer_edit: TextEdit::new(""),
            custom_list_edit: TextEdit::new(""),
            client_id_edit: TextEdit::new(""),
            access_token_edit: TextEdit::new(""),
            advanced_auth_open: false,
            syncing: false,
            oauth_cancel: None,
            viewer_avatar: None,
            viewer_avatar_pending: false,
            viewer_avatar_attempted: false,
            image_cache: ImageCache::new(waker.clone()),
            cover_images: LruCache::new(COVER_IMAGE_LRU_CAP),
            cover_pending: HashSet::new(),
            cover_attempted: HashSet::new(),
            entity_images: LruCache::new(ENTITY_IMAGE_LRU_CAP),
            entity_pending: HashSet::new(),
            entity_attempted: HashSet::new(),
            cache_epoch: Arc::new(AtomicU64::new(0)),
            token_cache: Arc::new(Mutex::new(None)),
            bg: BgQueue::new(waker.clone()),
            disk_io: DiskIoQueue::default(),
            img_pool: ImageWorkerPool::default(),
            browse_latest: Latest::new(waker).debounce(BROWSE_DEBOUNCE),
        }
    }
}

/// `AppSpec::setup` hook wiring the host's real `Waker` into `ImageCache`, `BgQueue`, and
/// `Latest` so decoded images and async results reliably schedule repaints.
pub fn setup(s: &mut AppHostState, waker: Waker) {
    s.ui.image_cache = ImageCache::new(waker.clone());
    s.ui.cover_images.clear();
    s.ui.cover_pending.clear();
    s.ui.cover_attempted.clear();
    s.ui.entity_images.clear();
    s.ui.entity_pending.clear();
    s.ui.entity_attempted.clear();
    s.ui.viewer_avatar = None;
    s.ui.viewer_avatar_pending = false;
    s.ui.viewer_avatar_attempted = false;
    s.ui.bg.set_waker(waker.clone());
    s.ui.browse_latest.set_waker(waker);
}

/// Composition state pairing headless [`AppState`] with Neo-Brutalism's [`UiState`].
#[derive(Default)]
pub struct AppHostState {
    pub core: AppState,
    pub ui: UiState,
}

impl Drop for AppHostState {
    fn drop(&mut self) {
        self.ui.disk_io.flush_now(&self.core);
    }
}

impl AppHostState {
    /// Immediately snaps breakpoint and choreography to `width_dp` (`NavChoreography::snap_to`)
    /// so cold launches, snapshot scenes, and tests never stall mid-transition.
    pub fn snap_breakpoint(&mut self, width_dp: f32) {
        let bp = resolve_breakpoint(width_dp);
        self.ui.bp_state = BreakpointState::from_breakpoint(bp);
        self.ui.choreography.snap_to(bp);
        self.ui.bp_initialized.set(true);
        self.ui.last_viewport_w.set(width_dp);
    }

    /// Synchronizes responsive breakpoint hysteresis and nav choreography.
    pub fn sync_breakpoint(&mut self, width_dp: f32) {
        if !self.ui.bp_initialized.get() {
            self.snap_breakpoint(width_dp);
            return;
        }
        let prev = self.ui.bp_state.current();
        self.ui.bp_state.update(width_dp);
        let next = self.ui.bp_state.current();
        if next != prev || self.ui.choreography.target != next.nav_surface() {
            self.ui
                .choreography
                .set_breakpoint(next, self.core.settings.reduced_motion);
        }
    }

    /// Executes an [`AppAction`] through `animo-core` and applies all returned [`AppEffect`]s.
    pub fn dispatch_action(&mut self, action: AppAction, tx: &mut Tx) {
        if matches!(action, AppAction::OpenOverlay { .. } | AppAction::OpenEditEntry { .. }) {
            self.ui.open_dropdown_id = None;
            self.ui.calendar_open = false;
            self.ui.edit_date_picker_open = None;
        }
        if matches!(action, AppAction::CloseOverlay) {
            self.ui.edit_date_picker_open = None;
            self.ui.open_dropdown_id = None;
        }
        let cancelled_sign_in = matches!(action, AppAction::CancelSignIn);
        if cancelled_sign_in && let Some(flag) = self.ui.oauth_cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
        let opened_edit = matches!(action, AppAction::OpenEditEntry { .. });
        let opened_catalog = matches!(
            action,
            AppAction::OpenOverlay {
                overlay: Overlay::CatalogSearch,
                ..
            }
        );
        let was_offline = self.core.settings.offline_read_only;
        for effect in dispatch(&mut self.core, action) {
            match effect {
                AppEffect::ScrollToY(y) => tx.scroll_to_y(CONTENT_SCROLL_KEY, y),
                AppEffect::RestoreFocus(slot) => tx.focus(focus_slot_key(slot), true),
                AppEffect::PersistSettings => {
                    let now = self.ui.last_poll_secs.unwrap_or(0.0);
                    self.ui
                        .disk_io
                        .mark_settings_dirty(self.core.settings.clone(), now);
                    if let Some(delay) = self.ui.disk_io.remaining_debounce(now) {
                        tx.wake_after(delay);
                    }
                }
                AppEffect::PersistSyncedList { media_type } => {
                    let now = self.ui.last_poll_secs.unwrap_or(0.0);
                    self.ui.disk_io.mark_list_dirty(media_type, now);
                    if let Some(delay) = self.ui.disk_io.remaining_debounce(now) {
                        tx.wake_after(delay);
                    }
                }
                AppEffect::ClearCache => {
                    self.ui.cache_epoch.fetch_add(1, Ordering::Relaxed);
                    self.ui.cover_images.clear();
                    self.ui.cover_pending.clear();
                    self.ui.cover_attempted.clear();
                    self.ui.entity_images.clear();
                    self.ui.entity_pending.clear();
                    self.ui.entity_attempted.clear();
                    self.ui.viewer_avatar = None;
                    self.ui.viewer_avatar_pending = false;
                    self.ui.viewer_avatar_attempted = false;
                    self.ui.disk_io.clear_cache();
                }
                AppEffect::DeleteSyncedLists => {
                    self.ui.cache_epoch.fetch_add(1, Ordering::Relaxed);
                    self.ui.cover_images.clear();
                    self.ui.cover_pending.clear();
                    self.ui.cover_attempted.clear();
                    self.ui.entity_images.clear();
                    self.ui.entity_pending.clear();
                    self.ui.entity_attempted.clear();
                    self.ui.disk_io.delete_synced_lists();
                }
                AppEffect::OpenExternalUrl(url) => {
                    if let Err(err) = tx.open_url_redacted(&url) {
                        self.core.push_toast(
                            "Could Not Open Browser",
                            err.to_string(),
                            animo_core::NoticeTone::Warning,
                            None,
                        );
                    }
                }
                AppEffect::StartLoopbackAuth => {
                    if let Some(prev) = self.ui.oauth_cancel.take() {
                        prev.store(true, Ordering::Relaxed);
                    }
                    let cid = if self.core.settings.anilist_client_id.trim().is_empty() {
                        DEFAULT_CLIENT_ID
                    } else {
                        self.core.settings.anilist_client_id.trim()
                    };
                    // Use AniList's canonical Implicit Grant URL (no mismatched `redirect_uri` query).
                    let url = match build_implicit_authorize_url(cid) {
                        Ok(u) => u,
                        Err(msg) => {
                            let _ = dispatch(&mut self.core, AppAction::AuthFailed(msg));
                            continue;
                        }
                    };
                    let cancel = Arc::new(AtomicBool::new(false));
                    if let Err(msg) = crate::oauth_server::spawn_loopback_listener(
                        self.ui.bg.clone(),
                        self.ui.token_cache.clone(),
                        self.core.settings.offline_read_only,
                        cancel.clone(),
                    ) {
                        let _ = dispatch(&mut self.core, AppAction::AuthFailed(msg));
                        continue;
                    }
                    self.ui.oauth_cancel = Some(cancel);
                    if let Err(err) = tx.open_url_redacted(&url) {
                        if let Some(flag) = self.ui.oauth_cancel.take() {
                            flag.store(true, Ordering::Relaxed);
                        }
                        let _ = dispatch(
                            &mut self.core,
                            AppAction::AuthFailed(format!("Could not open browser: {err}")),
                        );
                    }
                }
                AppEffect::FetchBrowsePage {
                    cache_key,
                    media_type,
                    filters,
                    page,
                    per_page,
                } => {
                    let offline = self.core.settings.offline_read_only;
                    let show_adult = self.core.settings.show_adult_content;
                    let quota_rem = self.core.rate_limit.remaining;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let input: (String, MediaType, BrowseFilters, u32, u32, bool, bool, u32) = (
                        cache_key,
                        media_type,
                        filters,
                        page,
                        per_page,
                        show_adult,
                        offline,
                        quota_rem,
                    );
                    self.ui.browse_latest.request(
                        input,
                        move |(
                            cache_key,
                            media_type,
                            filters,
                            page,
                            per_page,
                            show_adult,
                            offline,
                            quota_rem,
                        )| {
                            let store = LocalStore::open_cache_default();
                            let now = unix_now_secs();
                            if let Some((items, page_info, fetched_at)) =
                                store.as_ref().and_then(|st| st.load_browse_page(&cache_key))
                            {
                                let decision = evaluate_swr_refresh(
                                    fetched_at,
                                    now,
                                    TTL_BROWSE_SECS,
                                    quota_rem,
                                );
                                if offline
                                    || matches!(
                                        decision,
                                        RefreshDecision::Fresh
                                            | RefreshDecision::ServeStale
                                            | RefreshDecision::Paused
                                    )
                                {
                                    return BrowseFetchOutcome::Loaded {
                                        cache_key,
                                        items,
                                        page_info,
                                        rate_limit: RateLimitState {
                                            remaining: quota_rem,
                                            ..RateLimitState::default()
                                        },
                                    };
                                }
                                sender.send(BgEvent::BrowseCached {
                                    cache_key: cache_key.clone(),
                                    items,
                                    page_info,
                                });
                            }
                            let opt_token = read_session_token(&token_cache);
                            let mut client =
                                AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                            client.set_bearer_token(opt_token);
                            match client.fetch_browse_page(
                                media_type, &filters, page, per_page, show_adult, offline,
                            ) {
                                Ok((items, page_info, rate_limit)) => {
                                    if let Some(st) = store.as_ref() {
                                        let _ = st.save_browse_page(
                                            &cache_key,
                                            &items,
                                            page_info,
                                            unix_now_secs(),
                                        );
                                    }
                                    BrowseFetchOutcome::Loaded {
                                        cache_key,
                                        items,
                                        page_info,
                                        rate_limit,
                                    }
                                }
                                Err(err) => BrowseFetchOutcome::Failed(err.to_string()),
                            }
                        },
                    );
                }
                AppEffect::FetchMediaDetail { media_id } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let media_status = self.core.find_media(media_id).map(|m| m.status);
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-media-detail", move || {
                        let store = LocalStore::open_cache_default();
                        let ttl = detail_ttl_secs(media_status);
                        if let Some((cached, fetched_at)) =
                            store.as_ref().and_then(|st| st.load_media_detail(media_id))
                        {
                            let decision =
                                evaluate_swr_refresh(fetched_at, unix_now_secs(), ttl, quota_rem);
                            sender.send(BgEvent::MediaDetailLoaded {
                                media_id,
                                data: cached,
                                rate_limit: RateLimitState {
                                    remaining: quota_rem,
                                    ..RateLimitState::default()
                                },
                            });
                            if offline
                                || matches!(
                                    decision,
                                    RefreshDecision::Fresh
                                        | RefreshDecision::ServeStale
                                        | RefreshDecision::Paused
                                )
                            {
                                return;
                            }
                        }
                        let opt_token = read_session_token(&token_cache);
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(opt_token);
                        match client.fetch_media_detail(media_id, offline) {
                            Ok((data, rate_limit)) => {
                                if let Some(st) = store.as_ref() {
                                    let _ =
                                        st.save_media_detail(media_id, &data, unix_now_secs());
                                }
                                sender.send(BgEvent::MediaDetailLoaded {
                                    media_id,
                                    data,
                                    rate_limit,
                                });
                            }
                            Err(err) => {
                                sender.send(BgEvent::MediaDetailFailed {
                                    media_id,
                                    message: err.to_string(),
                                });
                            }
                        }
                    });
                }
                AppEffect::FetchCharacterDetail { id } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-character-detail", move || {
                        let store = LocalStore::open_cache_default();
                        if let Some((cached, fetched_at)) =
                            store.as_ref().and_then(|st| st.load_character_detail(id))
                        {
                            let decision = evaluate_swr_refresh(
                                fetched_at,
                                unix_now_secs(),
                                TTL_ENTITY_SECS,
                                quota_rem,
                            );
                            sender.send(BgEvent::CharacterDetailLoaded {
                                id,
                                data: cached,
                                rate_limit: RateLimitState {
                                    remaining: quota_rem,
                                    ..RateLimitState::default()
                                },
                            });
                            if offline
                                || matches!(
                                    decision,
                                    RefreshDecision::Fresh
                                        | RefreshDecision::ServeStale
                                        | RefreshDecision::Paused
                                )
                            {
                                return;
                            }
                        }
                        let opt_token = read_session_token(&token_cache);
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(opt_token);
                        match client.fetch_character_detail(id, offline) {
                            Ok((data, rate_limit)) => {
                                if let Some(st) = store.as_ref() {
                                    let _ =
                                        st.save_character_detail(id, &data, unix_now_secs());
                                }
                                sender.send(BgEvent::CharacterDetailLoaded {
                                    id,
                                    data,
                                    rate_limit,
                                });
                            }
                            Err(err) => {
                                sender.send(BgEvent::CharacterDetailFailed {
                                    id,
                                    message: err.to_string(),
                                });
                            }
                        }
                    });
                }
                AppEffect::FetchStaffDetail { id } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-staff-detail", move || {
                        let store = LocalStore::open_cache_default();
                        if let Some((cached, fetched_at)) =
                            store.as_ref().and_then(|st| st.load_staff_detail(id))
                        {
                            let decision = evaluate_swr_refresh(
                                fetched_at,
                                unix_now_secs(),
                                TTL_ENTITY_SECS,
                                quota_rem,
                            );
                            sender.send(BgEvent::StaffDetailLoaded {
                                id,
                                data: cached,
                                rate_limit: RateLimitState {
                                    remaining: quota_rem,
                                    ..RateLimitState::default()
                                },
                            });
                            if offline
                                || matches!(
                                    decision,
                                    RefreshDecision::Fresh
                                        | RefreshDecision::ServeStale
                                        | RefreshDecision::Paused
                                )
                            {
                                return;
                            }
                        }
                        let opt_token = read_session_token(&token_cache);
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(opt_token);
                        match client.fetch_staff_detail(id, offline) {
                            Ok((data, rate_limit)) => {
                                if let Some(st) = store.as_ref() {
                                    let _ = st.save_staff_detail(id, &data, unix_now_secs());
                                }
                                sender.send(BgEvent::StaffDetailLoaded {
                                    id,
                                    data,
                                    rate_limit,
                                });
                            }
                            Err(err) => {
                                sender.send(BgEvent::StaffDetailFailed {
                                    id,
                                    message: err.to_string(),
                                });
                            }
                        }
                    });
                }
                AppEffect::FetchStudioDetail {
                    cache_key,
                    id,
                    page,
                    sort,
                    main_only,
                } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-studio-detail", move || {
                        let store = LocalStore::open_cache_default();
                        if let Some((cached, fetched_at)) =
                            store.as_ref().and_then(|st| st.load_studio_detail(&cache_key))
                        {
                            let decision = evaluate_swr_refresh(
                                fetched_at,
                                unix_now_secs(),
                                TTL_ENTITY_SECS,
                                quota_rem,
                            );
                            sender.send(BgEvent::StudioDetailLoaded {
                                cache_key: cache_key.clone(),
                                id,
                                data: cached,
                                rate_limit: RateLimitState {
                                    remaining: quota_rem,
                                    ..RateLimitState::default()
                                },
                            });
                            if offline
                                || matches!(
                                    decision,
                                    RefreshDecision::Fresh
                                        | RefreshDecision::ServeStale
                                        | RefreshDecision::Paused
                                )
                            {
                                return;
                            }
                        }
                        let opt_token = read_session_token(&token_cache);
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(opt_token);
                        match client.fetch_studio_detail(
                            id,
                            page,
                            animo_core::STUDIO_PER_PAGE,
                            sort,
                            main_only,
                            offline,
                        ) {
                            Ok((data, rate_limit)) => {
                                if let Some(st) = store.as_ref() {
                                    let _ = st.save_studio_detail(
                                        &cache_key,
                                        &data,
                                        unix_now_secs(),
                                    );
                                }
                                sender.send(BgEvent::StudioDetailLoaded {
                                    cache_key,
                                    id,
                                    data,
                                    rate_limit,
                                });
                            }
                            Err(err) => {
                                sender.send(BgEvent::StudioDetailFailed {
                                    id,
                                    cache_key,
                                    message: err.to_string(),
                                });
                            }
                        }
                    });
                }
                AppEffect::FetchFeed {
                    viewer_id,
                    title_lang,
                } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-fetch-feed", move || {
                        let store = LocalStore::open_cache_default();
                        if let Some((cached, fetched_at)) =
                            store.as_ref().and_then(|st| st.load_feed())
                        {
                            let decision = evaluate_swr_refresh(
                                fetched_at,
                                unix_now_secs(),
                                TTL_FEED_SECS,
                                quota_rem,
                            );
                            sender.send(BgEvent::FeedLoaded {
                                items: cached,
                                rate_limit: RateLimitState {
                                    remaining: quota_rem,
                                    ..RateLimitState::default()
                                },
                            });
                            if offline
                                || matches!(
                                    decision,
                                    RefreshDecision::Fresh
                                        | RefreshDecision::ServeStale
                                        | RefreshDecision::Paused
                                )
                            {
                                return;
                            }
                        }
                        let opt_token = match read_or_load_session_token(&token_cache) {
                            Ok(tok) => tok,
                            Err(msg) => {
                                sender.send(BgEvent::FeedFailed { message: msg });
                                return;
                            }
                        };
                        let Some(token) = opt_token else {
                            sender.send(BgEvent::FeedFailed {
                                message: "Sign in to load your AniList feed.".to_owned(),
                            });
                            return;
                        };
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token));
                        match client.fetch_feed(viewer_id, title_lang, offline) {
                            Ok((items, rate_limit)) => {
                                if let Some(st) = store.as_ref() {
                                    let _ = st.save_feed(&items, unix_now_secs());
                                }
                                sender.send(BgEvent::FeedLoaded { items, rate_limit });
                            }
                            Err(err) => {
                                sender.send(BgEvent::FeedFailed {
                                    message: err.to_string(),
                                });
                            }
                        }
                    });
                }
                AppEffect::VerifyAndStoreToken(secret) => {
                    let offline = self.core.settings.offline_read_only;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-verify-token", move || {
                        let mut client =
                            AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(secret.clone()));
                        match client.fetch_viewer(offline) {
                            Ok(viewer) => {
                                let creds = rune::credentials::Credentials::system();
                                if let Err(err) = creds.write_account(
                                    CREDENTIAL_SERVICE,
                                    CREDENTIAL_ACCOUNT,
                                    secret.expose().as_bytes(),
                                ) {
                                    sender.send(BgEvent::AuthFailed(format!(
                                        "Could not save token to OS vault: {err}"
                                    )));
                                    return;
                                }
                                if let Ok(mut g) = token_cache.lock() {
                                    *g = Some(secret);
                                }
                                sender.send(BgEvent::AuthVerified {
                                    username: viewer.name,
                                    viewer_id: viewer.id,
                                    avatar_url: viewer.avatar_url,
                                    from_restore: false,
                                });
                            }
                            Err(err) => {
                                sender.send(BgEvent::AuthFailed(err.to_string()));
                            }
                        }
                    });
                }
                AppEffect::SyncAccountData { viewer_id } => {
                    self.ui.syncing = true;
                    let offline = self.core.settings.offline_read_only;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-sync-lists", move || {
                        let token = match read_or_load_session_token(&token_cache) {
                            Ok(Some(t)) => t,
                            Ok(None) => {
                                sender.send(BgEvent::SyncFailed {
                                    message: "No stored token found in OS vault.".to_owned(),
                                    unauthorized: true,
                                });
                                sender.send(BgEvent::SyncFinished);
                                return;
                            }
                            Err(msg) => {
                                let unauth = !msg.starts_with("OS vault error:");
                                sender.send(BgEvent::SyncFailed {
                                    message: msg,
                                    unauthorized: unauth,
                                });
                                sender.send(BgEvent::SyncFinished);
                                return;
                            }
                        };
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token));
                        for mt in [MediaType::Anime, MediaType::Manga] {
                            match client.fetch_media_list_collection(viewer_id, mt, offline) {
                                Ok((items, custom_list_names, rate_limit)) => {
                                    sender.send(BgEvent::ListSynced {
                                        media_type: mt,
                                        items,
                                        custom_list_names,
                                        rate_limit,
                                        from_cache: false,
                                    });
                                }
                                Err(err) => {
                                    let unauthorized = matches!(err, ApiError::Unauthorized);
                                    sender.send(BgEvent::SyncFailed {
                                        message: err.to_string(),
                                        unauthorized,
                                    });
                                    break;
                                }
                            }
                        }
                        sender.send(BgEvent::SyncFinished);
                    });
                }
                AppEffect::ExecuteMutation(mutation) => {
                    let offline = self.core.settings.offline_read_only;
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-mutation", move || {
                        let token = match read_or_load_session_token(&token_cache) {
                            Ok(Some(t)) => t,
                            Ok(None) => {
                                sender.send(BgEvent::MutationFailed {
                                    mutation,
                                    message: "Sign in to sync changes with AniList.".to_owned(),
                                    unauthorized: true,
                                });
                                return;
                            }
                            Err(msg) => {
                                let unauth = !msg.starts_with("OS vault error:");
                                sender.send(BgEvent::MutationFailed {
                                    mutation,
                                    message: msg,
                                    unauthorized: unauth,
                                });
                                return;
                            }
                        };
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token));
                        match execute_remote_mutation(&mut client, &mutation, offline) {
                            Ok(result) => {
                                sender.send(BgEvent::MutationSucceeded(result));
                            }
                            Err(err) => {
                                let unauthorized = matches!(err, ApiError::Unauthorized);
                                sender.send(BgEvent::MutationFailed {
                                    mutation,
                                    message: err.to_string(),
                                    unauthorized,
                                });
                            }
                        }
                    });
                }
                AppEffect::DeleteStoredToken => {
                    if let Some(flag) = self.ui.oauth_cancel.take() {
                        flag.store(true, Ordering::Relaxed);
                    }
                    if let Ok(mut g) = self.ui.token_cache.lock() {
                        *g = None;
                    }
                    self.ui.viewer_avatar = None;
                    self.ui.viewer_avatar_pending = false;
                    self.ui.viewer_avatar_attempted = false;
                    // Always run OS credential store calls off the UI thread.
                    let _ = rune::task::spawn("animo-delete-token", || {
                        let creds = rune::credentials::Credentials::system();
                        let _ = creds.delete_account(CREDENTIAL_SERVICE, CREDENTIAL_ACCOUNT);
                        let _ = creds.delete(CREDENTIAL_SERVICE);
                    });
                }
            }
        }
        if was_offline && !self.core.settings.offline_read_only {
            self.ui.cover_attempted.clear();
            self.ui.entity_attempted.clear();
            self.ui.viewer_avatar_attempted = false;
        }
        if opened_edit {
            let notes = self
                .core
                .edit_draft
                .as_ref()
                .map(|d| d.notes.as_str())
                .unwrap_or("");
            self.ui.edit_notes_edit = TextEdit::new(notes);
            let ym = self
                .core
                .edit_draft
                .as_ref()
                .and_then(|d| d.started_at.or(d.completed_at))
                .map_or((self.core.today.year, self.core.today.month), |d| {
                    (d.year, d.month)
                });
            self.ui.edit_date_visible_ym = ym;
            self.ui.edit_date_view_mode = CalendarViewMode::Days;
            self.ui.edit_date_picker_open = None;
        }
        if opened_catalog {
            self.ui.catalog_search_edit = TextEdit::new(&self.core.catalog_search_query);
        }
    }

    /// Handles `Escape` with strict precedence:
    /// UI dropdown → UI calendar → Core overlay (restoring focus) → Core dossier back stack.
    pub fn handle_escape(&mut self, tx: &mut Tx) -> bool {
        if self.ui.open_dropdown_id.take().is_some() {
            return true;
        }
        if self.ui.edit_date_picker_open.take().is_some() {
            return true;
        }
        if self.ui.calendar_open {
            self.ui.calendar_open = false;
            return true;
        }
        if self.core.overlay.is_some() {
            self.dispatch_action(AppAction::CloseOverlay, tx);
            return true;
        }
        if !self.core.nav.stack.is_empty() {
            self.dispatch_action(AppAction::GoBack, tx);
            return true;
        }
        false
    }
}

fn nav_icon_list(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(vec![[2.5, 4.0], [13.5, 4.0]], w, color)
            .stroke(vec![[2.5, 8.0], [13.5, 8.0]], w, color)
            .stroke(vec![[2.5, 12.0], [13.5, 12.0]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_browse(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(
                vec![[2.5, 2.5], [7.0, 2.5], [7.0, 7.0], [2.5, 7.0], [2.5, 2.5]],
                w,
                color,
            )
            .stroke(
                vec![
                    [9.0, 2.5],
                    [13.5, 2.5],
                    [13.5, 7.0],
                    [9.0, 7.0],
                    [9.0, 2.5],
                ],
                w,
                color,
            )
            .stroke(
                vec![
                    [2.5, 9.0],
                    [7.0, 9.0],
                    [7.0, 13.5],
                    [2.5, 13.5],
                    [2.5, 9.0],
                ],
                w,
                color,
            )
            .stroke(
                vec![
                    [9.0, 9.0],
                    [13.5, 9.0],
                    [13.5, 13.5],
                    [9.0, 13.5],
                    [9.0, 9.0],
                ],
                w,
                color,
            )
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_schedule(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(
                vec![
                    [2.5, 4.5],
                    [13.5, 4.5],
                    [13.5, 13.5],
                    [2.5, 13.5],
                    [2.5, 4.5],
                ],
                w,
                color,
            )
            .stroke(vec![[2.5, 7.5], [13.5, 7.5]], w, color)
            .stroke(vec![[5.5, 2.5], [5.5, 5.5]], w, color)
            .stroke(vec![[10.5, 2.5], [10.5, 5.5]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_stats(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(vec![[2.5, 13.5], [13.5, 13.5]], w, color)
            .stroke(vec![[4.5, 13.5], [4.5, 8.5]], w, color)
            .stroke(vec![[8.0, 13.5], [8.0, 3.5]], w, color)
            .stroke(vec![[11.5, 13.5], [11.5, 6.5]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn nav_icon_feed(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(
                vec![
                    [2.5, 3.5],
                    [13.5, 3.5],
                    [13.5, 10.5],
                    [7.5, 10.5],
                    [4.5, 13.5],
                    [4.5, 10.5],
                    [2.5, 10.5],
                    [2.5, 3.5],
                ],
                w,
                color,
            )
            .view_box(16.0, 16.0),
    )
}

fn route_nav_items(origin: Route, compact: bool) -> Vec<NavItem<'static>> {
    let mut items = vec![
        NavItem::new("nav-my-list", "My List", "L", origin == Route::MyList)
            .with_shape(nav_icon_list),
        NavItem::new("nav-browse", "Browse", "B", origin == Route::Browse)
            .with_shape(nav_icon_browse),
        NavItem::new("nav-schedule", "Schedule", "S", origin == Route::Schedule)
            .with_shape(nav_icon_schedule),
        NavItem::new("nav-stats", "Stats", "T", origin == Route::Stats)
            .with_shape(nav_icon_stats),
        NavItem::new("nav-feed", "Feed", "F", origin == Route::Feed).with_shape(nav_icon_feed),
    ];
    if !compact {
        items.push(
            NavItem::new("nav-settings", "Settings", "G", origin == Route::Settings)
                .with_shape(crate::components::icon_settings),
        );
    }
    items
}

/// Lightweight signature covering every state input read by [`queue_visible_covers`].
/// Lets `poll()` skip filtering/sorting `state.core.media` when nothing relevant changed.
fn compute_covers_signature(s: &AppHostState) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.core.nav.current.hash(&mut h);
    s.core.settings.offline_read_only.hash(&mut h);
    s.core.list_media_type.hash(&mut h);
    s.core.list_status.hash(&mut h);
    s.core.list_sort.hash(&mut h);
    s.core.list_page.hash(&mut h);
    s.core.list_query.hash(&mut h);
    s.core.browse_page.hash(&mut h);
    s.core.browse_live_active.hash(&mut h);
    s.core.browse_loading.hash(&mut h);
    s.core.studio_page.hash(&mut h);
    s.core.studio_sort.hash(&mut h);
    s.core.studio_main_only.hash(&mut h);
    s.core.stats_favs_page.hash(&mut h);
    s.core.detail_recs_page.hash(&mut h);
    s.core.media.len().hash(&mut h);
    s.core.browse_live_items.len().hash(&mut h);
    s.core.detail_cache.len().hash(&mut h);
    s.core.character_cache.len().hash(&mut h);
    s.core.staff_cache.len().hash(&mut h);
    s.core.studio_cache.len().hash(&mut h);
    s.ui.cache_epoch.load(Ordering::Relaxed).hash(&mut h);
    s.ui.cover_pending.len().hash(&mut h);
    s.ui.cover_images.len().hash(&mut h);
    s.ui.cover_attempted.len().hash(&mut h);
    s.ui.entity_pending.len().hash(&mut h);
    s.ui.entity_attempted.len().hash(&mut h);
    s.ui.viewer_avatar_pending.hash(&mut h);
    s.ui.viewer_avatar_attempted.hash(&mut h);
    match &s.core.auth_status {
        animo_core::AuthStatus::SignedIn {
            viewer_id,
            avatar_url,
            ..
        } => {
            1u8.hash(&mut h);
            viewer_id.hash(&mut h);
            avatar_url.hash(&mut h);
        }
        _ => 0u8.hash(&mut h),
    }
    h.finish()
}

/// Lazily loads up to 4 missing cover images for the currently visible route (plus viewer
/// avatar in Account) completely off the UI thread: checks the local disk cache on the worker
/// first, then falls back to HTTPS via `rune_http` + `animo-tls` and writes atomically there.
fn queue_visible_covers(s: &mut AppHostState) {
    let sig = compute_covers_signature(s);
    if sig == s.ui.last_covers_sig {
        return;
    }
    s.ui.last_covers_sig = sig;
    let offline = s.core.settings.offline_read_only;
    if s.ui.viewer_avatar.is_none()
        && !s.ui.viewer_avatar_pending
        && !s.ui.viewer_avatar_attempted
        && let animo_core::AuthStatus::SignedIn {
            viewer_id,
            avatar_url: Some(url),
            ..
        } = s.core.auth_status.clone()
    {
        s.ui.viewer_avatar_pending = true;
        s.ui.viewer_avatar_attempted = true;
        let sender = s.ui.bg.clone();
        let epoch_ref = s.ui.cache_epoch.clone();
        let my_epoch = epoch_ref.load(Ordering::Relaxed);
        s.ui.img_pool.enqueue(ImageJob::Avatar {
            viewer_id,
            url,
            offline,
            epoch: my_epoch,
            epoch_ref,
            sender,
        });
    }
    if s.ui.cover_pending.len() >= 4 {
        return;
    }
    let targets: Vec<(i32, String)> = match s.core.nav.current {
        Route::MyList => s
            .core
            .current_list_page_items()
            .0
            .into_iter()
            .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
            .collect(),
        Route::Browse => s
            .core
            .current_browse_page_items()
            .0
            .into_iter()
            .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
            .collect(),
        Route::Detail { media_id } => {
            let mut list = Vec::new();
            if let Some(m) = s.core.find_media(media_id) {
                let mt = m.media_type;
                if let Some(u) = &m.cover_url {
                    list.push((m.id, u.clone()));
                }
                let all_recs: Vec<_> = if let Some(d) = s.core.detail_cache.get(&media_id)
                    && !d.recommendations.is_empty()
                {
                    d.recommendations.iter().collect()
                } else if media_id > 1000 {
                    Vec::new()
                } else {
                    s.core
                        .media
                        .iter()
                        .filter(|r| r.media_type == mt && r.id != media_id)
                        .collect()
                };
                let (recs, _) = animo_core::paginate_slice(
                    all_recs,
                    s.core.detail_recs_page,
                    animo_core::RECS_PER_PAGE,
                );
                for rec in recs {
                    if let Some(u) = &rec.cover_url {
                        list.push((rec.id, u.clone()));
                    }
                }
            }
            list
        }
        Route::Studio { id } => {
            let cache_key = s.core.studio_cache_key(id, s.core.studio_page);
            if let Some(live) = s.core.studio_cache.get(&cache_key) {
                live.media
                    .iter()
                    .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
                    .collect()
            } else if let Some(st) = s.core.find_studio(id) {
                let (works, _) = animo_core::paginate_slice(
                    s.core.media_for_studio(&st.name),
                    s.core.studio_page,
                    animo_core::STUDIO_PER_PAGE,
                );
                works
                    .into_iter()
                    .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
                    .collect()
            } else {
                Vec::new()
            }
        }
        Route::Stats => {
            let all_favs: Vec<_> = s.core.media.iter().filter(|m| m.is_favourite).collect();
            let (favs, _) = animo_core::paginate_slice(
                all_favs,
                s.core.stats_favs_page,
                animo_core::FAVS_PER_PAGE,
            );
            favs.into_iter()
                .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
                .collect()
        }
        Route::Character { id } => s
            .core
            .character_cache
            .get(&id)
            .map(|ch| {
                ch.appearances
                    .iter()
                    .filter_map(|a| a.media.cover_url.clone().map(|u| (a.media.id, u)))
                    .collect()
            })
            .unwrap_or_default(),
        Route::Staff { id } => s
            .core
            .staff_cache
            .get(&id)
            .map(|st| {
                st.voiced_characters
                    .iter()
                    .filter_map(|v| v.media.cover_url.clone().map(|u| (v.media.id, u)))
                    .chain(
                        st.production_credits
                            .iter()
                            .filter_map(|p| p.media.cover_url.clone().map(|u| (p.media.id, u))),
                    )
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };

    let entity_targets: Vec<(String, String)> = match s.core.nav.current {
        Route::Character { id } => s
            .core
            .character_cache
            .get(&id)
            .and_then(|c| c.image_url.clone().map(|u| vec![(format!("char_{id}"), u)]))
            .unwrap_or_default(),
        Route::Staff { id } => s
            .core
            .staff_cache
            .get(&id)
            .and_then(|st| st.image_url.clone().map(|u| vec![(format!("staff_{id}"), u)]))
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    for (key, url) in entity_targets {
        if s.ui.entity_images.contains_key(&key) {
            s.ui.entity_images.touch(&key);
            continue;
        }
        if s.ui.entity_pending.contains(&key) || s.ui.entity_attempted.contains(&key) {
            continue;
        }
        s.ui.entity_pending.insert(key.clone());
        s.ui.entity_attempted.insert(key.clone());
        let sender = s.ui.bg.clone();
        let epoch_ref = s.ui.cache_epoch.clone();
        let my_epoch = epoch_ref.load(Ordering::Relaxed);
        s.ui.img_pool.enqueue(ImageJob::Entity {
            key,
            url,
            offline,
            epoch: my_epoch,
            epoch_ref,
            sender,
        });
    }

    for (media_id, url) in targets {
        if s.ui.cover_images.contains_key(&media_id) {
            s.ui.cover_images.touch(&media_id);
            continue;
        }
        if s.ui.cover_pending.contains(&media_id) || s.ui.cover_attempted.contains(&media_id) {
            continue;
        }
        if s.ui.cover_pending.len() >= 4 {
            break;
        }
        s.ui.cover_pending.insert(media_id);
        s.ui.cover_attempted.insert(media_id);
        let sender = s.ui.bg.clone();
        let epoch_ref = s.ui.cache_epoch.clone();
        let my_epoch = epoch_ref.load(Ordering::Relaxed);
        s.ui.img_pool.enqueue(ImageJob::Cover {
            media_id,
            url,
            offline,
            epoch: my_epoch,
            epoch_ref,
            sender,
        });
    }
}

/// Per-frame `poll` hook routing native `TextEdit` search buffers through `dispatch`, persisting
/// & ticking `NavChoreography`, draining `rune::Latest` + `BgQueue`, expiring toasts, and lazily
/// fetching covers off the UI thread.
pub fn poll(s: &mut AppHostState, now: f64, tx: &mut Tx) -> bool {
    let mut changed = false;

    if s.core.list_query != s.ui.list_search_edit.text {
        let q = s.ui.list_search_edit.text.clone();
        s.dispatch_action(AppAction::SetListQuery(q), tx);
        changed = true;
    }
    if s.core.browse_filters.query != s.ui.browse_search_edit.text {
        let q = s.ui.browse_search_edit.text.clone();
        s.dispatch_action(AppAction::SetBrowseQuery(q), tx);
        changed = true;
    }
    if s.core.catalog_search_query != s.ui.catalog_search_edit.text {
        let q = s.ui.catalog_search_edit.text.clone();
        s.dispatch_action(AppAction::SetCatalogSearchQuery(q), tx);
        changed = true;
    }

    let dt_secs = match s.ui.last_poll_secs {
        Some(prev) if now >= prev => (now - prev).clamp(0.0, 1.0),
        _ => 0.0,
    };
    s.ui.last_poll_secs = Some(now);
    let dt_ms = (dt_secs * 1000.0).round() as u32;

    if s.ui.disk_io.has_dirty()
        && !s.ui.disk_io.flush_if_due(&s.core, now)
        && let Some(delay) = s.ui.disk_io.remaining_debounce(now)
    {
        tx.wake_after(delay);
    }

    let observed_w = s.ui.last_viewport_w.get();
    if observed_w.is_finite() && observed_w > 0.0 {
        if !s.ui.bp_initialized.get() {
            s.snap_breakpoint(observed_w);
            changed = true;
        } else {
            let prev_bp = s.ui.bp_state.current();
            s.sync_breakpoint(observed_w);
            if s.ui.bp_state.current() != prev_bp {
                changed = true;
            }
        }
    }

    if s.ui.choreography.is_animating() {
        let step_ms = dt_ms.max(16);
        s.ui.choreography.tick(step_ms);
        schedule_animation_frame(tx, s.ui.choreography.is_animating());
        changed = true;
    }

    if !s.core.toasts.is_empty() && dt_secs > 0.0 {
        let before = s.core.toasts.len();
        s.dispatch_action(
            AppAction::TickToasts {
                dt_secs: dt_secs as f32,
            },
            tx,
        );
        if s.core.toasts.len() != before {
            changed = true;
        }
        if !s.core.toasts.is_empty() {
            tx.wake_after(Duration::from_millis(250));
        }
    }

    if let Some(outcome) = s.ui.browse_latest.take() {
        changed = true;
        match outcome {
            BrowseFetchOutcome::Loaded {
                cache_key,
                items,
                page_info,
                rate_limit,
            } => {
                s.dispatch_action(
                    AppAction::ApplyBrowsePage {
                        cache_key,
                        items,
                        page_info,
                        rate_limit,
                    },
                    tx,
                );
            }
            BrowseFetchOutcome::Failed(msg) => {
                s.dispatch_action(AppAction::BrowseFetchFailed(msg), tx);
            }
        }
    }

    let current_epoch = s.ui.cache_epoch.load(Ordering::Relaxed);
    for ev in s.ui.bg.drain() {
        changed = true;
        match ev {
            BgEvent::AuthVerified {
                username,
                viewer_id,
                avatar_url,
                from_restore,
            } => {
                s.ui.oauth_cancel = None;
                s.dispatch_action(
                    AppAction::AuthSucceeded {
                        username,
                        viewer_id,
                        avatar_url,
                        from_restore,
                    },
                    tx,
                );
            }
            BgEvent::AuthFailed(msg) => {
                s.ui.oauth_cancel = None;
                s.dispatch_action(AppAction::AuthFailed(msg), tx);
            }
            BgEvent::AvatarBytesReady { bytes } => {
                s.ui.viewer_avatar_pending = false;
                let scale = s.ui.last_scale_factor.get().clamp(1.0, 4.0);
                s.ui.viewer_avatar = Some(s.ui.image_cache.load_resized(
                    bytes,
                    [96.0, 96.0],
                    scale,
                    SurfaceFit::Fill,
                ));
            }
            BgEvent::AvatarFailed => {
                s.ui.viewer_avatar_pending = false;
            }
            BgEvent::ListSynced {
                media_type,
                items,
                custom_list_names,
                rate_limit,
                from_cache,
            } => {
                s.dispatch_action(
                    AppAction::ApplySyncedList {
                        media_type,
                        items,
                        custom_list_names,
                        rate_limit,
                        from_cache,
                    },
                    tx,
                );
            }
            BgEvent::SyncFailed {
                message,
                unauthorized,
            } => {
                s.dispatch_action(
                    AppAction::SyncFailed {
                        message,
                        unauthorized,
                    },
                    tx,
                );
            }
            BgEvent::SyncFinished => {
                s.ui.syncing = false;
            }
            BgEvent::CoverBytesReady {
                media_id,
                epoch,
                bytes,
            } => {
                if epoch != current_epoch {
                    continue;
                }
                s.ui.cover_pending.remove(&media_id);
                let scale = s.ui.last_scale_factor.get().clamp(1.0, 4.0);
                let img = s.ui.image_cache.load_resized(
                    bytes,
                    [324.0, 486.0],
                    scale,
                    SurfaceFit::Fit,
                );
                if let Some(evicted_id) = s.ui.cover_images.insert(media_id, img) {
                    s.ui.cover_attempted.remove(&evicted_id);
                }
            }
            BgEvent::CoverFailed { media_id, epoch } => {
                if epoch != current_epoch {
                    continue;
                }
                s.ui.cover_pending.remove(&media_id);
            }
            BgEvent::BrowseCached {
                cache_key,
                items,
                page_info,
            } => {
                if s.core.browse_cache_key(s.core.browse_page) == cache_key {
                    s.core
                        .browse_cache_insert(cache_key, items.clone(), page_info);
                    s.core.browse_live_items = items;
                    s.core.browse_page_info = page_info;
                    s.core.browse_live_active = true;
                } else {
                    s.core.browse_cache_insert(cache_key, items, page_info);
                }
            }
            BgEvent::MediaDetailLoaded {
                media_id,
                data,
                rate_limit,
            } => {
                s.dispatch_action(
                    AppAction::ApplyMediaDetail {
                        media_id,
                        data,
                        rate_limit,
                    },
                    tx,
                );
            }
            BgEvent::MediaDetailFailed { media_id, message } => {
                s.dispatch_action(
                    AppAction::MediaDetailFailed { media_id, message },
                    tx,
                );
            }
            BgEvent::CharacterDetailLoaded {
                id,
                data,
                rate_limit,
            } => {
                s.dispatch_action(
                    AppAction::ApplyCharacterDetail {
                        id,
                        data,
                        rate_limit,
                    },
                    tx,
                );
            }
            BgEvent::CharacterDetailFailed { id, message } => {
                s.dispatch_action(AppAction::CharacterDetailFailed { id, message }, tx);
            }
            BgEvent::StaffDetailLoaded {
                id,
                data,
                rate_limit,
            } => {
                s.dispatch_action(
                    AppAction::ApplyStaffDetail {
                        id,
                        data,
                        rate_limit,
                    },
                    tx,
                );
            }
            BgEvent::StaffDetailFailed { id, message } => {
                s.dispatch_action(AppAction::StaffDetailFailed { id, message }, tx);
            }
            BgEvent::StudioDetailLoaded {
                cache_key,
                id,
                data,
                rate_limit,
            } => {
                s.dispatch_action(
                    AppAction::ApplyStudioDetail {
                        cache_key,
                        id,
                        data,
                        rate_limit,
                    },
                    tx,
                );
            }
            BgEvent::StudioDetailFailed {
                id,
                cache_key,
                message,
            } => {
                s.dispatch_action(
                    AppAction::StudioDetailFailed {
                        id,
                        cache_key,
                        message,
                    },
                    tx,
                );
            }
            BgEvent::FeedLoaded { items, rate_limit } => {
                s.dispatch_action(AppAction::ApplyFeed { items, rate_limit }, tx);
            }
            BgEvent::FeedFailed { message } => {
                s.dispatch_action(AppAction::FeedFetchFailed(message), tx);
            }
            BgEvent::EntityImageBytesReady { key, epoch, bytes } => {
                if epoch != current_epoch {
                    continue;
                }
                s.ui.entity_pending.remove(&key);
                let scale = s.ui.last_scale_factor.get().clamp(1.0, 4.0);
                let img = s.ui.image_cache.load_resized(
                    bytes,
                    [300.0, 420.0],
                    scale,
                    SurfaceFit::Fit,
                );
                if let Some(evicted_key) = s.ui.entity_images.insert(key, img) {
                    s.ui.entity_attempted.remove(&evicted_key);
                }
            }
            BgEvent::EntityImageFailed { key, epoch } => {
                if epoch != current_epoch {
                    continue;
                }
                s.ui.entity_pending.remove(&key);
            }
            BgEvent::MutationSucceeded(result) => {
                s.dispatch_action(AppAction::MutationSucceeded(result), tx);
            }
            BgEvent::MutationFailed {
                mutation,
                message,
                unauthorized,
            } => {
                s.dispatch_action(
                    AppAction::MutationFailed {
                        mutation,
                        message,
                        unauthorized,
                    },
                    tx,
                );
            }
        }
    }
    queue_visible_covers(s);
    changed
}

/// Global `on_key_capture` hook delegating `Escape` unwind to [`AppHostState::handle_escape`].
pub fn on_key_capture(s: &mut AppHostState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        return s.handle_escape(tx);
    }
    false
}

/// Root reactive view function for the Neo-Brutalism v3.2 skin.
pub fn view(s: &AppHostState, cx: &mut Cx<AppHostState>) -> El {
    let ctx = ThemeContext::from_cx(
        cx,
        to_mode_override(s.core.settings.theme),
        to_density(s.core.settings.density),
        Some(s.core.settings.reduced_motion),
    );
    // Register lazy network reachability read so view/offline banners stay live.
    let _net_online = cx.network_status().is_online();
    let skin = active_skin(ctx.mode);
    s.ui.last_viewport_w.set(ctx.viewport_size.0);
    s.ui.last_scale_factor.set(ctx.scale_factor);

    let (bp, chor) = if !s.ui.bp_initialized.get() {
        let cold_bp = resolve_breakpoint(ctx.viewport_size.0);
        let mut c = NavChoreography::new(cold_bp);
        c.snap_to(cold_bp);
        (cold_bp, c)
    } else {
        let next_bp = resolve_breakpoint_hysteresis(s.ui.bp_state.current(), ctx.viewport_size.0);
        let mut c = s.ui.choreography;
        if !c.is_animating() && c.active != next_bp.nav_surface() {
            c.snap_to(next_bp);
        }
        (next_bp, c)
    };

    let topbar_h = topbar_h_dp(ctx.viewport_size.1, bp);
    let is_compact = bp == Breakpoint::Compact;
    let currently_dark = ctx.mode.is_dark();
    let nav_items = route_nav_items(s.core.nav.origin_top_level, is_compact);
    let route_key = s.core.nav.current.route_key_cow();

    let bar = top_bar(
        skin,
        ctx,
        s.core.nav.current,
        bp,
        topbar_h,
        |st: &mut AppHostState, tx: &mut Tx| st.dispatch_action(AppAction::GoBack, tx),
        |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(
                AppAction::OpenOverlay {
                    overlay: Overlay::CatalogSearch,
                    return_focus: Some(FocusSlot::CatalogSearchTrigger),
                },
                tx,
            );
        },
        move |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::ToggleTheme { currently_dark }, tx);
        },
        |st: &mut AppHostState, tx: &mut Tx| {
            let cur_y = st.ui.scroll.offset_y;
            st.dispatch_action(
                AppAction::NavigateTopLevel {
                    route: Route::Settings,
                    current_scroll_y: cur_y,
                },
                tx,
            );
        },
    );

    let shell_cfg = AppShellConfig::new(&nav_items, chor)
        .title("ANIMO")
        .route_key(&route_key)
        .content_key(CONTENT_SCROLL_KEY)
        .top_bar(bar)
        .scroll_state(s.ui.scroll)
        .sidebar_collapsed(s.ui.sidebar_collapsed)
        .sidebar_width_dp(s.ui.sidebar_width_dp)
        .nav_item_style(NavItemStyle::Tactile)
        .header_height_dp(topbar_h)
        .reset_scroll_on_mount(false);

    let inner = match s.core.nav.current {
        Route::MyList => my_list_view(s, skin, ctx, bp),
        Route::Browse => browse_view(s, skin, ctx, bp),
        Route::Schedule => schedule_view(s, skin, ctx, bp),
        Route::Stats => stats_view(s, skin, ctx, bp),
        Route::Feed => feed_view(s, skin, ctx, bp),
        Route::Settings => settings_view(s, skin, ctx, bp),
        Route::Detail { media_id } => detail_view(s, media_id, skin, ctx, bp),
        Route::Character { id } => character_view(s, id, skin, ctx, bp),
        Route::Staff { id } => staff_view(s, id, skin, ctx, bp),
        Route::Studio { id } => studio_view(s, id, skin, ctx, bp),
    };
    let content = col()
        .w_full()
        .items_center()
        .child(col().w_full().max_w(MAX_CONTENT_WIDTH_DP).child(inner));

    let shell = app_shell_full(
        skin,
        ctx,
        shell_cfg,
        content,
        |st: &mut AppHostState, idx: usize, tx: &mut Tx| {
            if let Some(&target) = Route::TOP_LEVEL.get(idx) {
                let cur_y = st.ui.scroll.offset_y;
                st.dispatch_action(
                    AppAction::NavigateTopLevel {
                        route: target,
                        current_scroll_y: cur_y,
                    },
                    tx,
                );
            }
        },
        |st: &mut AppHostState, pos: ScrollPos, tx: &mut Tx| {
            st.ui.scroll.update_from_pos(pos);
            st.dispatch_action(
                AppAction::RecordScroll {
                    offset_y: pos.offset[1],
                },
                tx,
            );
        },
        |_st: &mut AppHostState, _hovered, _dragging, _tx: &mut Tx| {},
        Some(|st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.sidebar_collapsed = !st.ui.sidebar_collapsed;
        }),
        Some(|st: &mut AppHostState, next_w: f32, _tx: &mut Tx| {
            st.ui.sidebar_width_dp = next_w;
        }),
    );

    let mut overlays: Vec<El> = Vec::new();
    match &s.core.overlay {
        Some(Overlay::CatalogSearch) => {
            overlays.push(catalog_search_overlay(s, skin, ctx, is_compact));
        }
        Some(Overlay::EditEntry { .. }) => {
            if let Some((ov, popover)) = edit_entry_overlay(s, skin, ctx, is_compact) {
                overlays.push(ov);
                if let Some(pop) = popover {
                    overlays.push(pop);
                }
            }
        }
        Some(Overlay::ConfirmDeleteCustomList { index }) => {
            if let Some(ov) = confirm_delete_list_overlay(s, *index, skin, ctx, is_compact) {
                overlays.push(ov);
            }
        }
        Some(Overlay::CoverLightbox { media_id }) => {
            if let Some(ov) = cover_lightbox_overlay(s, *media_id, skin, ctx) {
                overlays.push(ov);
            }
        }
        None => {}
    }

    if !s.core.toasts.is_empty() {
        let sp = skin.spacing();
        let right_margin = sp.s4 + ctx.safe_area.right;
        let est_toast_w = (ctx.viewport_size.0 - sp.s4 - right_margin).min(460.0);
        let toast_x = (ctx.viewport_size.0 - est_toast_w - right_margin).max(sp.s4);
        let toast_y = topbar_h + ctx.safe_area.top + sp.s3;
        let mut stack = col()
            .key("animo-toast-stack")
            .absolute(toast_x, toast_y)
            .gap(sp.s2);
        const TOAST_SLOT_KEYS: [&str; 3] = ["toast-slot-0", "toast-slot-1", "toast-slot-2"];
        const UNDO_SLOT_KEYS: [&str; 3] = ["toast-undo-0", "toast-undo-1", "toast-undo-2"];
        const RETRY_SLOT_KEYS: [&str; 3] = ["toast-retry-0", "toast-retry-1", "toast-retry-2"];
        for (slot, item) in s.core.toasts.iter().enumerate() {
            let tid = item.id;
            let key = TOAST_SLOT_KEYS.get(slot).copied().unwrap_or("toast-slot-2");
            let action_el = if item.undo.is_some() {
                let ukey = UNDO_SLOT_KEYS.get(slot).copied().unwrap_or("toast-undo-2");
                Some(button(
                    skin,
                    ctx,
                    ButtonConfig::new(ukey, "Undo").variant(ButtonVariant::Secondary),
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        st.dispatch_action(AppAction::UndoToast { id: tid }, tx);
                    },
                ))
            } else if item.retry.is_some() {
                let rkey = RETRY_SLOT_KEYS.get(slot).copied().unwrap_or("toast-retry-2");
                Some(button(
                    skin,
                    ctx,
                    ButtonConfig::new(rkey, "Retry").variant(ButtonVariant::Primary),
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        st.dispatch_action(AppAction::RetryToast { id: tid }, tx);
                    },
                ))
            } else {
                None
            };
            stack = stack.child(toast_with_action(
                skin,
                ctx,
                key,
                &item.title,
                &item.message,
                to_toast_tone(item.tone),
                action_el,
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::DismissToast { id: tid }, tx);
                },
            ));
        }
        overlays.push(stack);
    }

    overlay_host(shell, overlays)
}

#[cfg(test)]
mod tests {
    use super::*;
    use animo_core::ThemeChoice;
    use neo_brutalism_rune::resolve_breakpoint;
    use rune::{Env, Mods, Runtime};

    fn state_for_size(w: f32, dark: bool) -> AppHostState {
        let mut core = AppState::default();
        if dark {
            core.settings.theme = ThemeChoice::Dark;
        }
        AppHostState {
            core,
            ui: UiState {
                bp_state: BreakpointState::new(w),
                choreography: NavChoreography::from_width(w),
                ..UiState::default()
            },
        }
    }

    #[test]
    fn header_seam_matches_across_all_seven_viewports_and_modes() {
        for &(w, h, brand_key) in &[
            (1920.0, 1080.0, Some("nav-brand")),
            (1280.0, 800.0, Some("nav-brand")),
            (1024.0, 768.0, Some("nav-rail-brand")),
            (768.0, 1024.0, Some("nav-rail-brand")),
            (360.0, 780.0, None),
            (320.0, 700.0, None),
            (844.0, 390.0, Some("nav-rail-brand")),
        ] {
            for dark in [false, true] {
                let mut rt = Runtime::new(
                    state_for_size(w, dark),
                    view,
                    (w, h),
                    Env {
                        system_dark: dark,
                        scale: 1.0,
                    },
                );
                rt.frame(0.0);

                let tb = rt
                    .elements()
                    .into_iter()
                    .find(|e| e.key.as_deref() == Some("animo-topbar"))
                    .expect("animo-topbar")
                    .rect;
                let expected = topbar_h_dp(h, resolve_breakpoint(w));
                assert!(
                    (tb[3] - expected).abs() < 0.5,
                    "{w}x{h} dark={dark}: topbar h={} expected={expected}",
                    tb[3]
                );

                if let Some(bk) = brand_key {
                    let br = rt
                        .elements()
                        .into_iter()
                        .find(|e| e.key.as_deref() == Some(bk))
                        .expect(bk)
                        .rect;
                    assert!(
                        (br[3] - tb[3]).abs() < 0.5,
                        "{w}x{h} dark={dark}: {bk} h={} topbar h={}",
                        br[3],
                        tb[3]
                    );
                }
            }
        }
    }

    #[test]
    fn opening_dossier_overlay_and_escape_dispatch_through_core() {
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.frame(0.0);

        // My List shows fixture Orbital Drift (#101): click +1 EP -> 9, Undo -> 8.
        let (ix, iy) = rt.find("inc-card-101").expect("inc-card-101");
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );

        let (ux, uy) = rt.find("toast-undo-0").expect("toast-undo-0");
        rt.pointer_down(ux, uy);
        rt.pointer_up(ux, uy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );

        // Click poster title to open Detail dossier, then open CatalogSearch overlay.
        let (dx, dy) = rt.find("poster-title-101").expect("poster-title-101");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });
        assert!(rt.find("topbar-search").is_some());

        let (sx, sy) = rt.find("topbar-search").expect("topbar-search");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.overlay, Some(Overlay::CatalogSearch));

        // Pressing Escape unwinds overlay first, then dossier back stack.
        let esc = KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        };
        assert_eq!(esc.key, Key::Escape);
        rt.update(|st, tx| {
            assert!(st.handle_escape(tx));
        });
        rt.frame(0.0);
        assert!(rt.state.core.overlay.is_none());
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });

        rt.update(|st, tx| {
            assert!(st.handle_escape(tx));
        });
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::MyList);
    }

    #[test]
    fn browse_and_plan_to_watch_work_end_to_end() {
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.frame(0.0);

        let (bx, by) = rt.find("nav-browse").expect("nav-browse");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Browse);

        // Browse defaults to currently airing anime of the active season.
        assert_eq!(
            rt.state.core.browse_filters.status,
            Some(animo_core::MediaStatus::Releasing)
        );
        assert!(rt.find("chip-status").is_some());
        assert!(rt.find("chip-season").is_some());
        assert!(rt.find("chip-year").is_some());

        // Clear defaults to browse all fixture entries, then add Movie #104 to Planning.
        let (cx, cy) = rt.find("browse-clear-all").expect("browse-clear-all");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.0);

        rt.update(|_, tx| tx.scroll_into_view("plan-card-104"));
        rt.frame(0.0);
        let (px, py) = rt.find("plan-card-104").expect("plan-card-104");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(0.0);
        assert!(rt.state.core.find_media(104).unwrap().list_entry.is_some());
    }

    #[test]
    fn dossier_chain_detail_cast_character_staff_and_back_works() {
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.frame(0.0);

        // Open Media Detail #101.
        let (dx, dy) = rt.find("poster-title-101").expect("poster-title-101");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });

        // Switch to Cast & Staff tab.
        rt.update(|_, tx| tx.scroll_into_view("detail-sub-tabs-1"));
        rt.frame(0.0);
        let (tx_pos, ty_pos) = rt.find("detail-sub-tabs-1").expect("cast tab");
        rt.pointer_down(tx_pos, ty_pos);
        rt.pointer_up(tx_pos, ty_pos);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.nav.detail_tab,
            animo_core::DetailTab::CharactersStaff
        );

        // Open Character #301 -> open VA Staff #401 -> Escape unwinds twice!
        rt.update(|_, tx| tx.scroll_into_view("cast-301-char"));
        rt.frame(0.0);
        let (cx, cy) = rt.find("cast-301-char").expect("cast-301-char");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Character { id: 301 });

        rt.update(|_, tx| tx.scroll_into_view("char-app-101-va"));
        rt.frame(0.0);
        let (vx, vy) = rt.find("char-app-101-va").expect("char-app-101-va");
        rt.pointer_down(vx, vy);
        rt.pointer_up(vx, vy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Staff { id: 401 });

        rt.update(|st, tx| assert!(st.handle_escape(tx)));
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Character { id: 301 });

        rt.update(|st, tx| assert!(st.handle_escape(tx)));
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });
        assert_eq!(
            rt.state.core.nav.detail_tab,
            animo_core::DetailTab::CharactersStaff
        );
    }

    #[test]
    fn compact_medium_and_landscape_render_correct_nav_surfaces() {
        for &(w, h, expected_key, forbidden_key) in &[
            (360.0, 780.0, "nav-bottom-bar", Some("nav-sidebar")),
            (320.0, 700.0, "nav-bottom-bar", Some("nav-sidebar")),
            (768.0, 1024.0, "nav-rail", Some("nav-bottom-bar")),
            (844.0, 390.0, "nav-rail", Some("nav-bottom-bar")),
        ] {
            let mut rt = Runtime::new(
                AppHostState::default(),
                view,
                (w, h),
                Env::default(),
            );
            rt.frame(0.0);
            let nav = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(expected_key))
                .unwrap_or_else(|| panic!("{w}x{h}: missing {expected_key}"));
            assert!(
                nav.rect[2] > 0.0 && nav.rect[3] > 0.0,
                "{w}x{h}: {expected_key} collapsed to {:?}",
                nav.rect
            );
            if let Some(fb) = forbidden_key {
                assert!(
                    rt.find(fb).is_none(),
                    "{w}x{h}: unexpected {fb} still visible"
                );
            }
        }
    }

    #[test]
    fn all_ten_routes_render_cleanly_in_light_and_dark_modes() {
        let routes = [
            Route::MyList,
            Route::Browse,
            Route::Schedule,
            Route::Stats,
            Route::Feed,
            Route::Settings,
            Route::Detail { media_id: 101 },
            Route::Character { id: 301 },
            Route::Staff { id: 401 },
            Route::Studio { id: 1 },
        ];
        for dark in [false, true] {
            for &route in &routes {
                let mut st = state_for_size(1280.0, dark);
                st.core.nav.current = route;
                if !route.is_dossier() {
                    st.core.nav.origin_top_level = route;
                }
                let mut rt = Runtime::new(
                    st,
                    view,
                    (1280.0, 800.0),
                    Env {
                        system_dark: dark,
                        scale: 1.0,
                    },
                );
                rt.frame(0.0);
                assert!(
                    rt.find("animo-topbar").is_some(),
                    "missing topbar on {route:?} dark={dark}"
                );
            }
        }
    }

    #[test]
    fn live_browse_plan_to_watch_works_on_card_and_detail() {
        let mut st = state_for_size(1280.0, false);
        let mut live = st.core.media[0].clone();
        live.id = 99_999;
        live.list_entry = None;
        live.title.english = Some("Live Test Show".to_owned());
        st.core.browse_live_items = vec![live];
        st.core.browse_live_active = true;
        st.core.browse_page_info = PageInfo {
            current_page: 1,
            last_page: 1,
            has_next_page: false,
            total: 1,
        };
        st.core.nav.current = Route::Browse;
        st.core.nav.origin_top_level = Route::Browse;

        let mut rt = Runtime::new(st, view, (1280.0, 800.0), Env::default());
        rt.frame(0.0);

        // 1. Click yellow + Plan to Watch button on live Browse card.
        let (px, py) = rt.find("plan-card-99999").expect("plan-card-99999");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(99_999).unwrap().list_entry.as_ref().unwrap().status,
            animo_core::ListStatus::Planning
        );
        assert!(rt.find("browse-status-99999").is_some());

        // 2. Undo reverts Browse card back to + Plan to Watch.
        let (ux, uy) = rt.find("toast-undo-0").expect("toast-undo-0");
        rt.pointer_down(ux, uy);
        rt.pointer_up(ux, uy);
        rt.frame(0.0);
        assert!(rt.state.core.find_media(99_999).unwrap().list_entry.is_none());
        assert!(rt.find("plan-card-99999").is_some());

        // 3. Open Detail page and click yellow + Plan to Watch there.
        let (tx, ty) = rt.find("poster-title-99999").expect("poster-title-99999");
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 99_999 });

        let (dx, dy) = rt.find("detail-plan-btn").expect("detail-plan-btn");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(99_999).unwrap().list_entry.as_ref().unwrap().status,
            animo_core::ListStatus::Planning
        );
        assert!(rt.find("detail-status-dd").is_some());
    }

    #[test]
    fn disk_io_queue_coalesces_dirty_writes_and_flushes_on_deadline() {
        let mut q = DiskIoQueue::default();
        let core = AppState::default();

        // Rapid mutations within the 2.0s quiet window coalesce into 1 Anime write + 1 Settings write.
        q.mark_list_dirty(MediaType::Anime, 1.0);
        q.mark_list_dirty(MediaType::Anime, 1.5);
        q.mark_settings_dirty(animo_core::Settings::default(), 2.0);
        assert!(q.has_dirty());
        assert!(!q.flush_if_due(&core, 3.5)); // deadline = 4.0
        assert_eq!(q.flushed_jobs_count, 0);

        assert!(q.flush_if_due(&core, 4.1));
        assert!(!q.has_dirty());
        assert_eq!(q.flushed_jobs_count, 2); // 1 settings + 1 anime (coalesced)

        // Clearing cache drops pending dirty list writes so deleted files are never resurrected.
        q.mark_list_dirty(MediaType::Manga, 5.0);
        q.clear_cache();
        assert!(!q.has_dirty());
        assert_eq!(q.flushed_jobs_count, 3); // only ClearCache
    }

    #[test]
    fn lru_cache_evicts_least_recently_used_and_respects_touch() {
        let mut cache = LruCache::new(3);
        assert_eq!(cache.insert(1, "a"), None);
        assert_eq!(cache.insert(2, "b"), None);
        assert_eq!(cache.insert(3, "c"), None);
        assert_eq!(cache.len(), 3);

        // Touch 1 so 2 becomes least-recently-used.
        cache.touch(&1);
        assert_eq!(cache.insert(4, "d"), Some(2));
        assert!(!cache.contains_key(&2));
        assert!(cache.contains_key(&1));
        assert!(cache.contains_key(&3));
        assert!(cache.contains_key(&4));
        assert_eq!(cache.len(), 3);

        cache.clear();
        assert!(cache.is_empty());
    }
}
