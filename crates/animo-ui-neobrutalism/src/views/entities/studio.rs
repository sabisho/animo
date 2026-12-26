//! Studio dossier & paginated catalog view (`studio:{id}`).

use animo_core::helpers::format_compact_count;
use animo_core::{AppAction, Media, STUDIO_PER_PAGE, StudioSort, paginate_slice};
use neo_brutalism_rune::{
    BadgeTone, BentoSpan, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier, Skin, ThemeContext, badge, bento_grid, button, card, empty_state, media_frame, switch, tabs, tabs_scrollable,
};
use rune::{El, Shape, Tx, col, el, row, text};

use super::{
    entity_hero_metrics, entity_initials,
};
use crate::components::{
    PosterCardMode, pager_footer, poster_card_sized_with_cover, poster_grid,
    responsive_poster_grid_metrics,
};
use crate::shell::AppHostState;
use crate::theme::content_grid_width_dp;

fn studio_emblem_tile(skin: &dyn Skin, name: &str, is_animation_studio: bool) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let bg = if is_animation_studio {
        c.accent_primary
    } else {
        c.accent_secondary
    };
    let fg = c.text_on_accent;
    let code = entity_initials(name);
    let motif = Shape::new()
        .stroke(vec![[0.0, 25.0], [100.0, 25.0]], 2.0, fg.alpha(0.16))
        .stroke(vec![[0.0, 75.0], [100.0, 75.0]], 2.0, fg.alpha(0.16))
        .stroke(vec![[25.0, 0.0], [25.0, 100.0]], 2.0, fg.alpha(0.16))
        .stroke(vec![[75.0, 0.0], [75.0, 100.0]], 2.0, fg.alpha(0.16))
        .view_box(100.0, 100.0);
    el().w_full()
        .h_full()
        .fill(bg)
        .child(el().absolute(0.0, 0.0).w_full().h_full().shape(motif))
        .child(
            col()
                .w_full()
                .h_full()
                .center()
                .gap(4.0)
                .child(text(&code).font(t.heading_1.to_text_style()).color(fg))
                .child(
                    text(if is_animation_studio {
                        "STUDIO"
                    } else {
                        "IMPRINT"
                    })
                    .font(t.label_sm.to_text_style())
                    .color(fg.alpha(0.75)),
                ),
        )
}

