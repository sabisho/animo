//! Screen 2: `Media Detail` (`route_key: "detail:{media_id}"`).
//!
//! Title-First hero -> Synopsis card -> split `PROGRESS | LIST ENTRY` tracker ->
//! `Overview | Characters & Staff | Relations | Reviews & Stats` tabs.

use animo_core::fixtures::{
    cast_for_media, relations_for_media, reviews_for_media, staff_for_media, stats_for_media,
};
use animo_core::helpers::{
    format_airing_readable, format_compact_count, format_label_readable, format_score,
    parse_rich_review, parse_rich_synopsis, preferred_title, secondary_titles, status_text,
    title_case_season, total_of, unit_label,
};
use animo_core::{
    AppAction, DetailTab, FocusSlot, ListStatus, Media, MediaStatus, MediaType, Overlay,
    RECS_PER_PAGE, Route, paginate_slice,
};
use neo_brutalism_rune::{
    BadgeTone, BarDatum, BarOrientation, BarStyle, BentoSpan, Breakpoint, ButtonConfig,
    ButtonVariant, CardConfig, DropdownConfig, ElevationTier, NumericStepperConfig, PressConfig,
    ProgressSegment, ShadowPolarity, Skin, ThemeContext, accordion, adaptive_grid,
    apply_inset_border, apply_inset_border_sides, apply_inset_focus_ring, badge, bar_chart,
    bento_grid, button, card, dropdown_with_highlight, elevated_surface, empty_state,
    numeric_stepper, pressable_surface_native, progress_bar_segmented, progress_bar_solid,
    snap_dp, sparkline, stacked_progress_bar, tabs, tabs_scrollable, tonal_hover_surface,
};
use rune::{Cursor, El, Shape, Span, Tx, col, el, row, text};

use crate::components::cast_pair_card;
use crate::components::poster_card::{
    PosterCardMode, framed_poster_artwork, pager_footer, poster_card_sized_with_cover, poster_grid,
    responsive_poster_grid_metrics,
};
use crate::theme::content_grid_width_dp;

use crate::shell::AppHostState;

const SCORE_PRESETS: [i32; 11] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100];

fn readable_source(src: &str) -> &str {
    match src {
        "ORIGINAL" => "Original",
        "MANGA" => "Manga",
        "LIGHT_NOVEL" => "Light Novel",
        "VISUAL_NOVEL" => "Visual Novel",
        "VIDEO_GAME" => "Video Game",
        other => other,
    }
}

fn detail_metric_strip(
    skin: &dyn Skin,
    ctx: ThemeContext,
    width_dp: Option<f32>,
    score_val: &str,
    popularity_val: &str,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let cell = |eyebrow: &str, value: &str| {
        col()
            .grow(1.0)
            .min_w(0.0)
            .clip_x()
            .py(sp.s3)
            .px(sp.s2)
            .gap(4.0)
            .items_center()
            .child(
                el().min_w(0.0).clip_x().child(
                    text(t.label_sm.format_text(eyebrow))
                        .single_line()
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                ),
            )
            .child(
                el().min_w(0.0).clip_x().child(
                    text(value)
                        .single_line()
                        .font(t.heading_2.to_text_style())
                        .color(c.text_primary),
                ),
            )
    };
    let inner = row()
        .min_w(0.0)
        .items_stretch()
        .child(cell("Mean Score", score_val))
        .child(el().w(b.hairline).fill(c.border_subtle))
        .child(cell("Popularity", popularity_val));
    let inner = match width_dp {
        Some(w) => inner.w(w),
        None => inner.w_full(),
    };
    let card_el = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(0.0),
        inner,
    );
    match width_dp {
        Some(w) => el().w(w).child(card_el),
        None => el().w_full().child(card_el.w_full()),
    }
}

fn format_simple_date_opt(d: Option<animo_core::SimpleDate>) -> String {
    match d {
        Some(dt) => format!("{:04}-{:02}-{:02}", dt.year, dt.month, dt.day),
        None => "—".to_owned(),
    }
}

type FactAction = Box<dyn Fn(&mut AppHostState, &mut Tx)>;

