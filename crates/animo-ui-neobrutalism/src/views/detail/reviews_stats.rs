//! Media Detail Reviews & Stats tab + review accordion.

use animo_core::fixtures::{
    reviews_for_media, stats_for_media,
};
use animo_core::helpers::{
    format_score, parse_rich_review,
};
use animo_core::Media;
use neo_brutalism_rune::{
    BadgeTone, BarDatum, BarOrientation, BarStyle, BentoSpan, Breakpoint, CardConfig, ElevationTier,
    ProgressSegment, ShadowPolarity, Skin, ThemeContext,
    apply_inset_border, apply_inset_border_sides, apply_inset_focus_ring, badge, bar_chart,
    bento_grid, card, elevated_surface,
    snap_dp, sparkline, stacked_progress_bar, tonal_hover_surface,
};
use rune::{Cursor, El, Shape, Tx, col, el, row, text};

use super::detail_fetch_state_card;
use crate::shell::AppHostState;
use crate::theme::{
    canvas_section_heading,
    render_rich_paragraphs,
};

fn review_accordion(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &'static str,
    title: &str,
    expanded: bool,
    content: El,
    on_toggle: impl Fn(&mut AppHostState, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let chev_w = snap_dp(b.standard, ctx.scale_factor);
    let chev = if expanded {
        Shape::new()
            .stroke(vec![[3.0, 10.0], [8.0, 5.0], [13.0, 10.0]], chev_w, c.text_primary)
            .view_box(16.0, 16.0)
    } else {
        Shape::new()
            .stroke(vec![[3.0, 6.0], [8.0, 11.0], [13.0, 6.0]], chev_w, c.text_primary)
            .view_box(16.0, 16.0)
    };
    let header = apply_inset_focus_ring(
        row()
            .key(key)
            .role("button")
            .label(title)
            .focusable(true)
            .press_on_return()
            .w_full()
            .min_w(0.0)
            .min_h(ctx.min_hit_target_dp().max(44.0))
            .px(sp.s4)
            .py(sp.s3)
            .gap(sp.s3)
            .justify_between()
            .center_y()
            .cursor(Cursor::Pointer)
            .fill(if expanded {
                c.surface_subtle
            } else {
                c.surface_card
            })
            .hover(tonal_hover_surface(skin))
            .on_press(on_toggle)
            .child(
                el().grow(1.0).min_w(0.0).clip_x().child(
                    text(title)
                        .w_full()
                        .min_w(0.0)
                        .wrap()
                        .max_lines(2)
                        .font(t.heading_2.to_text_style())
                        .color(c.text_primary),
                ),
            )
            .child(el().size(16.0, 16.0).shape(chev)),
        skin,
        ctx.scale_factor,
    );
    let mut panel = col().w_full().min_w(0.0).fill(c.surface_card).child(header);
    if expanded {
        panel = panel.child(apply_inset_border_sides(
            col().w_full().min_w(0.0).padding(sp.s4).child(content),
            [b.standard, 0.0, 0.0, 0.0],
            c.border_strong,
            ctx.scale_factor,
        ));
    }
    let framed = apply_inset_border(panel, b.strong, c.border_strong, ctx.scale_factor);
    elevated_surface(
        skin,
        ElevationTier::Tier2,
        ShadowPolarity::Neutral,
        ctx.scale_factor,
        framed,
    )
}

fn render_rich_review_body(raw: &str, skin: &dyn Skin) -> El {
    render_rich_paragraphs(
        skin,
        parse_rich_review(raw),
        "No readable text in this review.",
    )
}

pub(super) fn build_reviews_stats_tab(
    s: &AppHostState,
    media: &Media,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    if let Some(live) = s.core.detail_cache.get(&media.id) {
        let [cur, plan, comp, pause, drop_n] = live.status_counts;
        let status_card = card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s3)
                .child(
                    text(t.label_sm.format_text("Status Distribution"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(if cur + plan + comp + pause + drop_n == 0 {
                    text("No status distribution recorded yet.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted)
                } else {
                    stacked_progress_bar(
                        skin,
                        ctx,
                        &[
                            ProgressSegment {
                                label: "Current",
                                value: cur as f32,
                                color: c.accent_secondary,
                            },
                            ProgressSegment {
                                label: "Planning",
                                value: plan as f32,
                                color: c.viz_neutral,
                            },
                            ProgressSegment {
                                label: "Completed",
                                value: comp as f32,
                                color: c.status_success,
                            },
                            ProgressSegment {
                                label: "Paused",
                                value: pause as f32,
                                color: c.status_warning,
                            },
                            ProgressSegment {
                                label: "Dropped",
                                value: drop_n as f32,
                                color: c.status_danger,
                            },
                        ],
                        true,
                    )
                }),
        );

        let peak = live
            .score_buckets
            .iter()
            .map(|(_, amt)| *amt)
            .max()
            .unwrap_or(0);
        let bar_data: Vec<BarDatum<'_>> = live
            .score_buckets
            .iter()
            .map(|(lbl, amt)| BarDatum {
                label: lbl.as_str(),
                value: *amt as f32,
                style: if *amt == peak && peak > 0 {
                    BarStyle::Highlight
                } else {
                    BarStyle::Standard
                },
            })
            .collect();
        let score_card = card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s3)
                .child(
                    text(t.label_sm.format_text("Score Distribution"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(if bar_data.is_empty() {
                    text("No score ratings recorded yet.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted)
                } else {
                    bar_chart(
                        skin,
                        ctx,
                        "detail-score-chart",
                        &bar_data,
                        168.0,
                        BarOrientation::Vertical,
                        s.ui.detail_score_hover,
                        |st: &mut AppHostState, idx, _tx| st.ui.detail_score_hover = idx,
                    )
                }),
        );

        let mut reviews_col = col()
            .w_full()
            .gap(sp.s3)
            .child(canvas_section_heading(skin, "User Reviews"));
        if live.reviews.is_empty() {
            reviews_col = reviews_col.child(card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s4),
                text("No AniList reviews posted for this title yet.")
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            ));
        } else {
            for (idx, rev) in live.reviews.iter().enumerate() {
                const REV_KEYS: [&str; 6] = ["rev-0", "rev-1", "rev-2", "rev-3", "rev-4", "rev-5"];
                let key = REV_KEYS.get(idx).copied().unwrap_or("rev-5");
                let expanded = s.ui.open_review_idx == Some(idx);
                let title = format!("@{} — {}", rev.author, rev.summary);
                let body = if expanded {
                    col()
                        .w_full()
                        .gap(sp.s2)
                        .child(
                            row()
                                .gap(sp.s2)
                                .center_y()
                                .flex_wrap()
                                .child(badge(
                                    skin,
                                    ctx,
                                    &format_score(rev.score, s.core.settings.score_format),
                                    BadgeTone::Positive,
                                ))
                                .child(badge(
                                    skin,
                                    ctx,
                                    &format!("{} Helpful", rev.helpful_count),
                                    BadgeTone::Neutral,
                                ))
                                .child(if rev.has_spoiler {
                                    badge(skin, ctx, "Contains Spoilers", BadgeTone::Warning)
                                } else {
                                    el()
                                }),
                        )
                        .child(render_rich_review_body(&rev.body, skin))
                } else {
                    el()
                };
                reviews_col = reviews_col.child(review_accordion(
                    skin,
                    ctx,
                    key,
                    &title,
                    expanded,
                    body,
                    move |st: &mut AppHostState, _tx: &mut Tx| {
                        st.ui.open_review_idx = if st.ui.open_review_idx == Some(idx) {
                            None
                        } else {
                            Some(idx)
                        };
                    },
                ));
            }
        }

        return col()
            .w_full()
            .gap(sp.s4)
            .child(bento_grid(
                skin,
                bp,
                vec![
                    (BentoSpan::Half, status_card),
                    (BentoSpan::Half, score_card),
                ],
            ))
            .child(reviews_col);
    }

    if media.id > 1000 {
        return detail_fetch_state_card(
            s,
            media.id,
            skin,
            ctx,
            "Reviews & stats not loaded",
            "Fetch community ratings and reviews from AniList.",
        );
    }

    let stats = stats_for_media(media.id);
    let [cur, plan, comp, pause, drop_n] = stats.status_counts;

    let status_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s3)
            .child(
                text(t.label_sm.format_text("Status Distribution"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(stacked_progress_bar(
                skin,
                ctx,
                &[
                    ProgressSegment {
                        label: "Current",
                        value: cur as f32,
                        color: c.accent_secondary,
                    },
                    ProgressSegment {
                        label: "Planning",
                        value: plan as f32,
                        color: c.viz_neutral,
                    },
                    ProgressSegment {
                        label: "Completed",
                        value: comp as f32,
                        color: c.status_success,
                    },
                    ProgressSegment {
                        label: "Paused",
                        value: pause as f32,
                        color: c.status_warning,
                    },
                    ProgressSegment {
                        label: "Dropped",
                        value: drop_n as f32,
                        color: c.status_danger,
                    },
                ],
                true,
            ))
            .child(
                row()
                    .w_full()
                    .gap(sp.s3)
                    .center_y()
                    .justify_between()
                    .child(
                        text("Popularity Trend")
                            .font(t.body_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(sparkline(skin, ctx, &stats.trend, 160.0, 28.0)),
            ),
    );

    let peak = stats.scores.iter().map(|b| b.count).max().unwrap_or(0);
    let bar_data: Vec<BarDatum<'_>> = stats
        .scores
        .iter()
        .map(|b| BarDatum {
            label: b.label,
            value: b.count as f32,
            style: if b.count == peak && peak > 0 {
                BarStyle::Highlight
            } else {
                BarStyle::Standard
            },
        })
        .collect();
    let score_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s3)
            .child(
                text(t.label_sm.format_text("Score Distribution"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(bar_chart(
                skin,
                ctx,
                "detail-score-chart",
                &bar_data,
                168.0,
                BarOrientation::Vertical,
                s.ui.detail_score_hover,
                |st: &mut AppHostState, idx, _tx| st.ui.detail_score_hover = idx,
            )),
    );

    let mut reviews_col = col()
        .w_full()
        .gap(sp.s3)
        .child(canvas_section_heading(skin, "User Reviews"));
    for (idx, rev) in reviews_for_media(media.id).into_iter().enumerate() {
        const REV_KEYS: [&str; 4] = ["rev-0", "rev-1", "rev-2", "rev-3"];
        let key = REV_KEYS.get(idx).copied().unwrap_or("rev-0");
        let expanded = s.ui.open_review_idx == Some(idx);
        let title = format!("@{} — {}", rev.author, rev.summary);
        let body = if expanded {
            col()
                .w_full()
                .gap(sp.s2)
                .child(
                    row()
                        .gap(sp.s2)
                        .center_y()
                        .flex_wrap()
                        .child(badge(
                            skin,
                            ctx,
                            &format_score(rev.score, s.core.settings.score_format),
                            BadgeTone::Positive,
                        ))
                        .child(badge(
                            skin,
                            ctx,
                            &format!("{} Helpful", rev.helpful_count),
                            BadgeTone::Neutral,
                        ))
                        .child(if rev.has_spoiler {
                            badge(skin, ctx, "Contains Spoilers", BadgeTone::Warning)
                        } else {
                            el()
                        }),
                )
                .child(
                    text(&rev.body)
                        .wrap()
                        .font(t.body_md.to_text_style())
                        .color(c.text_primary),
                )
        } else {
            el()
        };
        reviews_col = reviews_col.child(review_accordion(
            skin,
            ctx,
            key,
            &title,
            expanded,
            body,
            move |st: &mut AppHostState, _tx: &mut Tx| {
                st.ui.open_review_idx = if st.ui.open_review_idx == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            },
        ));
    }

    col()
        .w_full()
        .gap(sp.s4)
        .child(bento_grid(
            skin,
            bp,
            vec![
                (BentoSpan::Half, status_card),
                (BentoSpan::Half, score_card),
            ],
        ))
        .child(reviews_col)
}

