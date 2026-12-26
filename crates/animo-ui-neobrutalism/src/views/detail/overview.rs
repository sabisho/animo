//! Media Detail Overview tab (synopsis, facts, genres, tags, recommendations).

use animo_core::helpers::{
    format_compact_count,
    format_simple_date_opt, title_case_season, total_of,
};
use animo_core::{
    AppAction, Media, MediaStatus, MediaType, RECS_PER_PAGE, Route, paginate_slice,
};
use neo_brutalism_rune::{
    BadgeTone, BentoSpan, Breakpoint, CardConfig, Skin, ThemeContext, accordion, badge,
    bento_grid, card,
};
use rune::{El, Tx, col, el, row, text};

use super::{FactAction, detail_kv_row, readable_source};
use crate::components::{
    PosterCardMode, pager_footer,
    poster_card_sized_with_cover, poster_grid, responsive_poster_grid_metrics,
};
use crate::shell::AppHostState;
use crate::theme::{
    canvas_section_heading, content_grid_width_dp,
};

pub(super) fn build_overview_tab(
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
            let sr = if s.ui.spoiler_tags_open {
                let mut sr = row().w_full().gap(sp.s2).flex_wrap();
                for tg in spoiler_tags {
                    sr = sr.child(badge(skin, ctx, &tg.name, BadgeTone::Warning));
                }
                sr
            } else {
                el()
            };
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
            .child(canvas_section_heading(skin, "Recommendations"))
            .child(poster_grid(cols, gap, rec_cards))
            .child(rec_pager);
    }
    out
}