fn detail_kv_row(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &str,
    label: &str,
    value: &str,
    show_divider: bool,
    on_click: Option<FactAction>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let is_long_value = value.chars().count() > 24;
    let inner = if is_long_value {
        col()
            .w_full()
            .min_w(0.0)
            .py(sp.s2)
            .gap(4.0)
            .child(
                text(t.label_sm.format_text(label))
                    .wrap()
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(
                text(if on_click.is_some() {
                    format!("{value} ↗")
                } else {
                    value.to_owned()
                })
                .w_full()
                .min_w(0.0)
                .wrap()
                .font(t.label_md.to_text_style())
                .color(c.text_primary),
            )
    } else {
        row()
            .w_full()
            .min_w(0.0)
            .min_h(34.0)
            .py(sp.s2)
            .gap(sp.s3)
            .center_y()
            .justify_between()
            .child(
                el().min_w(0.0).shrink().clip_x().child(
                    text(t.label_sm.format_text(label))
                        .single_line()
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                ),
            )
            .child(
                el().min_w(0.0).clip_x().child(
                    text(if on_click.is_some() {
                        format!("{value} ↗")
                    } else {
                        value.to_owned()
                    })
                    .single_line()
                    .font(t.label_md.to_text_style())
                    .color(c.text_primary),
                ),
            )
    };
    let content = if let Some(cb) = on_click {
        let mut face = inner.fill(c.surface_card);
        if ctx.allow_hover_lift() {
            face = face.group_fill(tonal_hover_surface(skin));
        }
        pressable_surface_native(
            skin,
            ctx,
            PressConfig::new(key)
                .label(value)
                .tier(ElevationTier::Tier0)
                .polarity(ShadowPolarity::Neutral),
            face,
            move |st: &mut AppHostState, tx: &mut Tx| cb(st, tx),
        )
        .w_full()
        .min_w(0.0)
    } else {
        inner
    };
    if show_divider {
        apply_inset_border_sides(
            content,
            [0.0, 0.0, b.hairline, 0.0],
            c.border_subtle,
            ctx.scale_factor,
        )
    } else {
        content
    }
}

fn detail_fetch_state_card(
    s: &AppHostState,
    media_id: i32,
    skin: &dyn Skin,
    ctx: ThemeContext,
    empty_heading: &str,
    empty_body: &str,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    if s.core.detail_loading_id == Some(media_id) {
        return card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s5),
            col()
                .w_full()
                .items_center()
                .gap(sp.s2)
                .child(
                    text("Loading from AniList…")
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text("Fetching cast, staff, relations, reviews, and stats.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        );
    }
    if let Some((err_id, msg)) = &s.core.detail_error
        && *err_id == media_id
    {
        return empty_state(
            skin,
            ctx,
            "detail-retry-fetch",
            "!",
            "Could not load AniList details",
            msg,
            "Retry",
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::FetchMediaDetail { media_id }, tx);
            },
        );
    }
    if s.core.settings.offline_read_only || !s.core.host_online {
        return card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s5),
            col()
                .w_full()
                .items_center()
                .gap(sp.s2)
                .child(
                    text("Offline mode")
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text("Reconnect to load live AniList data for this title.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        );
    }
    empty_state(
        skin,
        ctx,
        "detail-load-now",
        "·",
        empty_heading,
        empty_body,
        "Load from AniList",
        move |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::FetchMediaDetail { media_id }, tx);
        },
    )
}

