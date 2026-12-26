//! Shared Neo-Brutalist control helpers (`managed_dropdown`, `responsive_tabs`).

use neo_brutalism_rune::{
    Breakpoint, DropdownConfig, Skin, ThemeContext, dropdown_with_highlight, tabs, tabs_scrollable,
};
use rune::{El, Tx};

use crate::shell::AppHostState;

/// Renders a dropdown wired directly to `UiState::{open_dropdown_id, dropdown_hi}` so open/close,
/// keyboard highlight tracking, and outside-click dismissal stay uniform across every view.
#[allow(clippy::too_many_arguments)]
pub fn managed_dropdown(
    s: &AppHostState,
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    label: Option<&str>,
    options: &[&str],
    selected_idx: usize,
    width_dp: Option<f32>,
    on_select: impl Fn(&mut AppHostState, usize, &mut Tx) + Clone + 'static,
) -> El {
    let is_open = s.ui.open_dropdown_id.as_deref() == Some(key);
    let mut cfg = DropdownConfig::new(key, options, selected_idx, is_open)
        .highlighted(s.ui.dropdown_hi);
    if let Some(lbl) = label {
        cfg = cfg.label(lbl);
    }
    if let Some(w) = width_dp {
        cfg = cfg.width(w);
    }
    dropdown_with_highlight(
        skin,
        ctx,
        cfg,
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some(key) {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some(key.to_owned());
                st.ui.dropdown_hi = selected_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        move |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            on_select(st, idx, tx);
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    )
}

/// Switches automatically between fixed `tabs` (Expanded) and `tabs_scrollable` (Medium/Compact).
pub fn responsive_tabs<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
    key: &'static str,
    labels: &[&str],
    active_idx: usize,
    on_select: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> El {
    if bp == Breakpoint::Expanded {
        tabs(skin, ctx, key, labels, active_idx, on_select)
    } else {
        tabs_scrollable(skin, ctx, key, labels, active_idx, on_select)
    }
}