fn studio_metric_strip(
    skin: &dyn Skin,
    ctx: ThemeContext,
    width_dp: Option<f32>,
    favs: i32,
    total_titles: u32,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let cell = |eyebrow: &str, value: String| {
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
        .child(cell("Favourites", format_compact_count(favs)))
        .child(el().w(b.hairline).fill(c.border_subtle))
        .child(cell("Titles", total_titles.to_string()));
    let inner = match width_dp {
        Some(w) => inner.w(w),
        None => inner.w_full(),
    };
    let card_el = card(skin, ctx, CardConfig::default_card(skin).padding(0.0), inner);
    match width_dp {
        Some(w) => el().w(w).child(card_el),
        None => el().w_full().child(card_el.w_full()),
    }
}

/// Groups a page's studio works by `season_year` descending (`None` last as `"TBA / Unlisted"`).
fn group_media_by_year<'a>(items: Vec<&'a Media>) -> Vec<(Option<i32>, Vec<&'a Media>)> {
    let mut by_year: std::collections::BTreeMap<std::cmp::Reverse<i32>, Vec<&'a Media>> =
        std::collections::BTreeMap::new();
    let mut tba: Vec<&'a Media> = Vec::new();
    for m in items {
        if let Some(yr) = m.season_year {
            by_year.entry(std::cmp::Reverse(yr)).or_default().push(m);
        } else {
            tba.push(m);
        }
    }
    let mut groups: Vec<(Option<i32>, Vec<&'a Media>)> = by_year
        .into_iter()
        .map(|(std::cmp::Reverse(yr), list)| (Some(yr), list))
        .collect();
    if !tba.is_empty() {
        groups.push((None, tba));
    }
    groups
}

#[allow(clippy::too_many_arguments)]
fn render_year_grouped_catalog(
    s: &AppHostState,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
    avail_w: f32,
    items: Vec<&Media>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let is_compact = bp == Breakpoint::Compact;
    let card_pad = if is_compact { sp.s2 } else { sp.s3 };
    let (cols, _col_w, gap, art_h) =
        responsive_poster_grid_metrics(avail_w, bp, ctx.viewport_size.1, card_pad);

    let mut sections = col().w_full().gap(sp.s5);
    for (yr_opt, list) in group_media_by_year(items) {
        let yr_heading = yr_opt.map_or_else(|| "TBA / Unlisted".to_owned(), |y| y.to_string());
        let count = list.len();
        let count_lbl = if count == 1 {
            "1 Title".to_owned()
        } else {
            format!("{count} Titles")
        };
        let header = row()
            .w_full()
            .min_w(0.0)
            .gap(sp.s3)
            .center_y()
            .child(
                text(&yr_heading)
                    .single_line()
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
            .child(el().grow(1.0).min_w(16.0).h(b.standard).fill(c.border_strong))
            .child(badge(skin, ctx, &count_lbl, BadgeTone::Neutral));
        let cards: Vec<El> = list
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
        sections = sections.child(
            col()
                .w_full()
                .gap(sp.s3)
                .child(header)
                .child(poster_grid(cols, gap, cards)),
        );
    }
    sections
}

pub fn studio_view(
    s: &AppHostState,
    id: i32,
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let cache_key = s.core.studio_cache_key(id, s.core.studio_page);

    let (
        name,
        is_animation_studio,
        favourites,
        is_favourite,
        site_url,
        extra_badges,
        catalog_items,
        page_info,
        is_live,
    ) = if let Some(live) = s.core.studio_cache.get(&cache_key) {
        (
            live.name.clone(),
            live.is_animation_studio,
            live.favourites,
            live.is_favourite,
            live.site_url.clone(),
            Vec::new(),
            live.media.iter().collect::<Vec<&Media>>(),
            live.page_info,
            true,
        )
    } else if s.core.studio_loading_key.as_deref() == Some(cache_key.as_str()) {
        return card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s5),
            col()
                .w_full()
                .items_center()
                .gap(sp.s2)
                .child(
                    text("Loading studio catalog from AniList…")
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text("Fetching studio details and paginated releases by year.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        );
    } else if let Some((err_id, msg)) = &s.core.studio_error
        && *err_id == id
    {
        let page = s.core.studio_page;
        return empty_state(
            skin,
            ctx,
            "studio-retry-btn",
            "!",
            "Could not load studio from AniList",
            msg,
            "Retry",
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::FetchStudioDetail { id, page }, tx);
            },
        );
    } else if let Some(studio) = s.core.find_studio(id) {
        let (items, info) = paginate_slice(
            s.core.media_for_studio(&studio.name),
            s.core.studio_page,
            STUDIO_PER_PAGE,
        );
        (
            studio.name.clone(),
            studio.is_animation_studio,
            studio.favourites,
            studio.is_favourite,
            None,
            vec![format!("Est. {}", studio.founded), studio.city.clone()],
            items,
            info,
            false,
        )
    } else {
        return if s.core.settings.offline_read_only || !s.core.host_online {
            empty_state(
                skin,
                ctx,
                "studio-offline-back",
                "·",
                "Offline mode",
                "Reconnect to load this studio's AniList catalog.",
                "Go Back",
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::GoBack, tx);
                },
            )
        } else {
            let page = s.core.studio_page;
            empty_state(
                skin,
                ctx,
                "studio-load-btn",
                "?",
                "Studio not loaded yet",
                "Fetch this studio's AniList info and catalog.",
                "Load from AniList",
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::FetchStudioDetail { id, page }, tx);
                },
            )
        };
    };

    let (emblem_w, stacked_hero) = entity_hero_metrics(skin, bp, avail_w);
    let emblem_h = emblem_w.clamp(160.0, 260.0);
    let emblem_w_eff = emblem_h;
    let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
    let frame_el = el().w(emblem_w_eff).child(media_frame(
        skin,
        ctx,
        emblem_w_eff,
        emblem_h,
        studio_emblem_tile(skin, &name, is_animation_studio),
    ));
    let fav_btn = button(
        skin,
        ctx,
        ButtonConfig::new(
            "studio-fav-btn",
            if is_favourite {
                "Favourited"
            } else {
                "Favourite"
            },
        )
        .variant(if is_favourite {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .full_width(true),
        move |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::ToggleFavouriteStudio { id }, tx);
        },
    );
    let site_btn = site_url.map(|url| {
        button(
            skin,
            ctx,
            ButtonConfig::new("studio-site-btn", "AniList Page ↗")
                .variant(ButtonVariant::Secondary)
                .full_width(true),
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::OpenExternalUrl(url.clone()), tx);
            },
        )
    });

    let left = if stacked_hero {
        let mut l = col()
            .w_full()
            .gap(sp.s3)
            .child(col().w_full().items_center().child(frame_el))
            .child(studio_metric_strip(
                skin,
                ctx,
                Some((avail_w - gutter).max(160.0)),
                favourites,
                page_info.total,
            ))
            .child(fav_btn);
        if let Some(sb) = site_btn {
            l = l.child(sb);
        }
        l
    } else {
        let mut l = col()
            .w_full()
            .gap(sp.s3)
            .child(frame_el.self_start())
            .child(studio_metric_strip(
                skin,
                ctx,
                Some(emblem_w_eff),
                favourites,
                page_info.total,
            ))
            .child(el().w(emblem_w_eff).child(fav_btn));
        if let Some(sb) = site_btn {
            l = l.child(el().w(emblem_w_eff).child(sb));
        }
        l
    };

    let mut badges_row = row().gap(sp.s2).flex_wrap().child(badge(
        skin,
        ctx,
        if is_animation_studio {
            "Animation Studio"
        } else {
            "Imprint"
        },
        BadgeTone::Secondary,
    ));
    for extra in &extra_badges {
        badges_row = badges_row.child(badge(skin, ctx, extra, BadgeTone::Neutral));
    }

    let sort_labels: [&str; 3] = [
        StudioSort::Newest.label(),
        StudioSort::Popularity.label(),
        StudioSort::Score.label(),
    ];
    let sort_idx = StudioSort::ALL
        .iter()
        .position(|&x| x == s.core.studio_sort)
        .unwrap_or(0);
    let sort_tabs = if avail_w < 260.0 {
        tabs_scrollable(
            skin,
            ctx,
            "studio-sort-tabs",
            &sort_labels,
            sort_idx,
            |st: &mut AppHostState, idx, tx| {
                if let Some(&sort) = StudioSort::ALL.get(idx) {
                    st.dispatch_action(AppAction::SetStudioSort(sort), tx);
                }
            },
        )
    } else {
        tabs(
            skin,
            ctx,
            "studio-sort-tabs",
            &sort_labels,
            sort_idx,
            |st: &mut AppHostState, idx, tx| {
                if let Some(&sort) = StudioSort::ALL.get(idx) {
                    st.dispatch_action(AppAction::SetStudioSort(sort), tx);
                }
            },
        )
    };

    let mut controls_body = col()
        .w_full()
        .gap(sp.s3)
        .child(
            text(t.label_sm.format_text("Catalog Controls"))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(
            row()
                .w_full()
                .gap(sp.s3)
                .center_y()
                .justify_between()
                .flex_wrap()
                .child(sort_tabs)
                .child(if is_live {
                    switch(
                        skin,
                        ctx,
                        "studio-main-only-sw",
                        "Main Studio Only",
                        s.core.studio_main_only,
                        false,
                        |st: &mut AppHostState, tx| {
                            st.dispatch_action(AppAction::ToggleStudioMainOnly, tx);
                        },
                    )
                } else {
                    el()
                }),
        );
    if is_live {
        controls_body = controls_body.child(
            text("AniList's public Studio API provides title credits, favourites, and official links (no studio bio or image logo). Works are grouped by release year.")
                .wrap()
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        );
    }

    let right = col()
        .w_full()
        .gap(sp.s4)
        .child(
            col()
                .w_full()
                .gap(sp.s2)
                .child(
                    text(&name)
                        .wrap()
                        .font(t.heading_1.to_text_style())
                        .color(c.text_primary),
                )
                .child(el().pt(sp.s1).child(badges_row)),
        )
        .child(card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            controls_body,
        ));

    let hero = if stacked_hero {
        col().w_full().gap(sp.s4).child(left).child(right)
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
                    left,
                ),
                (
                    BentoSpan::Custom {
                        expanded: 9,
                        medium: 4,
                        compact: 1,
                    },
                    right,
                ),
            ],
        )
    };

    let catalog_section = if catalog_items.is_empty() {
        empty_state(
            skin,
            ctx,
            "studio-empty-all",
            "·",
            "No titles found",
            if is_live && s.core.studio_main_only {
                "Try turning off Main Studio Only to include supporting credits."
            } else {
                "No productions were returned for this page."
            },
            if is_live && s.core.studio_main_only {
                "Show All Credits"
            } else {
                "Go Back"
            },
            |st: &mut AppHostState, tx| {
                if st.core.studio_main_only {
                    st.dispatch_action(AppAction::ToggleStudioMainOnly, tx);
                } else {
                    st.dispatch_action(AppAction::GoBack, tx);
                }
            },
        )
    } else {
        let mut sorted_items = catalog_items;
        match s.core.studio_sort {
            StudioSort::Newest => {
                sorted_items.sort_by_key(|a| std::cmp::Reverse(a.season_year.unwrap_or(0)));
                render_year_grouped_catalog(s, skin, ctx, bp, avail_w, sorted_items)
            }
            StudioSort::Popularity | StudioSort::Score => {
                if s.core.studio_sort == StudioSort::Popularity {
                    sorted_items.sort_by_key(|a| std::cmp::Reverse(a.popularity));
                } else {
                    sorted_items.sort_by_key(|a| std::cmp::Reverse(a.average_score));
                }
                let card_pad = if bp == Breakpoint::Compact {
                    sp.s2
                } else {
                    sp.s3
                };
                let (cols, _col_w, gap, art_h) =
                    responsive_poster_grid_metrics(avail_w, bp, ctx.viewport_size.1, card_pad);
                let cards: Vec<El> = sorted_items
                    .into_iter()
                    .map(|m| {
                        let cover = s.ui.cover_images.get(&m.id);
                        poster_card_sized_with_cover(
                            skin,
                            ctx,
                            m,
                            s.core.settings.title_lang,
                            PosterCardMode::Browse,
                            art_h,
                            card_pad,
                            cover,
                        )
                    })
                    .collect();
                poster_grid(cols, gap, cards)
            }
        }
    };

    let pager = pager_footer(
        skin,
        ctx,
        bp,
        avail_w,
        "studio-pager",
        page_info,
        STUDIO_PER_PAGE,
        |st: &mut AppHostState, page, tx| {
            st.dispatch_action(AppAction::SetStudioPage(page), tx);
        },
    );

    col()
        .w_full()
        .gap(sp.s4)
        .child(hero)
        .child(catalog_section)
        .child(pager)
}
