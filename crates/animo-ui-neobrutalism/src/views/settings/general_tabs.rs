//! `Settings -> Appearance / Notifications & Privacy / Schedule & API / About` tabs.

use animo_core::{
    AppAction, DensityChoice, SettingsTab, ThemeChoice,
};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, Skin, ThemeContext,
    apply_inset_border_sides, badge, button, card, switch, tabs, tabs_scrollable,
};
use rune::{El, Tx, col, row, text};

use crate::shell::AppHostState;

pub(super) fn general_tab(s: &AppHostState, tab: SettingsTab, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let avail_w = crate::theme::content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    match tab {
        SettingsTab::Appearance => {
            let theme_idx = match s.core.settings.theme {
                ThemeChoice::System => 0,
                ThemeChoice::Light => 1,
                ThemeChoice::Dark => 2,
            };
            let density_idx = usize::from(s.core.settings.density == DensityChoice::Compact);
            card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s4),
                col()
                    .w_full()
                    .gap(sp.s3)
                    .child(
                        text(t.label_sm.format_text("Theme"))
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(if avail_w < 460.0 {
                        tabs_scrollable(
                            skin,
                            ctx,
                            "settings-theme-tabs",
                            &["System", "Light", "Dark"],
                            theme_idx,
                            |st: &mut AppHostState, idx, tx| {
                                let next = match idx {
                                    1 => ThemeChoice::Light,
                                    2 => ThemeChoice::Dark,
                                    _ => ThemeChoice::System,
                                };
                                st.dispatch_action(AppAction::SetThemeChoice(next), tx);
                            },
                        )
                    } else {
                        tabs(
                            skin,
                            ctx,
                            "settings-theme-tabs",
                            &["System", "Light", "Dark"],
                            theme_idx,
                            |st: &mut AppHostState, idx, tx| {
                                let next = match idx {
                                    1 => ThemeChoice::Light,
                                    2 => ThemeChoice::Dark,
                                    _ => ThemeChoice::System,
                                };
                                st.dispatch_action(AppAction::SetThemeChoice(next), tx);
                            },
                        )
                    })
                    .child(
                        text(t.label_sm.format_text("Density"))
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(if avail_w < 460.0 {
                        tabs_scrollable(
                            skin,
                            ctx,
                            "settings-density-tabs",
                            &["Comfortable", "Compact"],
                            density_idx,
                            |st: &mut AppHostState, idx, tx| {
                                let next = if idx == 1 {
                                    DensityChoice::Compact
                                } else {
                                    DensityChoice::Comfortable
                                };
                                st.dispatch_action(AppAction::SetDensityChoice(next), tx);
                            },
                        )
                    } else {
                        tabs(
                            skin,
                            ctx,
                            "settings-density-tabs",
                            &["Comfortable", "Compact"],
                            density_idx,
                            |st: &mut AppHostState, idx, tx| {
                                let next = if idx == 1 {
                                    DensityChoice::Compact
                                } else {
                                    DensityChoice::Comfortable
                                };
                                st.dispatch_action(AppAction::SetDensityChoice(next), tx);
                            },
                        )
                    })
                    .child(switch(
                        skin,
                        ctx,
                        "settings-reduced-motion",
                        "Reduced Motion (0ms Instant Transitions)",
                        s.core.settings.reduced_motion,
                        false,
                        |st: &mut AppHostState, tx| {
                            st.dispatch_action(AppAction::ToggleReducedMotion, tx);
                        },
                    )),
            )
        }
        SettingsTab::NotificationsPrivacy => card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s3)
                .child(
                    text(t.label_sm.format_text("Notifications"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(switch(
                    skin,
                    ctx,
                    "settings-notify-airing",
                    "Airing Episode Alerts",
                    s.core.settings.notify_airing,
                    false,
                    |st: &mut AppHostState, tx| {
                        st.dispatch_action(AppAction::ToggleNotifyAiring, tx);
                    },
                ))
                .child(switch(
                    skin,
                    ctx,
                    "settings-notify-social",
                    "Social & Mention Notifications",
                    s.core.settings.notify_social,
                    false,
                    |st: &mut AppHostState, tx| {
                        st.dispatch_action(AppAction::ToggleNotifySocial, tx);
                    },
                ))
                .child(apply_inset_border_sides(
                    col()
                        .w_full()
                        .mt(sp.s2)
                        .pt(sp.s3)
                        .gap(sp.s3)
                        .child(
                            text(t.label_sm.format_text("Privacy & Content"))
                                .font(t.label_sm.to_text_style())
                                .color(c.text_muted),
                        )
                        .child(switch(
                            skin,
                            ctx,
                            "settings-followers-only",
                            "Followers-Only Feed Filter",
                            s.core.settings.followers_only_feed,
                            false,
                            |st: &mut AppHostState, tx| {
                                st.dispatch_action(AppAction::ToggleFollowersOnlyFeed, tx);
                            },
                        ))
                        .child(switch(
                            skin,
                            ctx,
                            "settings-hide-spoilers",
                            "Collapse Spoiler Tags & Notes by Default",
                            s.core.settings.hide_spoilers_default,
                            false,
                            |st: &mut AppHostState, tx| {
                                st.dispatch_action(AppAction::ToggleHideSpoilersDefault, tx);
                            },
                        ))
                        .child(switch(
                            skin,
                            ctx,
                            "settings-show-adult",
                            "Show Adult (18+) Entries in Browse",
                            s.core.settings.show_adult_content,
                            false,
                            |st: &mut AppHostState, tx| {
                                st.dispatch_action(AppAction::ToggleShowAdultContent, tx);
                            },
                        )),
                    [b.hairline, 0.0, 0.0, 0.0],
                    c.border_subtle,
                    ctx.scale_factor,
                )),
        ),
        SettingsTab::ScheduleApi => card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s3)
                .child(switch(
                    skin,
                    ctx,
                    "settings-week-start",
                    "Start Airing Week on Sunday",
                    s.core.settings.week_starts_sunday,
                    false,
                    |st: &mut AppHostState, tx| {
                        st.dispatch_action(AppAction::ToggleWeekStartsSunday, tx);
                    },
                ))
                .child(switch(
                    skin,
                    ctx,
                    "settings-offline-ro",
                    "Offline Read-Only Mode",
                    s.core.settings.offline_read_only,
                    false,
                    |st: &mut AppHostState, tx| {
                        st.dispatch_action(AppAction::ToggleOfflineReadOnly, tx);
                    },
                ))
                .child(
                    row()
                        .gap(sp.s2)
                        .center_y()
                        .flex_wrap()
                        .child(badge(
                            skin,
                            ctx,
                            &format!(
                                "Rate Limit {} / {}",
                                s.core.rate_limit.remaining, s.core.rate_limit.limit
                            ),
                            if s.core.rate_limit.remaining == 0 {
                                BadgeTone::Negative
                            } else {
                                BadgeTone::Positive
                            },
                        ))
                        .child(badge(
                            skin,
                            ctx,
                            if s.core.host_online {
                                "Online"
                            } else {
                                "Offline"
                            },
                            if s.core.host_online {
                                BadgeTone::Neutral
                            } else {
                                BadgeTone::Warning
                            },
                        ))
                        .child(button(
                            skin,
                            ctx,
                            ButtonConfig::new("settings-clear-cache", "Clear Cache")
                                .variant(ButtonVariant::Secondary),
                            |st: &mut AppHostState, tx: &mut Tx| {
                                st.dispatch_action(AppAction::ClearCache, tx);
                            },
                        )),
                )
                .child(
                    text("Transport uses first-party rune-http + rune-json with OS-native TLS 1.2+ verification (animo-tls) and atomic AppDirs/Prefs caching.")
                        .wrap()
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        ),
        SettingsTab::About => card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s3)
                .child(
                    text("Animo v0.1.0")
                        .font(t.heading_2.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text("100% Rune-native AniList client built on anomalyco/rune + neo_brutalism_rune (Neo-Brutalism v3.2). Headless animo-core keeps UI skins fully swappable.")
                        .wrap()
                        .font(t.body_md.to_text_style())
                        .color(c.text_muted),
                )
                .child(button(
                    skin,
                    ctx,
                    ButtonConfig::new("settings-reset-defaults", "Reset Defaults")
                        .variant(ButtonVariant::Destructive),
                    |st: &mut AppHostState, tx: &mut Tx| {
                        st.dispatch_action(AppAction::ResetSettingsDefaults, tx);
                    },
                )),
        ),

        _ => unreachable!(),
    }
}
