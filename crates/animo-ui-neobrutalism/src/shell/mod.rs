//! Neo-Brutalism v3.2 host wrapper, `UiState`, `AppShell` wiring, `overlay_host`, and `Escape`.

mod bg;
mod disk_io;
mod effects;
mod images;
mod nav_icons;

pub use bg::{BgEvent, BgQueue, BrowseFetchOutcome, SessionTokenCache};
pub use disk_io::{DISK_FLUSH_DEBOUNCE_SECS, DISK_FLUSH_MAX_WAIT_SECS, DiskIoQueue};
pub use images::{
    COVER_IMAGE_LRU_CAP, ENTITY_IMAGE_LRU_CAP, IMAGE_WORKER_LANES, ImageWorkerPool, LruCache,
};

use std::cell::Cell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use animo_core::{AppAction, AppState, FocusSlot, Overlay, Route};
use neo_brutalism_rune::{
    AppShellConfig, Breakpoint, BreakpointState, ButtonConfig, ButtonVariant, CalendarViewMode,
    NavChoreography, NavItemStyle, ScrollState, ThemeContext, app_shell_full, button,
    overlay_host, resolve_breakpoint, resolve_breakpoint_hysteresis, schedule_animation_frame,
    toast_with_action,
};
use rune::{
    Cx, El, Image, ImageCache, Key, KeyEvent, Latest, ScrollPos, SurfaceFit, TextEdit, Tx, Waker,
    col,
};

use self::bg::{bg_event_matches_epoch, browse_outcome_matches_epoch};
use self::images::queue_visible_covers;
use self::nav_icons::route_nav_items;
use crate::components::top_bar;
use crate::theme::{
    MAX_CONTENT_WIDTH_DP, active_skin, to_density, to_mode_override, to_toast_tone, topbar_h_dp,
};
use crate::views::{
    browse_view, catalog_search_overlay, character_view, confirm_delete_list_overlay,
    cover_lightbox_overlay, detail_view, edit_entry_overlay, feed_view, my_list_view,
    schedule_view, settings_view, staff_view, stats_view, studio_view,
};

/// Stable scroll-container key used by this skin's `AppShell`.
pub const CONTENT_SCROLL_KEY: &str = "animo-scroll-content";

const BROWSE_DEBOUNCE: Duration = Duration::from_millis(280);

