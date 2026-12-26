//! Screen 5: `Stats & Profile` (`route_key: "stats"`).
//!
//! Enforces 80/15/5 restraint: AT MOST 1 `StatCardVariant::AccentHero` per screen.
//! Derives profile identity, score distribution, format mix, and duration math strictly from
//! live `AppState` (zero fabricated trends or fake `"sabisho"` identity when signed out).

use animo_core::helpers::format_score;
use animo_core::{
    AppAction, AuthStatus, FAVS_PER_PAGE, ListStatus, MediaFormat, MediaType, Route, paginate_slice,
};
use neo_brutalism_rune::{
    BarDatum, BarOrientation, BarStyle, BentoSpan, Breakpoint, ButtonConfig, ButtonVariant,
    CardConfig, ProgressSegment, Skin, StatCardConfig, StatCardVariant, ThemeContext, bar_chart,
    bento_grid, button, card, empty_state, progress_bar_solid, stacked_progress_bar, stat_card,
    tabs,
};
use rune::{El, GridTrack, Tx, col, el, row, text};

use crate::components::{
    PosterCardMode, pager_footer, poster_card_sized_with_cover, poster_grid,
    responsive_poster_grid_metrics,
};
use crate::shell::AppHostState;
use crate::theme::content_grid_width_dp;

