//! Screen 7: `Settings` — 6 tabs matching `DESIGN_BLUEPRINT.md`.

mod account;
mod general_tabs;
mod lists_scoring;

use animo_core::{AppAction, SettingsTab};
use neo_brutalism_rune::{Breakpoint, Skin, ThemeContext};
use rune::{El, col};

use crate::components::responsive_tabs;
use crate::shell::AppHostState;

pub fn settings_view(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let sp = skin.spacing();
    let labels: Vec<&str> = SettingsTab::ALL.iter().map(|t| t.label()).collect();
    let active_idx = SettingsTab::ALL
        .iter()
        .position(|&t| t == s.core.settings_tab)
        .unwrap_or(0);
    let tab_bar = responsive_tabs(
        skin,
        ctx,
        bp,
        "settings-tabs",
        &labels,
        active_idx,
        |st: &mut AppHostState, idx: usize, tx: &mut rune::Tx| {
            if let Some(&tab) = SettingsTab::ALL.get(idx) {
                st.dispatch_action(AppAction::SetSettingsTab(tab), tx);
            }
        },
    );
    let body = match s.core.settings_tab {
        SettingsTab::Account => account::account_tab(s, skin, ctx, bp),
        SettingsTab::ListsScoring => lists_scoring::lists_scoring_tab(s, skin, ctx, bp),
        other => general_tabs::general_tab(s, other, skin, ctx, bp),
    };
    col().w_full().gap(sp.s4).child(tab_bar).child(body)
}
