//! Character dossier view (`character:{id}`).

use animo_core::helpers::{format_birthday_opt, preferred_title};
use animo_core::{AppAction, Route};
use neo_brutalism_rune::{
    BadgeTone, BentoSpan, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier, Skin, ThemeContext, accordion, adaptive_grid, badge, bento_grid, button, card, empty_state, media_frame,
};
use rune::{El, Tx, col, el, row, text};

use super::{
    entity_fav_metric_strip, entity_hero_metrics, entity_initials, entity_kv_row,
    entity_portrait_tile, render_entity_bio,
};
use crate::components::cast_pair_card;
use crate::shell::AppHostState;
use crate::theme::{canvas_section_heading, canvas_subtitle, content_grid_width_dp};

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
            header = header.child(canvas_subtitle(skin, &ch.native_name));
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
                .child(canvas_section_heading(skin, "Appearances & Voice Actors"))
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
        .child(canvas_subtitle(skin, &ch.native_name))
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
        .child(canvas_section_heading(skin, "Appearances & Voice Actors"))
        .child(adaptive_grid(skin, avail_w, 380.0, 14.0, appearance_cards))
}