pub fn stats_view(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let mt = s.core.stats_media_type;
    let is_anime = mt == MediaType::Anime;

    // Single pass over `s.core.media` to compute every KPI, score bucket, format mix, and
    // timeline count with zero intermediate `Vec` allocations.
    let mut tracked_count = 0usize;
    let mut completed = 0usize;
    let mut current = 0usize;
    let mut planning = 0usize;
    let mut paused = 0usize;
    let mut total_units = 0i32;
    let mut total_minutes = 0.0f32;
    let mut score_sum = 0i64;
    let mut scored_count = 0usize;
    let mut buckets = [0usize; 5]; // <70, 70-79, 80-89, 90-99, 100
    let mut fmt_primary = 0usize; // TV / Manga
    let mut fmt_secondary = 0usize; // Movie / Novel
    let mut dated_count = 0usize;
    for m in &s.core.media {
        if m.media_type != mt {
            continue;
        }
        let Some(e) = &m.list_entry else {
            continue;
        };
        tracked_count += 1;
        match e.status {
            ListStatus::Completed => completed += 1,
            ListStatus::Current => current += 1,
            ListStatus::Planning => planning += 1,
            ListStatus::Paused => paused += 1,
            _ => {}
        }
        total_units += e.progress;
        total_minutes += e.progress.max(0) as f32 * m.duration.unwrap_or(24).max(1) as f32;
        if e.score > 0 {
            scored_count += 1;
            score_sum += e.score as i64;
            let idx = if e.score >= 100 {
                4
            } else if e.score >= 90 {
                3
            } else if e.score >= 80 {
                2
            } else if e.score >= 70 {
                1
            } else {
                0
            };
            buckets[idx] += 1;
        }
        if is_anime {
            if matches!(m.format, MediaFormat::Tv | MediaFormat::TvShort) {
                fmt_primary += 1;
            } else if m.format == MediaFormat::Movie {
                fmt_secondary += 1;
            }
        } else if m.format == MediaFormat::Manga {
            fmt_primary += 1;
        } else if m.format == MediaFormat::Novel {
            fmt_secondary += 1;
        }
        if e.started_at.is_some() || e.completed_at.is_some() {
            dated_count += 1;
        }
    }
    let mean_score = if scored_count == 0 {
        0
    } else {
        (score_sum / scored_count as i64) as i32
    };

    let type_tabs = tabs(
        skin,
        ctx,
        "stats-type-tabs",
        &["Anime", "Manga"],
        usize::from(mt == MediaType::Manga),
        |st: &mut AppHostState, idx, tx| {
            let next = if idx == 1 {
                MediaType::Manga
            } else {
                MediaType::Anime
            };
            st.dispatch_action(AppAction::SetStatsMediaType(next), tx);
        },
    );

    let (profile_name, profile_sub) = match &s.core.auth_status {
        AuthStatus::SignedIn { username, .. } => {
            (username.as_str(), "Synced AniList Snapshot")
        }
        _ => ("Local Preview", "Sign in via Settings to sync your real profile"),
    };

    let is_compact = bp == Breakpoint::Compact;
    let kpi_unit_label = if is_compact {
        if is_anime { "Episodes" } else { "Chapters" }
    } else if is_anime {
        "Episodes Logged"
    } else {
        "Chapters Read"
    };
    let kpi_cell = |label: &str, value: String| {
        col()
            .min_w(0.0)
            .clip_x()
            .gap(2.0)
            .child(
                el().min_w(0.0).clip_x().child(
                    text(t.label_sm.format_text(label))
                        .single_line()
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                ),
            )
            .child(
                el().min_w(0.0).clip_x().child(
                    text(value)
                        .single_line()
                        .font(t.heading_1.to_text_style())
                        .color(c.text_primary),
                ),
            )
    };
    let masthead = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s4)
            .child(
                row()
                    .w_full()
                    .gap(sp.s3)
                    .center_y()
                    .justify_between()
                    .flex_wrap()
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                text(profile_name)
                                    .font(t.heading_2.to_text_style())
                                    .color(c.text_primary),
                            )
                            .child(
                                text(profile_sub)
                                    .font(t.body_sm.to_text_style())
                                    .color(c.text_muted),
                            ),
                    )
                    .child(type_tabs),
            )
            .child(
                el().w_full()
                    .grid_columns(&[GridTrack::fr(1.0); 3])
                    .gaps(sp.s3, sp.s2)
                    .child(kpi_cell("Completed", completed.to_string()))
                    .child(kpi_cell(kpi_unit_label, total_units.to_string()))
                    .child(kpi_cell(
                        if is_compact { "Score" } else { "Mean Score" },
                        format_score(mean_score, s.core.settings.score_format),
                    )),
            )
            .child(if tracked_count == 0 {
                text("No entries tracked for this media type yet.")
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted)
            } else {
                stacked_progress_bar(
                    skin,
                    ctx,
                    &[
                        ProgressSegment {
                            label: "Current",
                            value: current as f32,
                            color: c.accent_secondary,
                        },
                        ProgressSegment {
                            label: "Planning",
                            value: planning as f32,
                            color: c.viz_neutral,
                        },
                        ProgressSegment {
                            label: "Completed",
                            value: completed as f32,
                            color: c.status_success,
                        },
                        ProgressSegment {
                            label: "Paused",
                            value: paused as f32,
                            color: c.status_warning,
                        },
                    ],
                    true,
                )
            }),
    );

    // SINGLE AccentHero per screen (enforces 80/15/5 restraint rule).
    let hero_value = if is_anime {
        format!("{:.1}", total_minutes / 1440.0)
    } else {
        total_units.to_string()
    };
    let hero_sub = format!("{tracked_count} tracked · {scored_count} scored");
    let hero_card = stat_card(
        skin,
        ctx,
        StatCardConfig::new(
            if is_anime {
                "Days Watched"
            } else {
                "Chapters Logged"
            },
            &hero_value,
        )
        .unit(if is_anime { "days" } else { "ch" })
        .variant(StatCardVariant::AccentHero)
        .comparison(&hero_sub),
        None,
    );

    let peak = buckets.iter().copied().max().unwrap_or(0);
    let score_labels = ["≤69", "70", "80", "90", "100"];
    let score_bars: Vec<BarDatum<'_>> = buckets
        .iter()
        .enumerate()
        .map(|(i, &val)| BarDatum {
            label: score_labels[i],
            value: val as f32,
            style: if val == peak && peak > 0 {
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
            .child(if scored_count == 0 {
                text("Rate entries to see your score distribution.")
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted)
            } else {
                bar_chart(
                    skin,
                    ctx,
                    "stats-score-chart",
                    &score_bars,
                    204.0,
                    BarOrientation::Vertical,
                    s.ui.stats_score_hover,
                    |st: &mut AppHostState, idx, _tx| st.ui.stats_score_hover = idx,
                )
            }),
    );

    let completion_pct = if tracked_count == 0 {
        0.0
    } else {
        (completed as f32 / tracked_count as f32).clamp(0.0, 1.0)
    };
    let fmt_other = tracked_count.saturating_sub(fmt_primary + fmt_secondary);
    let (fmt_a, fmt_b, fmt_c) = if is_anime {
        (
            ("TV", fmt_primary),
            ("Movie", fmt_secondary),
            ("OVA / ONA / Special", fmt_other),
        )
    } else {
        (
            ("Manga", fmt_primary),
            ("Novel", fmt_secondary),
            ("One-shot", fmt_other),
        )
    };
    let format_segments: Vec<ProgressSegment<'_>> = [fmt_a, fmt_b, fmt_c]
        .into_iter()
        .enumerate()
        .filter(|(_, (_, v))| *v > 0)
        .map(|(i, (lbl, v))| ProgressSegment {
            label: lbl,
            value: v as f32,
            color: match i {
                0 => c.accent_primary,
                1 => c.accent_secondary,
                _ => c.accent_pop,
            },
        })
        .collect();

    let format_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s4)
            .child(
                text(t.label_sm.format_text("Completion Rate"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(progress_bar_solid(
                skin,
                ctx,
                None,
                Some(&format!("{}%", (completion_pct * 100.0).round() as i32)),
                completion_pct,
                22.0,
                c.status_success,
                false,
            ))
            .child(
                text(t.label_sm.format_text("Format Mix"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(if format_segments.is_empty() {
                text("No tracked formats yet.")
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted)
            } else {
                stacked_progress_bar(skin, ctx, &format_segments, true)
            }),
    );

    let heatmap_card = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        if matches!(s.core.auth_status, AuthStatus::SignedIn { .. }) && dated_count > 0 {
            col()
                .w_full()
                .gap(sp.s2)
                .child(
                    text(t.label_sm.format_text("Activity Timeline"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(
                    text(format!(
                        "{dated_count} tracked entries have start or completion dates. Historical daily AniList activity heatmaps require syncing the ActivityHistory feed."
                    ))
                    .wrap()
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
                )
        } else {
            empty_state(
                skin,
                ctx,
                "stats-connect-btn",
                "·",
                "No activity history yet",
                "Sign in and sync your AniList account to view real activity history.",
                "Account Settings",
                |st: &mut AppHostState, tx| {
                    let cur_y = st.ui.scroll.offset_y;
                    st.dispatch_action(
                        AppAction::NavigateTopLevel {
                            route: Route::Settings,
                            current_scroll_y: cur_y,
                        },
                        tx,
                    );
                },
            )
        },
    );

    let mut genre_chips = row().w_full().gap(sp.s2).flex_wrap();
    for g in s.core.available_genres(mt).into_iter().take(6) {
        let key = format!("stats-genre-{g}");
        let g_clone = g.clone();
        genre_chips = genre_chips.child(button(
            skin,
            ctx,
            ButtonConfig::new(&key, &g).variant(ButtonVariant::Secondary),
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

    let mut studio_chips = row().w_full().gap(sp.s2).flex_wrap();
    for st_item in &s.core.studios {
        let sid = st_item.id;
        let key = format!("stats-studio-{sid}");
        studio_chips = studio_chips.child(button(
            skin,
            ctx,
            ButtonConfig::new(&key, &st_item.name).variant(if st_item.is_favourite {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            }),
            move |st: &mut AppHostState, tx: &mut Tx| {
                let cur_y = st.ui.scroll.offset_y;
                st.dispatch_action(
                    AppAction::OpenDossier {
                        route: Route::Studio { id: sid },
                        current_scroll_y: cur_y,
                    },
                    tx,
                );
            },
        ));
    }

    let taste_row = bento_grid(
        skin,
        bp,
        vec![
            (
                BentoSpan::Half,
                card(
                    skin,
                    ctx,
                    CardConfig::default_card(skin).padding(sp.s4),
                    col()
                        .w_full()
                        .gap(sp.s3)
                        .child(
                            text(t.label_sm.format_text("Top Genres"))
                                .font(t.label_sm.to_text_style())
                                .color(c.text_muted),
                        )
                        .child(genre_chips),
                ),
            ),
            (
                BentoSpan::Half,
                card(
                    skin,
                    ctx,
                    CardConfig::default_card(skin).padding(sp.s4),
                    col()
                        .w_full()
                        .gap(sp.s3)
                        .child(
                            text(t.label_sm.format_text("Studios & Imprints"))
                                .font(t.label_sm.to_text_style())
                                .color(c.text_muted),
                        )
                        .child(studio_chips),
                ),
            ),
        ],
    );

    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let card_pad = if is_compact { sp.s2 } else { sp.s3 };
    let (cols, _col_w, gap, art_h) =
        responsive_poster_grid_metrics(avail_w, bp, ctx.viewport_size.1, card_pad);
    let all_favs: Vec<_> = s.core.media.iter().filter(|m| m.is_favourite).collect();
    let (fav_items, fav_page_info) =
        paginate_slice(all_favs, s.core.stats_favs_page, FAVS_PER_PAGE);
    let favs: Vec<El> = fav_items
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
    let fav_pager = pager_footer(
        skin,
        ctx,
        bp,
        avail_w,
        "stats-favs-pager",
        fav_page_info,
        FAVS_PER_PAGE,
        |st: &mut AppHostState, page, tx| {
            st.dispatch_action(AppAction::SetStatsFavsPage(page), tx);
        },
    );

    col()
        .w_full()
        .gap(sp.s4)
        .child(bento_grid(
            skin,
            bp,
            vec![
                (BentoSpan::TwoThirds, masthead),
                (BentoSpan::Third, hero_card),
            ],
        ))
        .child(bento_grid(
            skin,
            bp,
            vec![
                (BentoSpan::TwoThirds, score_card),
                (BentoSpan::Third, format_card),
            ],
        ))
        .child(heatmap_card)
        .child(taste_row)
        .child(
            text(t.label_sm.format_text("Favourites"))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(poster_grid(cols, gap, favs))
        .child(fav_pager)
}
