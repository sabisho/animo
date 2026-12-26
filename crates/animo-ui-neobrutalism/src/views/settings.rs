//! Screen 7: `Settings` (`route_key: "settings"`).
//!
//! 5 closed-border tabs (`Account`, `Lists & Scoring`, `Appearance`, `Schedule & API`, `About`),
//! Custom Lists CRUD with inline validation + confirm dialog, and `Reset Defaults`.

use animo_core::{
    AppAction, DensityChoice, FocusSlot, Overlay, ScoreFormat, SettingsTab, ThemeChoice, TitleLang,
};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier, ShadowPolarity,
    Skin, TextInputConfig, ThemeContext, apply_inset_border, apply_inset_border_sides, badge,
    button, card, elevated_surface, media_frame, switch, tabs, tabs_scrollable, text_input,
};
use rune::{El, SurfaceFit, Tx, col, el, row, text};

use crate::shell::AppHostState;
use crate::theme::content_grid_width_dp;

pub fn settings_view(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);

    let tab_labels: [&str; 6] = [
        SettingsTab::Account.label(),
        SettingsTab::ListsScoring.label(),
        SettingsTab::Appearance.label(),
        SettingsTab::NotificationsPrivacy.label(),
        SettingsTab::ScheduleApi.label(),
        SettingsTab::About.label(),
    ];
    let active_idx = SettingsTab::ALL
        .iter()
        .position(|&x| x == s.core.settings_tab)
        .unwrap_or(0);

    let tab_strip = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s3),
        if avail_w < 780.0 {
            tabs_scrollable(
                skin,
                ctx,
                "settings-tabs",
                &tab_labels,
                active_idx,
                |st: &mut AppHostState, idx, tx| {
                    if let Some(&tab) = SettingsTab::ALL.get(idx) {
                        st.dispatch_action(AppAction::SetSettingsTab(tab), tx);
                    }
                },
            )
        } else {
            tabs(
                skin,
                ctx,
                "settings-tabs",
                &tab_labels,
                active_idx,
                |st: &mut AppHostState, idx, tx| {
                    if let Some(&tab) = SettingsTab::ALL.get(idx) {
                        st.dispatch_action(AppAction::SetSettingsTab(tab), tx);
                    }
                },
            )
        },
    );

    let panel = match s.core.settings_tab {
        SettingsTab::Account => {
            match &s.core.auth_status {
                animo_core::AuthStatus::SignedIn {
                    username,
                    viewer_id,
                    ..
                } => {
                    let anime_count = s
                        .core
                        .media
                        .iter()
                        .filter(|m| {
                            m.media_type == animo_core::MediaType::Anime && m.list_entry.is_some()
                        })
                        .count();
                    let manga_count = s
                        .core
                        .media
                        .iter()
                        .filter(|m| {
                            m.media_type == animo_core::MediaType::Manga && m.list_entry.is_some()
                        })
                        .count();
                    let initial = username
                        .chars()
                        .next()
                        .map(|ch| ch.to_ascii_uppercase().to_string())
                        .unwrap_or_else(|| "A".to_owned());
                    let avatar_inner = if let Some(img) = &s.ui.viewer_avatar
                        && img.size().is_some()
                    {
                        el().w_full()
                            .h_full()
                            .child(
                                el().absolute(0.0, 0.0)
                                    .w_full()
                                    .h_full()
                                    .pixels_fit(img.pixels(), SurfaceFit::Fill),
                            )
                            .child(apply_inset_border(
                                el().absolute(0.0, 0.0).w_full().h_full().inert(),
                                b.strong,
                                c.border_strong,
                                ctx.scale_factor,
                            ))
                    } else {
                        el().w_full()
                            .h_full()
                            .center()
                            .fill(c.accent_primary)
                            .child(
                                text(&initial)
                                    .font(t.heading_1.to_text_style())
                                    .color(c.text_on_accent),
                            )
                    };
                    let avatar = media_frame(skin, ctx, 96.0, 96.0, avatar_inner);
                    let sync_lbl = if s.ui.syncing { "Syncing..." } else { "Sync List" };

                    card(
                        skin,
                        ctx,
                        CardConfig::default_card(skin).padding(sp.s5),
                        col()
                            .w_full()
                            .gap(sp.s4)
                            .child(
                                row()
                                    .w_full()
                                    .gap(sp.s4)
                                    .center_y()
                                    .flex_wrap()
                                    .child(avatar)
                                    .child(
                                        col()
                                            .grow(1.0)
                                            .min_w(0.0)
                                            .gap(sp.s2)
                                            .child(
                                                text(username)
                                                    .wrap()
                                                    .font(t.heading_1.to_text_style())
                                                    .color(c.text_primary),
                                            )
                                            .child(
                                                row()
                                                    .gap(sp.s2)
                                                    .center_y()
                                                    .flex_wrap()
                                                    .child(badge(
                                                        skin,
                                                        ctx,
                                                        &format!("ID #{viewer_id}"),
                                                        BadgeTone::Neutral,
                                                    ))
                                                    .child(badge(
                                                        skin,
                                                        ctx,
                                                        &format!("{anime_count} Anime"),
                                                        BadgeTone::Secondary,
                                                    ))
                                                    .child(badge(
                                                        skin,
                                                        ctx,
                                                        &format!("{manga_count} Manga"),
                                                        BadgeTone::Neutral,
                                                    )),
                                            ),
                                    ),
                            )
                            .child(apply_inset_border_sides(
                                row()
                                    .w_full()
                                    .pt(sp.s4)
                                    .gap(sp.s2)
                                    .flex_wrap()
                                    .child(button(
                                        skin,
                                        ctx,
                                        ButtonConfig::new("settings-sync-now", sync_lbl)
                                            .variant(ButtonVariant::Primary)
                                            .disabled(
                                                s.ui.syncing || s.core.settings.offline_read_only,
                                            ),
                                        |st: &mut AppHostState, tx: &mut Tx| {
                                            st.dispatch_action(AppAction::SyncAccountData, tx);
                                        },
                                    ))
                                    .child(button(
                                        skin,
                                        ctx,
                                        ButtonConfig::new("settings-sign-out", "Sign Out")
                                            .variant(ButtonVariant::Secondary),
                                        |st: &mut AppHostState, tx: &mut Tx| {
                                            st.dispatch_action(AppAction::SignOut, tx);
                                        },
                                    )),
                                [b.hairline, 0.0, 0.0, 0.0],
                                c.border_subtle,
                                ctx.scale_factor,
                            )),
                    )
                }
                animo_core::AuthStatus::Authorizing | animo_core::AuthStatus::Verifying => {
                    let heading = if matches!(s.core.auth_status, animo_core::AuthStatus::Verifying)
                    {
                        "Signing you in..."
                    } else {
                        "Continue in your browser"
                    };
                    card(
                        skin,
                        ctx,
                        CardConfig::default_card(skin).padding(sp.s6),
                        col()
                            .w_full()
                            .items_center()
                            .gap(sp.s3)
                            .child(
                                text(heading)
                                    .font(t.heading_2.to_text_style())
                                    .color(c.text_primary),
                            )
                            .child(
                                text("Approve Animo on AniList to sync your profile and lists.")
                                    .wrap()
                                    .font(t.body_md.to_text_style())
                                    .color(c.text_muted),
                            )
                            .child(row().w_full().center().child(button(
                                skin,
                                ctx,
                                ButtonConfig::new("settings-cancel-login", "Cancel")
                                    .variant(ButtonVariant::Secondary),
                                |st: &mut AppHostState, tx: &mut Tx| {
                                    st.dispatch_action(AppAction::CancelSignIn, tx);
                                },
                            ))),
                    )
                }
                animo_core::AuthStatus::SignedOut => {
                    let emblem = elevated_surface(
                        skin,
                        ElevationTier::Tier2,
                        ShadowPolarity::Neutral,
                        ctx.scale_factor,
                        apply_inset_border(
                            el().size(56.0, 56.0)
                                .center()
                                .fill(c.accent_primary)
                                .child(
                                    text("A")
                                        .font(t.heading_1.to_text_style())
                                        .color(c.text_on_accent),
                                ),
                            b.strong,
                            c.border_strong,
                            ctx.scale_factor,
                        ),
                    );
                    card(
                        skin,
                        ctx,
                        CardConfig::default_card(skin).padding(sp.s6),
                        col()
                            .w_full()
                            .items_center()
                            .gap(sp.s4)
                            .child(emblem)
                            .child(
                                col()
                                    .items_center()
                                    .gap(sp.s1)
                                    .child(
                                        text("AniList")
                                            .font(t.heading_1.to_text_style())
                                            .color(c.text_primary),
                                    )
                                    .child(
                                        text("Sync your lists, progress, and profile picture.")
                                            .wrap()
                                            .font(t.body_md.to_text_style())
                                            .color(c.text_muted),
                                    ),
                            )
                            .child(row().w_full().center().child(button(
                                skin,
                                ctx,
                                ButtonConfig::new("settings-login-one-click", "Login with AniList")
                                    .variant(ButtonVariant::Primary),
                                |st: &mut AppHostState, tx: &mut Tx| {
                                    st.dispatch_action(AppAction::StartLoopbackSignIn, tx);
                                },
                            ))),
                    )
                }
            }
        }
        SettingsTab::ListsScoring => {
            let lang_idx = match s.core.settings.title_lang {
                TitleLang::English => 0,
                TitleLang::Romaji => 1,
                TitleLang::Native => 2,
            };
            let score_idx = match s.core.settings.score_format {
                ScoreFormat::Point100 => 0,
                ScoreFormat::Point10Decimal => 1,
                ScoreFormat::Point10 => 2,
                ScoreFormat::Point5 => 3,
                ScoreFormat::Point3 => 4,
            };
            let mut list_rows = col().w_full().gap(sp.s2);
            for (idx, cl) in s.core.custom_lists.iter().enumerate() {
                let pub_key = format!("custom-list-pub-{idx}");
                let del_key = format!("custom-list-del-{idx}");
                list_rows = list_rows.child(apply_inset_border_sides(
                    row()
                        .w_full()
                        .py(sp.s2)
                        .gap(sp.s2)
                        .center_y()
                        .justify_between()
                        .flex_wrap()
                        .child(
                            text(&cl.name)
                                .font(t.label_md.to_text_style())
                                .color(c.text_primary),
                        )
                        .child(
                            row()
                                .gap(sp.s2)
                                .center_y()
                                .child(button(
                                    skin,
                                    ctx,
                                    ButtonConfig::new(
                                        &pub_key,
                                        if cl.is_public { "Public" } else { "Private" },
                                    )
                                    .variant(ButtonVariant::Secondary),
                                    move |st: &mut AppHostState, tx: &mut Tx| {
                                        st.dispatch_action(
                                            AppAction::ToggleCustomListPublic { index: idx },
                                            tx,
                                        );
                                    },
                                ))
                                .child(button(
                                    skin,
                                    ctx,
                                    ButtonConfig::new(&del_key, "Delete")
                                        .variant(ButtonVariant::Destructive),
                                    move |st: &mut AppHostState, tx: &mut Tx| {
                                        st.dispatch_action(
                                            AppAction::OpenOverlay {
                                                overlay: Overlay::ConfirmDeleteCustomList {
                                                    index: idx,
                                                },
                                                return_focus: Some(FocusSlot::Custom(
                                                    "custom-list-add-btn",
                                                )),
                                            },
                                            tx,
                                        );
                                    },
                                )),
                        ),
                    [0.0, 0.0, b.hairline, 0.0],
                    c.border_subtle,
                    ctx.scale_factor,
                ));
            }
            let mut input_cfg = TextInputConfig::new("custom-list-input", "New custom list name...");
            if let Some(err) = &s.core.custom_list_error {
                input_cfg = input_cfg.error(err);
            }

            col()
                .w_full()
                .gap(sp.s4)
                .child(card(
                    skin,
                    ctx,
                    CardConfig::default_card(skin).padding(sp.s4),
                    col()
                        .w_full()
                        .gap(sp.s3)
                        .child(
                            text(t.label_sm.format_text("Title Language"))
                                .font(t.label_sm.to_text_style())
                                .color(c.text_muted),
                        )
                        .child(if avail_w < 460.0 {
                            tabs_scrollable(
                                skin,
                                ctx,
                                "settings-title-lang",
                                &["English", "Romaji", "Native"],
                                lang_idx,
                                |st: &mut AppHostState, idx, tx| {
                                    let next = match idx {
                                        1 => TitleLang::Romaji,
                                        2 => TitleLang::Native,
                                        _ => TitleLang::English,
                                    };
                                    st.dispatch_action(AppAction::SetTitleLang(next), tx);
                                },
                            )
                        } else {
                            tabs(
                                skin,
                                ctx,
                                "settings-title-lang",
                                &["English", "Romaji", "Native"],
                                lang_idx,
                                |st: &mut AppHostState, idx, tx| {
                                    let next = match idx {
                                        1 => TitleLang::Romaji,
                                        2 => TitleLang::Native,
                                        _ => TitleLang::English,
                                    };
                                    st.dispatch_action(AppAction::SetTitleLang(next), tx);
                                },
                            )
                        })
                        .child(
                            text(t.label_sm.format_text("Score Format"))
                                .font(t.label_sm.to_text_style())
                                .color(c.text_muted),
                        )
                        .child(if avail_w < 520.0 {
                            tabs_scrollable(
                                skin,
                                ctx,
                                "settings-score-fmt",
                                &["100", "10.0", "10", "5 Star", "3 Tier"],
                                score_idx,
                                |st: &mut AppHostState, idx, tx| {
                                    let next = match idx {
                                        1 => ScoreFormat::Point10Decimal,
                                        2 => ScoreFormat::Point10,
                                        3 => ScoreFormat::Point5,
                                        4 => ScoreFormat::Point3,
                                        _ => ScoreFormat::Point100,
                                    };
                                    st.dispatch_action(AppAction::SetScoreFormat(next), tx);
                                },
                            )
                        } else {
                            tabs(
                                skin,
                                ctx,
                                "settings-score-fmt",
                                &["100", "10.0", "10", "5 Star", "3 Tier"],
                                score_idx,
                                |st: &mut AppHostState, idx, tx| {
                                    let next = match idx {
                                        1 => ScoreFormat::Point10Decimal,
                                        2 => ScoreFormat::Point10,
                                        3 => ScoreFormat::Point5,
                                        4 => ScoreFormat::Point3,
                                        _ => ScoreFormat::Point100,
                                    };
                                    st.dispatch_action(AppAction::SetScoreFormat(next), tx);
                                },
                            )
                        })
                        .child(switch(
                            skin,
                            ctx,
                            "settings-default-private",
                            "Default New Entries to Private",
                            s.core.settings.default_private,
                            false,
                            |st: &mut AppHostState, tx| {
                                st.dispatch_action(AppAction::ToggleDefaultPrivate, tx);
                            },
                        ))
                        .child(switch(
                            skin,
                            ctx,
                            "settings-auto-start",
                            "Auto-set Start Date on First Progress",
                            s.core.settings.auto_start_date,
                            false,
                            |st: &mut AppHostState, tx| {
                                st.dispatch_action(AppAction::ToggleAutoStartDate, tx);
                            },
                        ))
                        .child(switch(
                            skin,
                            ctx,
                            "settings-auto-complete",
                            "Auto-complete at Final Episode / Chapter",
                            s.core.settings.auto_complete,
                            false,
                            |st: &mut AppHostState, tx| {
                                st.dispatch_action(AppAction::ToggleAutoComplete, tx);
                            },
                        )),
                ))
                .child(card(
                    skin,
                    ctx,
                    CardConfig::default_card(skin).padding(sp.s4),
                    col()
                        .w_full()
                        .gap(sp.s3)
                        .child(
                            text(t.label_sm.format_text("Custom Lists"))
                                .font(t.label_sm.to_text_style())
                                .color(c.text_muted),
                        )
                        .child(list_rows)
                        .child(
                            row()
                                .w_full()
                                .gap(sp.s2)
                                .center_y()
                                .child(el().grow(1.0).min_w(0.0).child(text_input(
                                    skin,
                                    ctx,
                                    input_cfg,
                                    &s.ui.custom_list_edit,
                                    |st: &mut AppHostState| &mut st.ui.custom_list_edit,
                                )))
                                .child(button(
                                    skin,
                                    ctx,
                                    ButtonConfig::new("custom-list-add-btn", "Add")
                                        .variant(ButtonVariant::Primary),
                                    |st: &mut AppHostState, tx: &mut Tx| {
                                        let name = st.ui.custom_list_edit.text.clone();
                                        st.dispatch_action(AppAction::AddCustomList { name }, tx);
                                        if st.core.custom_list_error.is_none() {
                                            st.ui.custom_list_edit.text.clear();
                                        }
                                    },
                                )),
                        ),
                ))
        }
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
    };

    col().w_full().gap(sp.s4).child(tab_strip).child(panel)
}
