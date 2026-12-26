//! `Settings -> Lists & Scoring` tab.

use animo_core::{
    AppAction, FocusSlot, Overlay, ScoreFormat, SettingsTab, TitleLang,
};
use neo_brutalism_rune::{
    Breakpoint, ButtonConfig, ButtonVariant, CardConfig, Skin, TextInputConfig, ThemeContext,
    apply_inset_border_sides, button, card, switch, tabs, tabs_scrollable, text_input,
};
use rune::{El, Tx, col, el, row, text};

use crate::shell::AppHostState;

pub(super) fn lists_scoring_tab(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let avail_w = crate::theme::content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    match SettingsTab::ListsScoring {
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

        _ => unreachable!(),
    }
}