fn build_tracker_section(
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
    let score_idx = SCORE_PRESETS
        .iter()
        .position(|&v| (v - entry.score).abs() <= 5)
        .unwrap_or(0);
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

fn build_overview_tab(
    s: &AppHostState,
    media: &Media,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let is_anime = media.media_type == MediaType::Anime;
    let live_detail = s.core.detail_cache.get(&media.id);
    let studio_id = live_detail
        .and_then(|d| d.main_studio_id)
        .or_else(|| s.core.find_studio_by_name(&media.studio).map(|st| st.id));
    let studio_display = live_detail
        .and_then(|d| d.main_studio_name.as_deref())
        .filter(|n| !n.is_empty())
        .unwrap_or(media.studio.as_str())
        .to_owned();
    let mt = media.media_type;

    let count_lbl = if is_anime { "Episodes" } else { "Chapters" };
    let count_val = total_of(media).map_or("?".to_owned(), |v| v.to_string());
    let second_lbl = if is_anime { "Duration" } else { "Volumes" };
    let second_val = if is_anime {
        media.duration.map_or("—".to_owned(), |v| format!("{v} min"))
    } else {
        media.volumes.map_or("—".to_owned(), |v| v.to_string())
    };
    let third_lbl = if is_anime { "Season" } else { "Year" };
    let third_val = match (media.season, media.season_year) {
        (Some(sn), Some(y)) if is_anime => format!("{} {y}", title_case_season(sn)),
        (_, Some(y)) => y.to_string(),
        _ => "—".to_owned(),
    };
    let src_val = readable_source(&media.source).to_owned();
    let src_raw = media.source.clone();
    let country_raw = media.country.clone();

    let b = skin.border_widths();
    let start_str = format_simple_date_opt(live_detail.and_then(|d| d.start_date));
    let end_str = match (live_detail.and_then(|d| d.end_date), media.status) {
        (Some(d), _) => format_simple_date_opt(Some(d)),
        (None, MediaStatus::Releasing) => "Ongoing".to_owned(),
        _ => "—".to_owned(),
    };
    let fav_val = format_compact_count(media.favourites);
    let license_val = if media.is_licensed {
        "Licensed"
    } else {
        "Unlicensed"
    }
    .to_owned();

    type FactRow = (&'static str, &'static str, String, Option<FactAction>);
    let fact_items: Vec<FactRow> = vec![
        ("fact-count", count_lbl, count_val, None),
        ("fact-second", second_lbl, second_val, None),
        ("fact-start", "Start Date", start_str, None),
        ("fact-end", "End Date", end_str, None),
        ("fact-third", third_lbl, third_val, None),
        (
            "fact-source",
            "Source",
            src_val,
            Some(Box::new(move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(
                    AppAction::JumpToBrowseSource {
                        media_type: mt,
                        source: src_raw.clone(),
                    },
                    tx,
                );
            })),
        ),
        (
            "fact-studio",
            if is_anime { "Studio" } else { "Imprint" },
            studio_display,
            studio_id.map(|sid| -> FactAction {
                Box::new(move |st: &mut AppHostState, tx: &mut Tx| {
                    let cur_y = st.ui.scroll.offset_y;
                    st.dispatch_action(
                        AppAction::OpenDossier {
                            route: Route::Studio { id: sid },
                            current_scroll_y: cur_y,
                        },
                        tx,
                    );
                })
            }),
        ),
        (
            "fact-country",
            "Country",
            media.country.clone(),
            (!is_anime).then(|| -> FactAction {
                Box::new(move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(
                        AppAction::JumpToBrowseCountry {
                            media_type: mt,
                            country: country_raw.clone(),
                        },
                        tx,
                    );
                })
            }),
        ),
        ("fact-favs", "Favourites", fav_val, None),
        ("fact-license", "Licensing", license_val, None),
    ];

    // Strictly split evenly between left & right columns (5×2 balanced dossier grid).
    let half = fact_items.len().div_ceil(2);
    let mut left_rows = col().grow(1.0).min_w(0.0);
    let mut right_rows = col().grow(1.0).min_w(0.0);
    let total_items = fact_items.len();
    for (idx, (k, lbl, val, cb)) in fact_items.into_iter().enumerate() {
        let is_left = idx < half;
        let local_idx = if is_left { idx } else { idx - half };
        let col_len = if is_left { half } else { total_items - half };
        let row_el = detail_kv_row(skin, ctx, k, lbl, &val, local_idx + 1 < col_len, cb);
        if is_left {
            left_rows = left_rows.child(row_el);
        } else {
            right_rows = right_rows.child(row_el);
        }
    }

    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let facts_body = if avail_w < 640.0 {
        col().w_full().child(left_rows).child(right_rows)
    } else {
        row()
            .w_full()
            .gap(sp.s5)
            .items_stretch()
            .child(left_rows)
            .child(el().w(b.hairline).fill(c.border_subtle))
            .child(right_rows)
    };

    let facts_grid = col()
        .w_full()
        .gap(sp.s3)
        .child(
            text(t.label_sm.format_text("Details"))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(facts_body);

    let details_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        facts_grid,
    );

    let normal_tags: Vec<_> = media.tags.iter().filter(|tg| !tg.is_spoiler).collect();
    let spoiler_tags: Vec<_> = media.tags.iter().filter(|tg| tg.is_spoiler).collect();
    let mut tags_col = col().w_full().gap(sp.s3).child(
        text(t.label_sm.format_text("Tags"))
            .font(t.label_sm.to_text_style())
            .color(c.text_muted),
    );
    if normal_tags.is_empty() && spoiler_tags.is_empty() {
        tags_col = tags_col.child(
            text("No tags recorded.")
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        );
    } else {
        if !normal_tags.is_empty() {
            let mut r = row().w_full().gap(sp.s2).flex_wrap();
            for tg in normal_tags {
                r = r.child(badge(skin, ctx, &tg.name, BadgeTone::Neutral));
            }
            tags_col = tags_col.child(r);
        }
        if !spoiler_tags.is_empty() {
            let mut sr = row().w_full().gap(sp.s2).flex_wrap();
            for tg in spoiler_tags {
                sr = sr.child(badge(skin, ctx, &tg.name, BadgeTone::Warning));
            }
            tags_col = tags_col.child(accordion(
                skin,
                ctx,
                "detail-spoiler-tags",
                "Spoiler Tags",
                s.ui.spoiler_tags_open,
                sr,
                |st: &mut AppHostState, _tx: &mut Tx| {
                    st.ui.spoiler_tags_open = !st.ui.spoiler_tags_open;
                },
            ));
        }
    }
    let tags_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        tags_col,
    );

    let has_tags = !media.tags.is_empty();
    let facts_row = if has_tags {
        bento_grid(
            skin,
            bp,
            vec![
                (BentoSpan::Half, details_card),
                (BentoSpan::Half, tags_card),
            ],
        )
    } else {
        details_card
    };

    let all_recs: Vec<&Media> = if let Some(d) = live_detail
        && !d.recommendations.is_empty()
    {
        d.recommendations.iter().collect()
    } else if media.id > 1000 {
        Vec::new()
    } else {
        s.core
            .media
            .iter()
            .filter(|m| m.media_type == mt && m.id != media.id)
            .collect()
    };
    let (recs, recs_page_info) =
        paginate_slice(all_recs, s.core.detail_recs_page, RECS_PER_PAGE);
    let is_compact = bp == Breakpoint::Compact;
    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let card_pad = if is_compact { sp.s2 } else { sp.s3 };
    let (cols, _col_w, gap, art_h) =
        responsive_poster_grid_metrics(avail_w, bp, ctx.viewport_size.1, card_pad);
    let rec_cards: Vec<El> = recs
        .into_iter()
        .map(|m| {
            poster_card_sized_with_cover(
                skin,
                ctx,
                m,
                s.core.settings.title_lang,
                PosterCardMode::Browse,
                art_h,
                card_pad,
                s.ui.cover_images.get(&m.id),
            )
        })
        .collect();
    let rec_pager = pager_footer(
        skin,
        ctx,
        bp,
        avail_w,
        "detail-recs-pager",
        recs_page_info,
        RECS_PER_PAGE,
        |st: &mut AppHostState, page, tx| {
            st.dispatch_action(AppAction::SetDetailRecsPage(page), tx);
        },
    );

    let mut out = col().w_full().gap(sp.s4).child(facts_row);
    if !rec_cards.is_empty() {
        out = out
            .child(
                text(t.label_sm.format_text("Recommendations"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(poster_grid(cols, gap, rec_cards))
            .child(rec_pager);
    }
    out
}

/// Overflow-safe Neo-Brutalist accordion header for variable-length review summaries
/// (`neo_brutalism_rune::accordion` omits `.grow(1.0).min_w(0.0).wrap()` and `.gap(...)`,
/// causing long headings to collide with the chevron and clip past the right card border).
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
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let paras = parse_rich_review(raw);
    let mut body = col().w_full().gap(sp.s2);
    for para in paras {
        let mut el_p = text(&para.text)
            .wrap()
            .font(t.body_md.to_text_style())
            .color(c.text_primary);
        if !para.spans.is_empty() {
            let rune_spans: Vec<Span> = para
                .spans
                .into_iter()
                .map(|sp_item| {
                    let mut rs = Span::new(sp_item.start, sp_item.end);
                    if sp_item.bold {
                        rs = rs.bold();
                    }
                    if sp_item.italic {
                        rs = rs.italic();
                    }
                    rs
                })
                .collect();
            el_p = el_p.spans(rune_spans);
        }
        body = body.child(el_p);
    }
    body
}

fn build_cast_tab(
    s: &AppHostState,
    media: &Media,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);

    if let Some(live) = s.core.detail_cache.get(&media.id) {
        let cast_cards: Vec<El> = live
            .cast
            .iter()
            .map(|item| {
                let cid = item.character_id;
                let vid_opt = item.va_staff_id;
                cast_pair_card(
                    skin,
                    ctx,
                    &format!("cast-{cid}"),
                    &item.character_name,
                    &item.role,
                    item.va_name.as_deref(),
                    item.va_language.as_deref(),
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Character { id: cid },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    },
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        if let Some(vid) = vid_opt {
                            let cur_y = st.ui.scroll.offset_y;
                            st.dispatch_action(
                                AppAction::OpenDossier {
                                    route: Route::Staff { id: vid },
                                    current_scroll_y: cur_y,
                                },
                                tx,
                            );
                        }
                    },
                )
            })
            .collect();

        let staff_cards: Vec<El> = live
            .staff
            .iter()
            .map(|item| {
                let sid = item.staff_id;
                let key = format!("staff-credit-{sid}");
                let mut face = col()
                    .w_full()
                    .min_w(0.0)
                    .clip_x()
                    .gap(2.0)
                    .fill(c.surface_card)
                    .child(
                        el().w_full().min_w(0.0).clip_x().child(
                            text(&item.name)
                                .w_full()
                                .min_w(0.0)
                                .wrap()
                                .max_lines(2)
                                .font(t.label_md.to_text_style())
                                .color(c.text_primary),
                        ),
                    )
                    .child(
                        el().w_full().min_w(0.0).clip_x().child(
                            text(&item.role)
                                .w_full()
                                .min_w(0.0)
                                .wrap()
                                .max_lines(2)
                                .font(t.body_sm.to_text_style())
                                .color(c.text_muted),
                        ),
                    );
                if ctx.allow_hover_lift() {
                    face = face.group_fill(tonal_hover_surface(skin));
                }
                card(
                    skin,
                    ctx,
                    CardConfig::default_card(skin).padding(sp.s3),
                    pressable_surface_native(
                        skin,
                        ctx,
                        PressConfig::new(&key)
                            .label(&item.name)
                            .tier(ElevationTier::Tier0)
                            .polarity(ShadowPolarity::Neutral),
                        face,
                        move |st: &mut AppHostState, tx: &mut Tx| {
                            let cur_y = st.ui.scroll.offset_y;
                            st.dispatch_action(
                                AppAction::OpenDossier {
                                    route: Route::Staff { id: sid },
                                    current_scroll_y: cur_y,
                                },
                                tx,
                            );
                        },
                    )
                    .w_full()
                    .min_w(0.0),
                )
            })
            .collect();

        if cast_cards.is_empty() && staff_cards.is_empty() {
            return card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s5),
                text("No cast or staff credits listed on AniList for this title.")
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            );
        }

        let mut out = col().w_full().gap(sp.s4);
        if !cast_cards.is_empty() {
            out = out
                .child(
                    text(t.label_sm.format_text("Characters & Voice Cast"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(adaptive_grid(skin, avail_w, 380.0, 14.0, cast_cards));
        }
        if !staff_cards.is_empty() {
            out = out
                .child(
                    text(t.label_sm.format_text("Production Staff"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(adaptive_grid(skin, avail_w, 220.0, 14.0, staff_cards));
        }
        return out;
    }

    if media.id > 1000 {
        return detail_fetch_state_card(
            s,
            media.id,
            skin,
            ctx,
            "Cast & staff not loaded",
            "Fetch live character and voice-actor credits from AniList.",
        );
    }

    let cast_cards: Vec<El> = cast_for_media(media.id)
        .into_iter()
        .filter_map(|cp| {
            let ch = s.core.find_character(cp.character_id)?;
            let va = cp.va_staff_id.and_then(|vid| s.core.find_staff(vid));
            let cid = ch.id;
            let vid_opt = va.map(|v| v.id);
            Some(cast_pair_card(
                skin,
                ctx,
                &format!("cast-{cid}"),
                &ch.name,
                &cp.role,
                va.map(|v| v.name.as_str()),
                va.map(|v| v.language.as_str()),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    let cur_y = st.ui.scroll.offset_y;
                    st.dispatch_action(
                        AppAction::OpenDossier {
                            route: Route::Character { id: cid },
                            current_scroll_y: cur_y,
                        },
                        tx,
                    );
                },
                move |st: &mut AppHostState, tx: &mut Tx| {
                    if let Some(vid) = vid_opt {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Staff { id: vid },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    }
                },
            ))
        })
        .collect();

    let staff_cards: Vec<El> = staff_for_media(media.id)
        .into_iter()
        .filter_map(|sc| {
            let st_item = s.core.find_staff(sc.staff_id)?;
            let sid = st_item.id;
            let key = format!("staff-credit-{sid}");
            let mut face = col()
                .w_full()
                .min_w(0.0)
                .clip_x()
                .gap(2.0)
                .fill(c.surface_card)
                .child(
                    el().w_full().min_w(0.0).clip_x().child(
                        text(&st_item.name)
                            .single_line()
                            .font(t.label_md.to_text_style())
                            .color(c.text_primary),
                    ),
                )
                .child(
                    el().w_full().min_w(0.0).clip_x().child(
                        text(&sc.role)
                            .single_line()
                            .font(t.body_sm.to_text_style())
                            .color(c.text_muted),
                    ),
                );
            if ctx.allow_hover_lift() {
                face = face.group_fill(tonal_hover_surface(skin));
            }
            Some(card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s3),
                pressable_surface_native(
                    skin,
                    ctx,
                    PressConfig::new(&key)
                        .label(&st_item.name)
                        .tier(ElevationTier::Tier0)
                        .polarity(ShadowPolarity::Neutral),
                    face,
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Staff { id: sid },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    },
                ),
            ))
        })
        .collect();

    col()
        .w_full()
        .gap(sp.s4)
        .child(
            text(t.label_sm.format_text("Characters & Voice Cast"))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(adaptive_grid(skin, avail_w, 380.0, 14.0, cast_cards))
        .child(
            text(t.label_sm.format_text("Production Staff"))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(adaptive_grid(skin, avail_w, 220.0, 14.0, staff_cards))
}

fn build_relations_tab(s: &AppHostState, media: &Media, skin: &dyn Skin, ctx: ThemeContext) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let mut list = col().w_full().gap(sp.s3);

    if let Some(live) = s.core.detail_cache.get(&media.id) {
        if live.relations.is_empty() {
            return card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s5),
                text("No related titles listed on AniList.")
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            );
        }
        for rel in &live.relations {
            let tid = rel.media_id;
            let title = preferred_title(&rel.media, s.core.settings.title_lang);
            let key = format!("rel-row-{tid}");
            let mut face = row()
                .w_full()
                .gap(sp.s3)
                .center_y()
                .justify_between()
                .fill(c.surface_card)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            el().w_full().min_w(0.0).clip_x().child(
                                text(title)
                                    .w_full()
                                    .min_w(0.0)
                                    .wrap()
                                    .max_lines(2)
                                    .font(t.label_md.to_text_style())
                                    .color(c.text_primary),
                            ),
                        )
                        .child(
                            el().w_full().min_w(0.0).clip_x().child(
                                text(format_label_readable(rel.media.format))
                                    .single_line()
                                    .font(t.body_sm.to_text_style())
                                    .color(c.text_muted),
                            ),
                        ),
                )
                .child(badge(skin, ctx, &rel.relation_label, BadgeTone::Neutral));
            if ctx.allow_hover_lift() {
                face = face.group_fill(tonal_hover_surface(skin));
            }
            list = list.child(card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s3),
                pressable_surface_native(
                    skin,
                    ctx,
                    PressConfig::new(&key)
                        .label(title)
                        .tier(ElevationTier::Tier0)
                        .polarity(ShadowPolarity::Neutral),
                    face,
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Detail { media_id: tid },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    },
                )
                .w_full()
                .min_w(0.0),
            ));
        }
        return list;
    }

    if media.id > 1000 {
        return detail_fetch_state_card(
            s,
            media.id,
            skin,
            ctx,
            "Relations not loaded",
            "Fetch prequels, sequels, and adaptations from AniList.",
        );
    }

    for rel in relations_for_media(media.id) {
        if let Some(target) = s.core.find_media(rel.media_id) {
            let tid = target.id;
            let title = preferred_title(target, s.core.settings.title_lang);
            let key = format!("rel-row-{tid}");
            let mut face = row()
                .w_full()
                .gap(sp.s3)
                .center_y()
                .justify_between()
                .fill(c.surface_card)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            el().w_full().min_w(0.0).clip_x().child(
                                text(title)
                                    .w_full()
                                    .min_w(0.0)
                                    .wrap()
                                    .max_lines(2)
                                    .font(t.label_md.to_text_style())
                                    .color(c.text_primary),
                            ),
                        )
                        .child(
                            el().w_full().min_w(0.0).clip_x().child(
                                text(format_label_readable(target.format))
                                    .single_line()
                                    .font(t.body_sm.to_text_style())
                                    .color(c.text_muted),
                            ),
                        ),
                )
                .child(badge(skin, ctx, &rel.relation_label, BadgeTone::Neutral));
            if ctx.allow_hover_lift() {
                face = face.group_fill(tonal_hover_surface(skin));
            }
            list = list.child(card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s3),
                pressable_surface_native(
                    skin,
                    ctx,
                    PressConfig::new(&key)
                        .label(title)
                        .tier(ElevationTier::Tier0)
                        .polarity(ShadowPolarity::Neutral),
                    face,
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Detail { media_id: tid },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    },
                ),
            ));
        }
    }
    list
}

