//! Application routing and `NavStack` history with scroll-offset & tab restoration.

use std::borrow::Cow;
use std::collections::HashMap;

/// Active sub-tab on the Media Detail dossier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DetailTab {
    #[default]
    Overview,
    CharactersStaff,
    Relations,
    ReviewsStats,
}

/// Every top-level route and nested entity dossier supported by Animo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    MyList,
    Browse,
    Schedule,
    Stats,
    Feed,
    Settings,
    Detail { media_id: i32 },
    Character { id: i32 },
    Staff { id: i32 },
    Studio { id: i32 },
}

impl Route {
    /// Zero-allocation logical route key for top-level routes (`Cow::Borrowed`), formatted for
    /// dossiers (`Cow::Owned`).
    #[inline]
    pub fn route_key_cow(self) -> Cow<'static, str> {
        match self {
            Self::MyList => Cow::Borrowed("my_list"),
            Self::Browse => Cow::Borrowed("browse"),
            Self::Schedule => Cow::Borrowed("schedule"),
            Self::Stats => Cow::Borrowed("stats"),
            Self::Feed => Cow::Borrowed("feed"),
            Self::Settings => Cow::Borrowed("settings"),
            Self::Detail { media_id } => Cow::Owned(format!("detail:{media_id}")),
            Self::Character { id } => Cow::Owned(format!("character:{id}")),
            Self::Staff { id } => Cow::Owned(format!("staff:{id}")),
            Self::Studio { id } => Cow::Owned(format!("studio:{id}")),
        }
    }

    /// Stable logical route key independent of any UI library.
    pub fn route_key(self) -> String {
        self.route_key_cow().into_owned()
    }

    /// Canonical display label for this route.
    pub fn label(self) -> &'static str {
        match self {
            Self::MyList => "My List",
            Self::Browse => "Browse",
            Self::Schedule => "Schedule",
            Self::Stats => "Stats",
            Self::Feed => "Feed",
            Self::Settings => "Settings",
            Self::Detail { .. } => "Detail",
            Self::Character { .. } => "Character",
            Self::Staff { .. } => "Staff",
            Self::Studio { .. } => "Studio",
        }
    }

    /// Returns `true` for nested entity dossiers (`detail`, `character`, `staff`, `studio`).
    #[inline]
    pub fn is_dossier(self) -> bool {
        matches!(
            self,
            Self::Detail { .. }
                | Self::Character { .. }
                | Self::Staff { .. }
                | Self::Studio { .. }
        )
    }

    /// Ordered top-level navigation routes.
    pub const TOP_LEVEL: [Route; 6] = [
        Route::MyList,
        Route::Browse,
        Route::Schedule,
        Route::Stats,
        Route::Feed,
        Route::Settings,
    ];
}

/// Snapshot pushed onto [`NavStack`] whenever descending into a nested dossier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HistoryEntry {
    pub route: Route,
    pub scroll_offset: f32,
    pub detail_tab: DetailTab,
}

/// Manages active route, originating top-level route, dossier back stack, and per-route scroll
/// offsets (each UI crate interprets `scroll_offset` according to its own scroll container).
#[derive(Clone, Debug)]
pub struct NavStack {
    pub current: Route,
    pub origin_top_level: Route,
    pub stack: Vec<HistoryEntry>,
    pub scroll_by_route: HashMap<String, f32>,
    pub detail_tab: DetailTab,
}

impl Default for NavStack {
    fn default() -> Self {
        Self {
            current: Route::MyList,
            origin_top_level: Route::MyList,
            stack: Vec::new(),
            scroll_by_route: HashMap::new(),
            detail_tab: DetailTab::Overview,
        }
    }
}

impl NavStack {
    /// Saves the current scroll offset for `self.current`.
    pub fn record_scroll(&mut self, offset_y: f32) {
        let clamped = if offset_y.is_finite() && offset_y >= 0.0 {
            offset_y
        } else {
            0.0
        };
        self.scroll_by_route
            .insert(self.current.route_key(), clamped);
    }

    /// Navigates to a top-level route, clearing the dossier stack and returning that route's
    /// previously saved scroll offset.
    pub fn navigate_top_level(&mut self, target: Route, current_scroll_y: f32) -> f32 {
        debug_assert!(!target.is_dossier());
        self.record_scroll(current_scroll_y);
        self.current = target;
        self.origin_top_level = target;
        self.stack.clear();
        self.detail_tab = DetailTab::Overview;
        self.scroll_by_route
            .get(&target.route_key())
            .copied()
            .unwrap_or(0.0)
    }

    /// Pushes the current route onto the dossier stack and opens `target` at scroll offset `0.0`.
    pub fn push_dossier(&mut self, target: Route, current_scroll_y: f32) {
        debug_assert!(target.is_dossier());
        self.record_scroll(current_scroll_y);
        self.stack.push(HistoryEntry {
            route: self.current,
            scroll_offset: current_scroll_y.max(0.0),
            detail_tab: self.detail_tab,
        });
        self.current = target;
        if matches!(target, Route::Detail { .. }) {
            self.detail_tab = DetailTab::Overview;
        }
    }

    /// Pops one dossier entry and returns its saved scroll offset if a dossier was popped.
    pub fn pop(&mut self) -> Option<f32> {
        let prev = self.stack.pop()?;
        self.current = prev.route;
        self.detail_tab = prev.detail_tab;
        if !prev.route.is_dossier() {
            self.origin_top_level = prev.route;
        }
        Some(prev.scroll_offset.max(0.0))
    }
}
