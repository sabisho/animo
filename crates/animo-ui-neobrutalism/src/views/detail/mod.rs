//! Media Detail dossier (`detail:{id}`): Title-First hero, sub-tabs, cast/staff, relations,

mod cast_relations;
mod overview;
mod reviews_stats;
mod tracker;

use animo_core::helpers::{
    format_airing_readable, format_compact_count, format_label_readable, parse_rich_synopsis,
    preferred_title, secondary_titles,
};
use animo_core::{AppAction, DetailTab, MediaStatus, MediaType, Overlay, Route};
use neo_brutalism_rune::{
    BadgeTone, BentoSpan, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier,
    PressConfig, ShadowPolarity, Skin, ThemeContext, apply_inset_border_sides, badge, bento_grid,
    button, card, empty_state, pressable_surface_native, tabs, tabs_scrollable,
};
use rune::{El, Span, Tx, col, el, row, text};

use crate::components::poster_card::framed_poster_artwork;
use crate::theme::{canvas_subtitle, content_grid_width_dp};

use crate::shell::AppHostState;

pub(super) fn readable_source(src: &str) -> &str {
    match src {
        "ORIGINAL" => "Original",
        "MANGA" => "Manga",
        "LIGHT_NOVEL" => "Light Novel",
        "VISUAL_NOVEL" => "Visual Novel",
        "VIDEO_GAME" => "Video Game",
        other => other,
    }
}

pub(super) fn detail_metric_strip(
    skin: &dyn Skin,
    ctx: ThemeContext,
    width_dp: Option<f32>,
    score_label: &str,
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
        .child(cell(score_label, score_val))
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


pub(super) use crate::components::FactAction;

pub(super) fn detail_kv_row(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: &str,
    label: &str,
    value: &str,
    show_divider: bool,
    on_click: Option<FactAction>,
) -> El {
    crate::components::kv_row(
        skin,
        ctx,
        Some(key),
        label,
        value,
        34.0,
        show_divider,
        on_click,
    )
}

pub(super) fn detail_fetch_state_card(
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
    let (score_label, score_val) = if let Some(ms) = s
        .core
        .detail_cache
        .get(&media.id)
        .map(|d| d.mean_score)
        .filter(|&v| v > 0)
    {
        ("Mean Score", format!("{ms}%"))
    } else if media.average_score > 0 {
        ("Avg Score", format!("{}%", media.average_score))
    } else {
        ("Mean Score", "—".to_owned())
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
                score_label,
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
                score_label,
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
        title_block = title_block.child(canvas_subtitle(skin, alt_subtitle));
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
        .child(tracker::build_tracker_section(s, media, skin, ctx, bp));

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
        DetailTab::Overview => overview::build_overview_tab(s, media, skin, ctx, bp),
        DetailTab::CharactersStaff => cast_relations::build_cast_tab(s, media, skin, ctx, bp),
        DetailTab::Relations => cast_relations::build_relations_tab(s, media, skin, ctx),
        DetailTab::ReviewsStats => reviews_stats::build_reviews_stats_tab(s, media, skin, ctx, bp),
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
