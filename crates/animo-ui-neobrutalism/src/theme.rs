//! Adapters mapping `animo-core` domain enums to `neo_brutalism_rune` tokens and shell metrics.

use animo_core::{DensityChoice, FocusSlot, NoticeTone, SimpleDate, ThemeChoice};
use neo_brutalism_rune::{
    Breakpoint, CalendarDate, Density, NeoBrutalismTheme, Skin, ThemeContext, ThemeMode, ToastTone,
};
use rune::{El, el, text};

/// Maximum inner content width (`dp`) centered inside the scroll viewport on ultra-wide displays.
pub const MAX_CONTENT_WIDTH_DP: f32 = 1360.0;

/// Short-landscape viewport height threshold (`dp`).
pub const SHORT_LANDSCAPE_MAX_H_DP: f32 = 620.0;

/// Narrow threshold (`dp`) below which `TopBar` collapses dossier search to icon-only.
pub const COMPACT_SEARCH_ICON_MAX_W_DP: f32 = 640.0;

/// Borrows the cached zero-allocation Neo-Brutalism v3.2 preset for the active theme mode.
#[inline]
pub fn active_skin(mode: ThemeMode) -> &'static dyn Skin {
    NeoBrutalismTheme::preset_for_mode(mode)
}

/// Shared `TopBar` and sidebar/rail brand header height (`dp`, excluding `safe_area.top`):
/// - `52dp` on short landscape (`<= 620dp` height)
/// - `56dp` on `Compact` portrait
/// - `60dp` on `Expanded` / `Medium`
#[inline]
pub fn topbar_h_dp(viewport_h_dp: f32, bp: Breakpoint) -> f32 {
    if viewport_h_dp.is_finite() && viewport_h_dp > 0.0 && viewport_h_dp <= SHORT_LANDSCAPE_MAX_H_DP {
        52.0
    } else if bp == Breakpoint::Compact {
        56.0
    } else {
        60.0
    }
}

/// Converts core theme preference into `neo_brutalism_rune`'s optional override (`None` = system).
#[inline]
pub fn to_mode_override(choice: ThemeChoice) -> Option<ThemeMode> {
    match choice {
        ThemeChoice::System => None,
        ThemeChoice::Light => Some(ThemeMode::Light),
        ThemeChoice::Dark => Some(ThemeMode::Dark),
    }
}

/// Converts core density preference into `neo_brutalism_rune::Density`.
#[inline]
pub fn to_density(choice: DensityChoice) -> Density {
    match choice {
        DensityChoice::Comfortable => Density::Comfortable,
        DensityChoice::Compact => Density::Compact,
    }
}

/// Converts core notice tone into `neo_brutalism_rune::ToastTone`.
#[inline]
pub fn to_toast_tone(tone: NoticeTone) -> ToastTone {
    match tone {
        NoticeTone::Info => ToastTone::Info,
        NoticeTone::Success => ToastTone::Success,
        NoticeTone::Warning => ToastTone::Warning,
        NoticeTone::Danger => ToastTone::Danger,
    }
}

/// Converts a core [`SimpleDate`] into a `neo_brutalism_rune::CalendarDate`.
#[allow(dead_code)] // Used by Phase 2 DatePicker / Edit Entry modal.
#[inline]
pub fn to_calendar_date(date: SimpleDate) -> CalendarDate {
    CalendarDate::new(date.year, date.month, date.day)
}

/// Converts a `neo_brutalism_rune::CalendarDate` back into a core [`SimpleDate`].
#[allow(dead_code)] // Used by Phase 2 DatePicker / Edit Entry modal.
#[inline]
pub fn from_calendar_date(date: CalendarDate) -> SimpleDate {
    SimpleDate::new(date.year, date.month, date.day)
}

/// Maps a logical core [`FocusSlot`] to this skin's concrete widget key (zero heap leaks).
#[inline]
pub fn focus_slot_key(slot: FocusSlot) -> String {
    match slot {
        FocusSlot::CatalogSearchTrigger => "topbar-search".to_owned(),
        FocusSlot::EditCard(id) => format!("edit-card-{id}"),
        FocusSlot::Custom(key) => key.to_owned(),
    }
}

/// Computes the usable horizontal width (`dp`) available for inner `adaptive_grid` layouts.
#[inline]
pub fn content_grid_width_dp(
    ctx: ThemeContext,
    bp: Breakpoint,
    sidebar_collapsed: bool,
    sidebar_width_dp: f32,
) -> f32 {
    let nav_w = match bp {
        Breakpoint::Expanded if !sidebar_collapsed => sidebar_width_dp,
        Breakpoint::Expanded | Breakpoint::Medium => neo_brutalism_rune::RAIL_WIDTH_DP,
        Breakpoint::Compact => 0.0,
    };
    let outer_pad = 44.0 + ctx.safe_area.left + ctx.safe_area.right;
    (ctx.viewport_size.0 - nav_w - outer_pad).clamp(240.0, MAX_CONTENT_WIDTH_DP)
}

/// Renders an uppercase `label_sm` section heading sitting directly over the `DotGrid` canvas
/// with a subtle `surface_canvas` knockout and `text_primary` ink so dots never cut through thin
/// letterforms.
#[inline]
pub fn canvas_section_heading(skin: &dyn Skin, label: &str) -> El {
    let c = skin.colors();
    let t = skin.typography();
    el().self_start()
        .px(4.0)
        .py(1.0)
        .fill(c.surface_canvas)
        .child(
            text(t.label_sm.format_text(label))
                .single_line()
                .font(t.label_sm.to_text_style())
                .color(c.text_primary),
        )
}

/// Renders a secondary subtitle (native / romaji title, language) sitting directly over the
/// `DotGrid` canvas with a subtle `surface_canvas` knockout for crisp micro-legibility.
#[inline]
pub fn canvas_subtitle(skin: &dyn Skin, subtitle: impl AsRef<str>) -> El {
    let c = skin.colors();
    let t = skin.typography();
    el().self_start()
        .px(4.0)
        .py(1.0)
        .fill(c.surface_canvas)
        .child(
            text(subtitle.as_ref())
                .wrap()
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        )
}
