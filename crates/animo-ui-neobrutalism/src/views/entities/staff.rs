//! Staff / Voice Actor dossier view (`staff:{id}`).

use animo_core::helpers::{format_birthday_opt, preferred_title};
use animo_core::{AppAction, Route};
use neo_brutalism_rune::{
    BadgeTone, BentoSpan, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier,
    PressConfig, ShadowPolarity, Skin, ThemeContext, adaptive_grid, badge, bento_grid, button, card, empty_state, media_frame,
    pressable_surface_native, tonal_hover_surface,
};
use rune::{El, Tx, col, el, row, text};

use super::{
    entity_fav_metric_strip, entity_hero_metrics, entity_initials, entity_kv_row,
    entity_portrait_tile, render_entity_bio,
};
use crate::components::cast_pair_card;
use crate::shell::AppHostState;
use crate::theme::{canvas_section_heading, canvas_subtitle, content_grid_width_dp};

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
            header = header.child(canvas_subtitle(skin, subtitle));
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
                .child(canvas_section_heading(skin, "Voiced Characters"))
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
                .child(canvas_section_heading(skin, "Production Credits"))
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
        .child(canvas_subtitle(
            skin,
            format!("{} · {}", person.native_name, person.language),
        ))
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
            .child(canvas_section_heading(skin, "Voiced Characters"))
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
            .child(canvas_section_heading(skin, "Production Credits"))
            .child(adaptive_grid(skin, avail_w, 260.0, 14.0, cards));
    }

    out
}

