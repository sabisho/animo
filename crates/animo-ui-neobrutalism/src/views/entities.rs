//! Entity dossiers: `Character` (`2B`), `Staff / Voice Actor` (`2C`), and `Studio / Imprint` (`2D`).
//! All three follow the exact Title-First hierarchy (primary name -> native subtitle -> badges below).

use animo_core::helpers::{
    format_compact_count, parse_rich_review, preferred_title,
};
use animo_core::{
    AppAction, Media, Route, STUDIO_PER_PAGE, SimpleDate, StudioSort, paginate_slice,
};
use neo_brutalism_rune::{
    BadgeTone, BentoSpan, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier,
    PressConfig, ShadowPolarity, Skin, ThemeContext, accordion, adaptive_grid,
    apply_inset_border_sides, badge, bento_grid, button, card, empty_state, media_frame,
    pressable_surface_native, switch, tabs, tabs_scrollable, tonal_hover_surface,
};
use rune::{El, Image, Shape, Span, SurfaceFit, Tx, col, el, row, text};

use crate::components::{
    PosterCardMode, cast_pair_card, pager_footer, poster_card_sized_with_cover, poster_grid,
    responsive_poster_grid_metrics,
};
use crate::shell::AppHostState;
use crate::theme::content_grid_width_dp;

fn entity_hero_metrics(skin: &dyn Skin, bp: Breakpoint, avail_w: f32) -> (f32, bool) {
    let gap = skin.dashboard().bento_gap;
    let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
    let stacked = avail_w < 680.0;
    let portrait_w = if stacked {
        (avail_w - gutter * 2.0).clamp(160.0, 260.0)
    } else {
        let track_w = match bp {
            Breakpoint::Expanded => (avail_w - gap * 3.0) * 0.25,
            _ => (avail_w - gap) / 3.0,
        };
        (track_w - gutter).clamp(160.0, 300.0)
    };
    (portrait_w, stacked)
}

fn entity_portrait_tile(
    skin: &dyn Skin,
    accent_idx: u8,
    code: &str,
    portrait: Option<&Image>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    if let Some(img) = portrait
        && img.size().is_some()
    {
        return el()
            .w_full()
            .h_full()
            .fill(c.surface_subtle)
            .child(
                el().absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .pixels_fit(img.pixels(), SurfaceFit::Fill),
            );
    }
    let (bg, fg) = match accent_idx % 4 {
        0 => (c.accent_primary, c.text_on_accent),
        1 => (c.accent_secondary, c.text_on_accent),
        2 => (c.accent_pop, c.text_on_accent),
        _ => (c.surface_subtle, c.text_primary),
    };
    el().w_full()
        .h_full()
        .center()
        .fill(bg)
        .child(text(code).font(t.heading_2.to_text_style()).color(fg))
}

fn entity_initials(name: &str) -> String {
    let letters: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect();
    if letters.is_empty() {
        "?".to_owned()
    } else {
        letters.to_uppercase()
    }
}

fn entity_fav_metric_strip(
    skin: &dyn Skin,
    ctx: ThemeContext,
    width_dp: Option<f32>,
    favs: i32,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let inner = col()
        .py(sp.s3)
        .px(sp.s2)
        .gap(4.0)
        .items_center()
        .child(
            el().min_w(0.0).clip_x().child(
                text(t.label_sm.format_text("Favourites"))
                    .single_line()
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            ),
        )
        .child(
            el().min_w(0.0).clip_x().child(
                text(format_compact_count(favs))
                    .single_line()
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            ),
        );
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

fn entity_kv_row(skin: &dyn Skin, ctx: ThemeContext, label: &str, value: &str, divider: bool) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let inner = if value.chars().count() > 24 {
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
                text(value)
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
            .min_h(32.0)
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
                    text(value)
                        .single_line()
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                ),
            )
    };
    if divider {
        apply_inset_border_sides(
            inner,
            [0.0, 0.0, b.hairline, 0.0],
            c.border_subtle,
            ctx.scale_factor,
        )
    } else {
        inner
    }
}

fn format_birthday_opt(b: Option<SimpleDate>) -> String {
    match b {
        Some(d) if d.year > 0 => format!("{:04}-{:02}-{:02}", d.year, d.month, d.day),
        Some(d) => format!("{:02}-{:02}", d.month, d.day),
        None => "—".to_owned(),
    }
}

