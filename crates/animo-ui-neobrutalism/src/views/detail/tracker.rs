//! Media Detail list-entry tracker card (status, score, progress, dates).

use animo_core::helpers::{
    format_score, status_text, total_of, unit_label,
};
use animo_core::{
    AppAction, FocusSlot, ListStatus, Media, MediaType,
};
use neo_brutalism_rune::{
    BentoSpan, Breakpoint, ButtonConfig,
    ButtonVariant, CardConfig, DropdownConfig, ElevationTier, NumericStepperConfig, Skin, ThemeContext,
    bento_grid, button, card, dropdown_with_highlight,
    numeric_stepper, progress_bar_segmented, progress_bar_solid,
};
use rune::{El, Tx, col, row, text};

use crate::shell::AppHostState;
use crate::theme::{
    SCORE_PRESETS, content_grid_width_dp, score_preset_index,
};

pub(super) fn build_tracker_section(
    s: &AppHostState,
    media: &Media,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let id = media.id;
    let max = total_of(media);
    let unit = unit_label(media.media_type);
    let is_anime = media.media_type == MediaType::Anime;

    let Some(entry) = &media.list_entry else {
        let plan_label = if is_anime {
            "+ Plan to Watch"
        } else {
            "+ Plan to Read"
        };
        let start_label = if is_anime {
            "Start Watching"
        } else {
            "Start Reading"
        };
        return card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            row()
                .w_full()
                .gap(sp.s3)
                .center_y()
                .justify_between()
                .flex_wrap()
                .child(
                    text("Not on your list yet")
                        .font(t.body_md.to_text_style())
                        .color(c.text_muted),
                )
                .child(
                    row()
                        .gap(sp.s2)
                        .flex_wrap()
                        .child(button(
                            skin,
                            ctx,
                            ButtonConfig::new("detail-start-btn", start_label)
                                .variant(ButtonVariant::Secondary),
                            move |st: &mut AppHostState, tx: &mut Tx| {
                                st.dispatch_action(AppAction::StartEntry { media_id: id }, tx);
                            },
                        ))
                        .child(button(
                            skin,
                            ctx,
                            ButtonConfig::new("detail-plan-btn", plan_label)
                                .variant(ButtonVariant::Primary),
                            move |st: &mut AppHostState, tx: &mut Tx| {
                                st.dispatch_action(AppAction::AddToPlanning { media_id: id }, tx);
                            },
                        )),
                ),
        );
    };

    let progress_title = if is_anime {
        "Episodes Watched"
    } else {
        "Chapters Read"
    };
    let bar = match max {
        Some(limit) if limit > 0 && limit <= 24 => progress_bar_segmented(
            skin,
            ctx,
            entry.progress.max(0) as usize,
            limit as usize,
            (entry.status == ListStatus::Current && entry.progress < limit)
                .then_some(entry.progress.max(0) as usize),
            16.0,
        ),
        _ => {
            let pct = match max {
                Some(limit) if limit > 0 => (entry.progress as f32 / limit as f32).clamp(0.0, 1.0),
                _ if entry.progress > 0 => 0.45,
                _ => 0.0,
            };
            progress_bar_solid(
                skin,
                ctx,
                None,
                None,
                pct,
                16.0,
                if entry.status == ListStatus::Completed {
                    c.status_success
                } else {
                    c.accent_secondary
                },
                entry.status == ListStatus::Current,
            )
        }
    };

    let is_complete = entry.status == ListStatus::Completed || max.is_some_and(|l| entry.progress >= l);
    let progress_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s3)
            .child(
                row()
                    .w_full()
                    .gap(sp.s2)
                    .center_y()
                    .justify_between()
                    .flex_wrap()
                    .child(
                        text(t.label_sm.format_text(progress_title))
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(button(
                        skin,
                        ctx,
                        ButtonConfig::new("detail-complete-btn", "Mark Complete")
                            .variant(ButtonVariant::Secondary)
                            .disabled(is_complete),
                        move |st: &mut AppHostState, tx: &mut Tx| {
                            st.dispatch_action(AppAction::CompleteEntry { media_id: id }, tx);
                        },
                    )),
            )
            .child(numeric_stepper(
                skin,
                ctx,
                NumericStepperConfig::new("detail-progress", entry.progress, max, unit),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::DecrementProgress { media_id: id }, tx);
                },
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::IncrementProgress { media_id: id }, tx);
                },
            ))
            .child(bar),
    );

    let status_labels: Vec<&str> = ListStatus::TABS
        .iter()
        .map(|&st| status_text(st, media.media_type))
        .collect();
    let status_idx = ListStatus::TABS
        .iter()
        .position(|&st| st == entry.status)
        .unwrap_or(0);
    let status_open = s.ui.open_dropdown_id.as_deref() == Some("detail-status-dd");
    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
    let card_inner_w = if avail_w < 680.0 || bp != Breakpoint::Expanded {
        (avail_w - sp.s4 * 2.0 - gutter).clamp(160.0, 320.0)
    } else {
        let right_w = (avail_w - skin.dashboard().bento_gap) * 0.75;
        let entry_w = (right_w - skin.dashboard().bento_gap) * (5.0 / 12.0);
        (entry_w - sp.s4 * 2.0 - gutter).clamp(160.0, 280.0)
    };
    let entry_dd_w = card_inner_w;
    let status_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("detail-status-dd", &status_labels, status_idx, status_open)
            .label("Status")
            .highlighted(s.ui.dropdown_hi)
            .width(entry_dd_w),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("detail-status-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("detail-status-dd".to_owned());
                st.ui.dropdown_hi = status_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        move |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            if let Some(&status) = ListStatus::TABS.get(idx) {
                st.dispatch_action(AppAction::SetEntryStatus { media_id: id, status }, tx);
            }
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    );

    let score_owned: Vec<String> = SCORE_PRESETS
        .iter()
        .map(|&v| format_score(v, s.core.settings.score_format))
        .collect();
    let score_refs: Vec<&str> = score_owned.iter().map(String::as_str).collect();
    let score_idx = score_preset_index(entry.score);
    let score_open = s.ui.open_dropdown_id.as_deref() == Some("detail-score-dd");
    let score_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("detail-score-dd", &score_refs, score_idx, score_open)
            .label("Score")
            .highlighted(s.ui.dropdown_hi)
            .width(entry_dd_w),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("detail-score-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("detail-score-dd".to_owned());
                st.ui.dropdown_hi = score_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        move |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            if let Some(&score) = SCORE_PRESETS.get(idx) {
                st.dispatch_action(AppAction::SetEntryScore { media_id: id, score }, tx);
            }
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    );

    let start_str = entry
        .started_at
        .map_or("—".to_owned(), |d| format!("{:04}-{:02}-{:02}", d.year, d.month, d.day));
    let end_str = entry
        .completed_at
        .map_or("—".to_owned(), |d| format!("{:04}-{:02}-{:02}", d.year, d.month, d.day));

    let entry_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s3)
            .child(
                text(t.label_sm.format_text("List Entry"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(status_dd)
            .child(score_dd)
            .child(
                text(format!("Start {start_str} · End {end_str}"))
                    .wrap()
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(button(
                skin,
                ctx,
                ButtonConfig::new("detail-full-editor", "Full Editor")
                    .variant(ButtonVariant::Secondary),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(
                        AppAction::OpenEditEntry {
                            media_id: id,
                            return_focus: Some(FocusSlot::Custom("detail-full-editor")),
                        },
                        tx,
                    );
                },
            )),
    );

    bento_grid(
        skin,
        bp,
        vec![
            (
                BentoSpan::Custom {
                    expanded: 7,
                    medium: 6,
                    compact: 1,
                },
                progress_card,
            ),
            (
                BentoSpan::Custom {
                    expanded: 5,
                    medium: 6,
                    compact: 1,
                },
                entry_card,
            ),
        ],
    )
}