fn build_reviews_stats_tab(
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

        let mut reviews_col = col().w_full().gap(sp.s3).child(
            text(t.label_sm.format_text("User Reviews"))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        );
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
                let body = col()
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
                    .child(render_rich_review_body(&rev.body, skin));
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

    let mut reviews_col = col().w_full().gap(sp.s3).child(
        text(t.label_sm.format_text("User Reviews"))
            .font(t.label_sm.to_text_style())
            .color(c.text_muted),
    );
    for (idx, rev) in reviews_for_media(media.id).into_iter().enumerate() {
        const REV_KEYS: [&str; 4] = ["rev-0", "rev-1", "rev-2", "rev-3"];
        let key = REV_KEYS.get(idx).copied().unwrap_or("rev-0");
        let expanded = s.ui.open_review_idx == Some(idx);
        let title = format!("@{} — {}", rev.author, rev.summary);
        let body = col()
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
            );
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

pub fn detail_view(
    s: &AppHostState,
    media_id: i32,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
) -> El {
    let Some(media) = s.core.find_media(media_id) else {
        return empty_state(
            skin,
            ctx,
            "detail-missing-back",
            "?",
            "Title not found",
            "This entry is not available in the local catalog.",
            "Back to My List",
            |st: &mut AppHostState, tx: &mut Tx| {
                let cur_y = st.ui.scroll.offset_y;
                st.dispatch_action(
                    AppAction::NavigateTopLevel {
                        route: Route::MyList,
                        current_scroll_y: cur_y,
                    },
                    tx,
                );
            },
        );
    };

    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let title = preferred_title(media, s.core.settings.title_lang);
    let fav_label = if media.is_favourite {
        "Favourited"
    } else {
        "Favourite"
    };
    let score_val = if media.average_score > 0 {
        format!("{}%", media.average_score)
    } else {
        "—".to_owned()
    };

    // Drive hero stacking purely from actual container width (`grid_w`).
    let grid_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
    let gap_dp = skin.dashboard().bento_gap;
    let stacked_hero = grid_w < 680.0;
    let rail_col_w = if stacked_hero {
        (grid_w - gutter * 2.0).clamp(160.0, 260.0)
    } else {
        let track_w = match bp {
            Breakpoint::Expanded => (grid_w - gap_dp * 3.0) * 0.25,
            _ => (grid_w - gap_dp) / 3.0,
        };
        (track_w - gutter).clamp(160.0, 324.0)
    };
    let poster_max_h = if ctx.viewport_size.1 <= 620.0 {
        300.0
    } else if stacked_hero {
        360.0
    } else {
        486.0
    };
    let poster_h = (rail_col_w * 1.5).clamp(240.0, poster_max_h);
    let poster_w = (poster_h / 1.5).min(rail_col_w);
    let poster_label = format!("View full artwork for {title}");
    let poster_btn = pressable_surface_native(
        skin,
        ctx,
        PressConfig::new("detail-cover-btn")
            .label(&poster_label)
            .tier(ElevationTier::Tier0)
            .polarity(ShadowPolarity::Neutral),
        framed_poster_artwork(
            skin,
            ctx,
            media,
            poster_w,
            poster_h,
            s.ui.cover_images.get(&media.id),
        ),
        move |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(
                AppAction::OpenOverlay {
                    overlay: Overlay::CoverLightbox { media_id },
                    return_focus: None,
                },
                tx,
            );
        },
    );

    let left_rail = if stacked_hero {
        col()
            .w_full()
            .gap(sp.s3)
            .child(col().w_full().items_center().child(poster_btn))
            .child(detail_metric_strip(
                skin,
                ctx,
                Some((grid_w - gutter).max(160.0)),
                &score_val,
                &format_compact_count(media.popularity),
            ))
            .child(button(
                skin,
                ctx,
                ButtonConfig::new("detail-fav-btn", fav_label)
                    .variant(if media.is_favourite {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .full_width(true),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::ToggleFavouriteMedia { media_id }, tx);
                },
            ))
    } else {
        col()
            .w_full()
            .gap(sp.s3)
            .child(poster_btn.self_start())
            .child(detail_metric_strip(
                skin,
                ctx,
                Some(poster_w),
                &score_val,
                &format_compact_count(media.popularity),
            ))
            .child(
                el().w(poster_w).child(button(
                    skin,
                    ctx,
                    ButtonConfig::new("detail-fav-btn", fav_label)
                        .variant(if media.is_favourite {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .full_width(true),
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        st.dispatch_action(AppAction::ToggleFavouriteMedia { media_id }, tx);
                    },
                )),
            )
    };

    // Title-First header: primary title -> native/romaji subtitle -> metadata badges BELOW.
    let status_tone = match media.status {
        MediaStatus::Releasing => BadgeTone::Positive,
        MediaStatus::NotYetReleased => BadgeTone::Secondary,
        MediaStatus::Hiatus => BadgeTone::Warning,
        MediaStatus::Cancelled => BadgeTone::Negative,
        MediaStatus::Finished => BadgeTone::Neutral,
    };
    let mut badges_row = row()
        .w_full()
        .gap(sp.s2)
        .flex_wrap()
        .child(badge(
            skin,
            ctx,
            if media.media_type == MediaType::Anime {
                "Anime"
            } else {
                "Manga"
            },
            BadgeTone::Neutral,
        ))
        .child(badge(
            skin,
            ctx,
            format_label_readable(media.format),
            BadgeTone::Neutral,
        ))
        .child(badge(
            skin,
            ctx,
            match media.status {
                MediaStatus::Releasing => "Airing",
                MediaStatus::Finished => "Finished",
                MediaStatus::NotYetReleased => "Upcoming",
                MediaStatus::Hiatus => "On Hiatus",
                MediaStatus::Cancelled => "Cancelled",
            },
            status_tone,
        ));
    if let Some(airing) = &media.next_airing {
        badges_row = badges_row.child(badge(
            skin,
            ctx,
            &format_airing_readable(airing.episode, &airing.label),
            BadgeTone::Warning,
        ));
    }

    let alt_subtitle = secondary_titles(media, s.core.settings.title_lang).join(" · ");
    let mut title_block = col().w_full().gap(sp.s2).child(
        text(title)
            .wrap()
            .font(t.heading_1.to_text_style())
            .color(c.text_primary),
    );
    if !alt_subtitle.is_empty() {
        title_block = title_block.child(
            text(alt_subtitle)
                .wrap()
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        );
    }
    let title_block = title_block.child(el().pt(sp.s1).child(badges_row));

    let mt = media.media_type;
    let mut genres_row = row().w_full().gap(sp.s2).flex_wrap();
    for g in &media.genres {
        let g_clone = g.clone();
        let g_key = format!("detail-genre-{g}");
        genres_row = genres_row.child(button(
            skin,
            ctx,
            ButtonConfig::new(&g_key, g).variant(ButtonVariant::Secondary),
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(
                    AppAction::JumpToBrowseGenre {
                        media_type: mt,
                        genre: g_clone.clone(),
                    },
                    tx,
                );
            },
        ));
    }
    let rich_paras = parse_rich_synopsis(&media.synopsis);
    let mut synopsis_body = col().w_full().gap(sp.s2);
    for para in rich_paras {
        let mut el_p = text(&para.text)
            .wrap()
            .font(t.body_md.to_text_style())
            .color(c.text_primary);
        if !para.spans.is_empty() {
            let rune_spans: Vec<Span> = para
                .spans
                .into_iter()
                .map(|sp_item| {
                    let mut rs = Span::new(sp_item.start, sp_item.end);
                    if sp_item.bold {
                        rs = rs.bold();
                    }
                    if sp_item.italic {
                        rs = rs.italic();
                    }
                    rs
                })
                .collect();
            el_p = el_p.spans(rune_spans);
        }
        synopsis_body = synopsis_body.child(el_p);
    }

    let synopsis_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s3)
            .child(
                text(t.label_sm.format_text("Synopsis"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(synopsis_body)
            .child(apply_inset_border_sides(
                el().w_full().pt(sp.s3).child(genres_row),
                [b.hairline, 0.0, 0.0, 0.0],
                c.border_subtle,
                ctx.scale_factor,
            )),
    );

    let right_col = col()
        .w_full()
        .gap(sp.s4)
        .child(title_block)
        .child(synopsis_card)
        .child(build_tracker_section(s, media, skin, ctx, bp));

    let active_tab_idx = match s.core.nav.detail_tab {
        DetailTab::Overview => 0,
        DetailTab::CharactersStaff => 1,
        DetailTab::Relations => 2,
        DetailTab::ReviewsStats => 3,
    };
    let sub_tabs = if grid_w < 460.0 {
        tabs_scrollable(
            skin,
            ctx,
            "detail-sub-tabs",
            &["Overview", "Cast & Staff", "Relations", "Reviews & Stats"],
            active_tab_idx,
            |st: &mut AppHostState, idx, tx| {
                let next = match idx {
                    1 => DetailTab::CharactersStaff,
                    2 => DetailTab::Relations,
                    3 => DetailTab::ReviewsStats,
                    _ => DetailTab::Overview,
                };
                st.dispatch_action(AppAction::SelectDetailTab(next), tx);
            },
        )
    } else {
        tabs(
            skin,
            ctx,
            "detail-sub-tabs",
            &["Overview", "Cast & Staff", "Relations", "Reviews & Stats"],
            active_tab_idx,
            |st: &mut AppHostState, idx, tx| {
                let next = match idx {
                    1 => DetailTab::CharactersStaff,
                    2 => DetailTab::Relations,
                    3 => DetailTab::ReviewsStats,
                    _ => DetailTab::Overview,
                };
                st.dispatch_action(AppAction::SelectDetailTab(next), tx);
            },
        )
    };

    let tab_body = match s.core.nav.detail_tab {
        DetailTab::Overview => build_overview_tab(s, media, skin, ctx, bp),
        DetailTab::CharactersStaff => build_cast_tab(s, media, skin, ctx, bp),
        DetailTab::Relations => build_relations_tab(s, media, skin, ctx),
        DetailTab::ReviewsStats => build_reviews_stats_tab(s, media, skin, ctx, bp),
    };

    let hero = if stacked_hero {
        col().w_full().gap(sp.s4).child(left_rail).child(right_col)
    } else {
        bento_grid(
            skin,
            bp,
            vec![
                (
                    BentoSpan::Custom {
                        expanded: 3,
                        medium: 2,
                        compact: 1,
                    },
                    left_rail,
                ),
                (
                    BentoSpan::Custom {
                        expanded: 9,
                        medium: 4,
                        compact: 1,
                    },
                    right_col,
                ),
            ],
        )
    };

    col()
        .w_full()
        .gap(sp.s4)
        .child(hero)
        .child(sub_tabs)
        .child(tab_body)
}