pub(super) fn noop_waker() -> Waker {
    Arc::new(|| {})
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
    pub edit_date_picker_open: Option<EditDateTarget>,
    pub edit_start_date_ym: (i32, u8),
    pub edit_start_date_mode: CalendarViewMode,
    pub edit_finish_date_ym: (i32, u8),
    pub edit_finish_date_mode: CalendarViewMode,
    pub browse_more_open: bool,
    pub browse_genres_open: bool,
    pub spoiler_tags_open: bool,
    pub char_spoiler_open: bool,
    pub open_review_idx: Option<usize>,
    pub detail_score_hover: Option<usize>,
    pub stats_score_hover: Option<usize>,
    pub list_search_edit: TextEdit,
    pub browse_search_edit: TextEdit,
    pub catalog_search_edit: TextEdit,
    pub edit_notes_edit: TextEdit,
    pub feed_composer_edit: TextEdit,
    pub custom_list_edit: TextEdit,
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
    pub session_epoch: Arc<AtomicU64>,
    pub cred_lock: Arc<Mutex<()>>,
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
            edit_date_picker_open: None,
            edit_start_date_ym: (2026, 12),
            edit_start_date_mode: CalendarViewMode::Days,
            edit_finish_date_ym: (2026, 12),
            edit_finish_date_mode: CalendarViewMode::Days,
            browse_more_open: false,
            browse_genres_open: false,
            spoiler_tags_open: false,
            char_spoiler_open: false,
            open_review_idx: Some(0),
            detail_score_hover: None,
            stats_score_hover: None,
            list_search_edit: TextEdit::new(""),
            browse_search_edit: TextEdit::new(""),
            catalog_search_edit: TextEdit::new(""),
            edit_notes_edit: TextEdit::new(""),
            feed_composer_edit: TextEdit::new(""),
            custom_list_edit: TextEdit::new(""),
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
            session_epoch: Arc::new(AtomicU64::new(0)),
            cred_lock: Arc::new(Mutex::new(())),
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


    /// Handles `Escape` with strict precedence:
    /// UI dropdown → UI calendar → Core overlay (restoring focus) → Core dossier back stack.
    pub fn handle_escape(&mut self, tx: &mut Tx) -> bool {
        if self.ui.open_dropdown_id.take().is_some() {
            return true;
        }
        if self.ui.edit_date_picker_open.take().is_some() {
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

    let current_epoch = s.ui.cache_epoch.load(Ordering::Relaxed);
    let current_session_epoch = s.ui.session_epoch.load(Ordering::Relaxed);
    if let Some(outcome) = s.ui.browse_latest.take()
        && browse_outcome_matches_epoch(&outcome, current_epoch)
    {
        changed = true;
        match outcome {
            BrowseFetchOutcome::Loaded {
                cache_key,
                items,
                page_info,
                rate_limit,
                ..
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
            BrowseFetchOutcome::Failed {
                cache_key, message, ..
            } => {
                s.dispatch_action(AppAction::BrowseFetchFailed { cache_key, message }, tx);
            }
        }
    }

    for ev in s.ui.bg.drain() {
        if !bg_event_matches_epoch(&ev, current_epoch, current_session_epoch) {
            continue;
        }
        changed = true;
        match ev {
            BgEvent::AuthVerified {
                username,
                viewer_id,
                avatar_url,
                from_restore,
                ..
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
            BgEvent::AuthFailed { message, .. } => {
                s.ui.oauth_cancel = None;
                s.dispatch_action(AppAction::AuthFailed(message), tx);
            }
            BgEvent::AvatarBytesReady { bytes, .. } => {
                s.ui.viewer_avatar_pending = false;
                let scale = s.ui.last_scale_factor.get().clamp(1.0, 4.0);
                s.ui.viewer_avatar = Some(s.ui.image_cache.load_resized(
                    bytes,
                    [96.0, 96.0],
                    scale,
                    SurfaceFit::Fill,
                ));
            }
            BgEvent::AvatarFailed { .. } => {
                s.ui.viewer_avatar_pending = false;
            }
            BgEvent::ListSynced {
                media_type,
                items,
                custom_list_names,
                rate_limit,
                from_cache,
                ..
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
                ..
            } => {
                s.dispatch_action(
                    AppAction::SyncFailed {
                        message,
                        unauthorized,
                    },
                    tx,
                );
            }
            BgEvent::SyncFinished { .. } => {
                s.ui.syncing = false;
            }
            BgEvent::CoverBytesReady {
                media_id,
                bytes,
                ..
            } => {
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
            BgEvent::CoverFailed { media_id, .. } => {
                s.ui.cover_pending.remove(&media_id);
            }
            BgEvent::BrowseCached {
                cache_key,
                items,
                page_info,
                ..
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
                ..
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
            BgEvent::MediaDetailFailed {
                media_id, message, ..
            } => {
                s.dispatch_action(
                    AppAction::MediaDetailFailed { media_id, message },
                    tx,
                );
            }
            BgEvent::CharacterDetailLoaded {
                id,
                data,
                rate_limit,
                ..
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
            BgEvent::CharacterDetailFailed { id, message, .. } => {
                s.dispatch_action(AppAction::CharacterDetailFailed { id, message }, tx);
            }
            BgEvent::StaffDetailLoaded {
                id,
                data,
                rate_limit,
                ..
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
            BgEvent::StaffDetailFailed { id, message, .. } => {
                s.dispatch_action(AppAction::StaffDetailFailed { id, message }, tx);
            }
            BgEvent::StudioDetailLoaded {
                cache_key,
                id,
                data,
                rate_limit,
                ..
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
                ..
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
            BgEvent::FeedLoaded {
                items, rate_limit, ..
            } => {
                s.dispatch_action(AppAction::ApplyFeed { items, rate_limit }, tx);
            }
            BgEvent::FeedFailed { message, .. } => {
                s.dispatch_action(AppAction::FeedFetchFailed(message), tx);
            }
            BgEvent::EntityImageBytesReady { key, bytes, .. } => {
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
            BgEvent::EntityImageFailed { key, .. } => {
                s.ui.entity_pending.remove(&key);
            }
            BgEvent::MutationSucceeded { result, .. } => {
                s.dispatch_action(AppAction::MutationSucceeded(result), tx);
            }
            BgEvent::MutationFailed {
                mutation,
                message,
                unauthorized,
                ..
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
        c.sync_for_view(next_bp, ctx.reduced_motion);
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
mod tests;