fn render_entity_bio(raw: &str, skin: &dyn Skin) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let paras = parse_rich_review(raw);
    if paras.is_empty() {
        return text("No biography available on AniList.")
            .font(t.body_sm.to_text_style())
            .color(c.text_muted);
    }
    let mut out = col().w_full().gap(sp.s2);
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
        out = out.child(el_p);
    }
    out
}

pub fn character_view(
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

    if let Some(ch) = s.core.character_cache.get(&id) {
        let (portrait_w, stacked_hero) = entity_hero_metrics(skin, bp, avail_w);
        let portrait_h = (portrait_w * 1.5).clamp(240.0, 420.0);
        let img_key = format!("char_{id}");
        let code = entity_initials(&ch.name);
        let frame_el = el().w(portrait_w).child(media_frame(
            skin,
            ctx,
            portrait_w,
            portrait_h,
            entity_portrait_tile(skin, 0, &code, s.ui.entity_images.get(&img_key)),
        ));
        let fav_btn = button(
            skin,
            ctx,
            ButtonConfig::new(
                "char-fav-btn",
                if ch.is_favourite {
                    "Favourited"
                } else {
                    "Favourite"
                },
            )
            .variant(if ch.is_favourite {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .full_width(true),
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::ToggleFavouriteCharacter { id }, tx);
            },
        );
        let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
        let left = if stacked_hero {
            col()
                .w_full()
                .gap(sp.s3)
                .child(col().w_full().items_center().child(frame_el))
                .child(entity_fav_metric_strip(
                    skin,
                    ctx,
                    Some((avail_w - gutter).max(160.0)),
                    ch.favourites,
                ))
                .child(fav_btn)
        } else {
            col()
                .w_full()
                .gap(sp.s3)
                .child(frame_el.self_start())
                .child(entity_fav_metric_strip(
                    skin,
                    ctx,
                    Some(portrait_w),
                    ch.favourites,
                ))
                .child(el().w(portrait_w).child(fav_btn))
        };

        let mut facts = vec![
            ("Gender", ch.gender.clone().unwrap_or_else(|| "—".to_owned())),
            ("Age", ch.age.clone().unwrap_or_else(|| "—".to_owned())),
            ("Birthday", format_birthday_opt(ch.birthday)),
        ];
        facts.retain(|(_, v)| v != "—");
        let mut facts_col = col().w_full().gap(0.0);
        if !facts.is_empty() {
            for (i, (k, v)) in facts.iter().enumerate() {
                facts_col = facts_col.child(entity_kv_row(skin, ctx, k, v, i + 1 < facts.len()));
            }
        }

        let mut header = col().w_full().gap(sp.s2).child(
            text(&ch.name)
                .wrap()
                .font(t.heading_1.to_text_style())
                .color(c.text_primary),
        );
        if !ch.native_name.is_empty() {
            header = header.child(
                text(&ch.native_name)
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            );
        }

        let mut right = col().w_full().gap(sp.s4).child(header);
        if !facts.is_empty() {
            right = right.child(card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s4),
                col()
                    .w_full()
                    .gap(sp.s2)
                    .child(
                        text(t.label_sm.format_text("Profile"))
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(facts_col),
            ));
        }
        right = right.child(card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s3)
                .child(
                    text(t.label_sm.format_text("Biography"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(render_entity_bio(&ch.description, skin)),
        ));

        let appearance_cards: Vec<El> = ch
            .appearances
            .iter()
            .map(|app| {
                let mid_val = app.media.id;
                let vid_opt = app.va_staff_id;
                cast_pair_card(
                    skin,
                    ctx,
                    &format!("char-app-{mid_val}"),
                    preferred_title(&app.media, s.core.settings.title_lang),
                    &app.role,
                    app.va_name.as_deref(),
                    app.va_language.as_deref(),
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Detail { media_id: mid_val },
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
        let mut out = col().w_full().gap(sp.s4).child(hero);
        if !appearance_cards.is_empty() {
            out = out
                .child(
                    text(t.label_sm.format_text("Appearances & Voice Actors"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(adaptive_grid(skin, avail_w, 380.0, 14.0, appearance_cards));
        }
        return out;
    }

    if s.core.character_loading_id == Some(id) {
        return card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s5),
            col()
                .w_full()
                .items_center()
                .gap(sp.s2)
                .child(
                    text("Loading character from AniList…")
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text("Fetching biography, portrait, appearances, and voice actors.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        );
    }

    if let Some((err_id, msg)) = &s.core.character_error
        && *err_id == id
    {
        return empty_state(
            skin,
            ctx,
            "char-retry-btn",
            "!",
            "Could not load character from AniList",
            msg,
            "Retry",
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::FetchCharacterDetail { id }, tx);
            },
        );
    }

    let Some(ch) = s.core.find_character(id) else {
        return if s.core.settings.offline_read_only || !s.core.host_online {
            empty_state(
                skin,
                ctx,
                "char-offline-back",
                "·",
                "Offline mode",
                "Reconnect to fetch this character's AniList profile.",
                "Go Back",
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::GoBack, tx);
                },
            )
        } else {
            empty_state(
                skin,
                ctx,
                "char-fetch-now",
                "?",
                "Character not loaded yet",
                "Load this character's profile and appearances from AniList.",
                "Load from AniList",
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::FetchCharacterDetail { id }, tx);
                },
            )
        };
    };

    let cid = ch.id;
    let (portrait_w, stacked_hero) = entity_hero_metrics(skin, bp, avail_w);
    let frame_el = el().w(portrait_w).child(media_frame(
        skin,
        ctx,
        portrait_w,
        260.0,
        entity_portrait_tile(skin, ch.accent_idx, &ch.code, None),
    ));
    let fav_btn = button(
        skin,
        ctx,
        ButtonConfig::new(
            "char-fav-btn",
            if ch.is_favourite {
                "Favourited"
            } else {
                "Favourite"
            },
        )
        .variant(if ch.is_favourite {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .full_width(true),
        move |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::ToggleFavouriteCharacter { id: cid }, tx);
        },
    );
    let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
    let left = if stacked_hero {
        col()
            .w_full()
            .gap(sp.s3)
            .child(col().w_full().items_center().child(frame_el))
            .child(entity_fav_metric_strip(
                skin,
                ctx,
                Some((avail_w - gutter).max(160.0)),
                ch.favourites,
            ))
            .child(fav_btn)
    } else {
        col()
            .w_full()
            .gap(sp.s3)
            .child(frame_el.self_start())
            .child(entity_fav_metric_strip(
                skin,
                ctx,
                Some(portrait_w),
                ch.favourites,
            ))
            .child(el().w(portrait_w).child(fav_btn))
    };

    let mut bio_col = col()
        .w_full()
        .gap(sp.s3)
        .child(render_entity_bio(&ch.bio, skin));
    if let Some(spoil) = &ch.spoiler_note {
        bio_col = bio_col.child(accordion(
            skin,
            ctx,
            "char-spoiler-note",
            "Spoiler Note",
            s.ui.char_spoiler_open,
            text(spoil)
                .wrap()
                .font(t.body_md.to_text_style())
                .color(c.text_primary),
            |st: &mut AppHostState, _tx: &mut Tx| {
                st.ui.char_spoiler_open = !st.ui.char_spoiler_open;
            },
        ));
    }

    let right = col()
        .w_full()
        .gap(sp.s3)
        .child(
            text(&ch.name)
                .wrap()
                .font(t.heading_1.to_text_style())
                .color(c.text_primary),
        )
        .child(
            text(&ch.native_name)
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(
            row()
                .gap(sp.s2)
                .flex_wrap()
                .child(badge(skin, ctx, &format!("Age {}", ch.age), BadgeTone::Neutral))
                .child(badge(skin, ctx, &ch.gender, BadgeTone::Neutral))
                .child(badge(skin, ctx, &ch.birthday, BadgeTone::Neutral)),
        )
        .child(card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            bio_col,
        ));

    let appearance_cards: Vec<El> = ch
        .appearances
        .iter()
        .filter_map(|(mid, role, va_opt)| {
            let m = s.core.find_media(*mid)?;
            let va = va_opt.and_then(|vid| s.core.find_staff(vid));
            let mid_val = m.id;
            let vid_opt = va.map(|v| v.id);
            Some(cast_pair_card(
                skin,
                ctx,
                &format!("char-app-{mid_val}"),
                preferred_title(m, s.core.settings.title_lang),
                role,
                va.map(|v| v.name.as_str()),
                va.map(|v| v.language.as_str()),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    let cur_y = st.ui.scroll.offset_y;
                    st.dispatch_action(
                        AppAction::OpenDossier {
                            route: Route::Detail { media_id: mid_val },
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
    col()
        .w_full()
        .gap(sp.s4)
        .child(hero)
        .child(
            text(t.label_sm.format_text("Appearances & Voice Actors"))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(adaptive_grid(skin, avail_w, 380.0, 14.0, appearance_cards))
}

pub fn staff_view(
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

    if let Some(person) = s.core.staff_cache.get(&id) {
        let (portrait_w, stacked_hero) = entity_hero_metrics(skin, bp, avail_w);
        let portrait_h = (portrait_w * 1.5).clamp(240.0, 420.0);
        let img_key = format!("staff_{id}");
        let code = entity_initials(&person.name);
        let frame_el = el().w(portrait_w).child(media_frame(
            skin,
            ctx,
            portrait_w,
            portrait_h,
            entity_portrait_tile(skin, 1, &code, s.ui.entity_images.get(&img_key)),
        ));
        let fav_btn = button(
            skin,
            ctx,
            ButtonConfig::new(
                "staff-fav-btn",
                if person.is_favourite {
                    "Favourited"
                } else {
                    "Favourite"
                },
            )
            .variant(if person.is_favourite {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .full_width(true),
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::ToggleFavouriteStaff { id }, tx);
            },
        );
        let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
        let left = if stacked_hero {
            col()
                .w_full()
                .gap(sp.s3)
                .child(col().w_full().items_center().child(frame_el))
                .child(entity_fav_metric_strip(
                    skin,
                    ctx,
                    Some((avail_w - gutter).max(160.0)),
                    person.favourites,
                ))
                .child(fav_btn)
        } else {
            col()
                .w_full()
                .gap(sp.s3)
                .child(frame_el.self_start())
                .child(entity_fav_metric_strip(
                    skin,
                    ctx,
                    Some(portrait_w),
                    person.favourites,
                ))
                .child(el().w(portrait_w).child(fav_btn))
        };

        let mut badges_row = row().gap(sp.s2).flex_wrap();
        for occ in &person.occupations {
            badges_row = badges_row.child(badge(skin, ctx, occ, BadgeTone::Neutral));
        }

        let years_label = match person.years_active.as_slice() {
            [start, end] if *end > 0 => format!("{start}–{end}"),
            [start, ..] => format!("{start}–present"),
            [] => "—".to_owned(),
        };
        let mut facts = vec![
            ("Language", person.language.clone().unwrap_or_else(|| "—".to_owned())),
            ("Hometown", person.hometown.clone().unwrap_or_else(|| "—".to_owned())),
            ("Birthday", format_birthday_opt(person.birthday)),
            ("Active", years_label),
        ];
        facts.retain(|(_, v)| v != "—");

        let mut subtitle = person.native_name.clone();
        if let Some(lang) = &person.language {
            if !subtitle.is_empty() {
                subtitle.push_str(" · ");
            }
            subtitle.push_str(lang);
        }

        let mut header = col().w_full().gap(sp.s2).child(
            text(&person.name)
                .wrap()
                .font(t.heading_1.to_text_style())
                .color(c.text_primary),
        );
        if !subtitle.is_empty() {
            header = header.child(
                text(subtitle)
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            );
        }
        if !person.occupations.is_empty() {
            header = header.child(el().pt(sp.s1).child(badges_row));
        }

        let mut right = col().w_full().gap(sp.s4).child(header);
        if !facts.is_empty() {
            let mut facts_col = col().w_full().gap(0.0);
            for (i, (k, v)) in facts.iter().enumerate() {
                facts_col = facts_col.child(entity_kv_row(skin, ctx, k, v, i + 1 < facts.len()));
            }
            right = right.child(card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s4),
                col()
                    .w_full()
                    .gap(sp.s2)
                    .child(
                        text(t.label_sm.format_text("Profile"))
                            .font(t.label_sm.to_text_style())
                            .color(c.text_muted),
                    )
                    .child(facts_col),
            ));
        }
        right = right.child(card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s3)
                .child(
                    text(t.label_sm.format_text("Biography"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(render_entity_bio(&person.description, skin)),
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
        let mut out = col().w_full().gap(sp.s4).child(hero);

        if !person.voiced_characters.is_empty() {
            let cards: Vec<El> = person
                .voiced_characters
                .iter()
                .map(|vc| {
                    let cid_v = vc.character_id;
                    let mid_v = vc.media.id;
                    cast_pair_card(
                        skin,
                        ctx,
                        &format!("staff-role-{cid_v}-{mid_v}"),
                        &vc.character_name,
                        &vc.role,
                        Some(preferred_title(&vc.media, s.core.settings.title_lang)),
                        Some("Series"),
                        move |st: &mut AppHostState, tx: &mut Tx| {
                            let cur_y = st.ui.scroll.offset_y;
                            st.dispatch_action(
                                AppAction::OpenDossier {
                                    route: Route::Character { id: cid_v },
                                    current_scroll_y: cur_y,
                                },
                                tx,
                            );
                        },
                        move |st: &mut AppHostState, tx: &mut Tx| {
                            let cur_y = st.ui.scroll.offset_y;
                            st.dispatch_action(
                                AppAction::OpenDossier {
                                    route: Route::Detail { media_id: mid_v },
                                    current_scroll_y: cur_y,
                                },
                                tx,
                            );
                        },
                    )
                })
                .collect();
            out = out
                .child(
                    text(t.label_sm.format_text("Voiced Characters"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(adaptive_grid(skin, avail_w, 380.0, 14.0, cards));
        }

        if !person.production_credits.is_empty() {
            let cards: Vec<El> = person
                .production_credits
                .iter()
                .map(|pc| {
                    let mid_v = pc.media.id;
                    let title = preferred_title(&pc.media, s.core.settings.title_lang);
                    let key = format!("staff-prod-{mid_v}");
                    let mut face = col()
                        .w_full()
                        .gap(2.0)
                        .fill(c.surface_card)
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
                                text(&pc.role)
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
                                .label(title)
                                .tier(ElevationTier::Tier0)
                                .polarity(ShadowPolarity::Neutral),
                            face,
                            move |st: &mut AppHostState, tx: &mut Tx| {
                                let cur_y = st.ui.scroll.offset_y;
                                st.dispatch_action(
                                    AppAction::OpenDossier {
                                        route: Route::Detail { media_id: mid_v },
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
            out = out
                .child(
                    text(t.label_sm.format_text("Production Credits"))
                        .font(t.label_sm.to_text_style())
                        .color(c.text_muted),
                )
                .child(adaptive_grid(skin, avail_w, 260.0, 14.0, cards));
        }
        return out;
    }

    if s.core.staff_loading_id == Some(id) {
        return card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s5),
            col()
                .w_full()
                .items_center()
                .gap(sp.s2)
                .child(
                    text("Loading staff profile from AniList…")
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text("Fetching biography, portrait, voiced roles, and credits.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        );
    }

    if let Some((err_id, msg)) = &s.core.staff_error
        && *err_id == id
    {
        return empty_state(
            skin,
            ctx,
            "staff-retry-btn",
            "!",
            "Could not load staff member from AniList",
            msg,
            "Retry",
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::FetchStaffDetail { id }, tx);
            },
        );
    }

    let Some(person) = s.core.find_staff(id) else {
        return if s.core.settings.offline_read_only || !s.core.host_online {
            empty_state(
                skin,
                ctx,
                "staff-offline-back",
                "·",
                "Offline mode",
                "Reconnect to fetch this staff member's AniList profile.",
                "Go Back",
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::GoBack, tx);
                },
            )
        } else {
            empty_state(
                skin,
                ctx,
                "staff-fetch-now",
                "?",
                "Staff member not loaded yet",
                "Load this person's profile, roles, and credits from AniList.",
                "Load from AniList",
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::FetchStaffDetail { id }, tx);
                },
            )
        };
    };

    let sid = person.id;
    let (portrait_w, stacked_hero) = entity_hero_metrics(skin, bp, avail_w);
    let frame_el = el().w(portrait_w).child(media_frame(
        skin,
        ctx,
        portrait_w,
        260.0,
        entity_portrait_tile(skin, person.accent_idx, &person.code, None),
    ));
    let fav_btn = button(
        skin,
        ctx,
        ButtonConfig::new(
            "staff-fav-btn",
            if person.is_favourite {
                "Favourited"
            } else {
                "Favourite"
            },
        )
        .variant(if person.is_favourite {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .full_width(true),
        move |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::ToggleFavouriteStaff { id: sid }, tx);
        },
    );
    let gutter = neo_brutalism_rune::shadow_gutter_dp(skin, ElevationTier::Tier2);
    let left = if stacked_hero {
        col()
            .w_full()
            .gap(sp.s3)
            .child(col().w_full().items_center().child(frame_el))
            .child(entity_fav_metric_strip(
                skin,
                ctx,
                Some((avail_w - gutter).max(160.0)),
                person.favourites,
            ))
            .child(fav_btn)
    } else {
        col()
            .w_full()
            .gap(sp.s3)
            .child(frame_el.self_start())
            .child(entity_fav_metric_strip(
                skin,
                ctx,
                Some(portrait_w),
                person.favourites,
            ))
            .child(el().w(portrait_w).child(fav_btn))
    };

    let mut badges_row = row().gap(sp.s2).flex_wrap();
    for occ in &person.occupations {
        badges_row = badges_row.child(badge(skin, ctx, occ, BadgeTone::Neutral));
    }

    let right = col()
        .w_full()
        .gap(sp.s3)
        .child(
            text(&person.name)
                .wrap()
                .font(t.heading_1.to_text_style())
                .color(c.text_primary),
        )
        .child(
            text(format!("{} · {}", person.native_name, person.language))
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(badges_row)
        .child(card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s4),
            col()
                .w_full()
                .gap(sp.s2)
                .child(
                    text(&person.bio)
                        .wrap()
                        .font(t.body_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text(format!(
                        "Born {} · {} · Active {}",
                        person.birthday, person.hometown, person.years_active
                    ))
                    .wrap()
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
                ),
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
    let mut out = col().w_full().gap(sp.s4).child(hero);

    if !person.voiced_characters.is_empty() {
        let cards: Vec<El> = person
            .voiced_characters
            .iter()
            .filter_map(|(cid, mid)| {
                let ch = s.core.find_character(*cid)?;
                let m = s.core.find_media(*mid)?;
                let cid_v = ch.id;
                let mid_v = m.id;
                Some(cast_pair_card(
                    skin,
                    ctx,
                    &format!("staff-role-{cid_v}"),
                    &ch.name,
                    "Character",
                    Some(preferred_title(m, s.core.settings.title_lang)),
                    Some("Series"),
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Character { id: cid_v },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    },
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Detail { media_id: mid_v },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    },
                ))
            })
            .collect();
        out = out
            .child(
                text(t.label_sm.format_text("Voiced Characters"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(adaptive_grid(skin, avail_w, 380.0, 14.0, cards));
    }

    if !person.production_credits.is_empty() {
        let cards: Vec<El> = person
            .production_credits
            .iter()
            .filter_map(|(mid, role)| {
                let m = s.core.find_media(*mid)?;
                let mid_v = m.id;
                let title = preferred_title(m, s.core.settings.title_lang);
                let key = format!("staff-prod-{mid_v}");
                let mut face = col()
                    .w_full()
                    .gap(2.0)
                    .fill(c.surface_card)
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
                            text(role)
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
                Some(card(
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
                                    route: Route::Detail { media_id: mid_v },
                                    current_scroll_y: cur_y,
                                },
                                tx,
                            );
                        },
                    ),
                ))
            })
            .collect();
        out = out
            .child(
                text(t.label_sm.format_text("Production Credits"))
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(adaptive_grid(skin, avail_w, 260.0, 14.0, cards));
    }

    out
}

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
            }
            StudioSort::Popularity => {
                sorted_items.sort_by_key(|a| std::cmp::Reverse(a.popularity));
            }
            StudioSort::Score => {
                sorted_items.sort_by_key(|a| std::cmp::Reverse(a.average_score));
            }
        }
        render_year_grouped_catalog(s, skin, ctx, bp, avail_w, sorted_items)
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
