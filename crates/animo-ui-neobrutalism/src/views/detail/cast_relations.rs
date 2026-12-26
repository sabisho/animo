//! Media Detail Cast & Staff and Relations tabs.

use animo_core::fixtures::{
    cast_for_media, relations_for_media, staff_for_media,
};
use animo_core::helpers::{
    format_label_readable, preferred_title,
};
use animo_core::{
    AppAction, Media, Route,
};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, CardConfig, ElevationTier, PressConfig, ShadowPolarity, Skin, ThemeContext, adaptive_grid, badge, card, pressable_surface_native, tonal_hover_surface,
};
use rune::{El, Tx, col, el, row, text};

use super::detail_fetch_state_card;
use crate::components::cast_pair_card;
use crate::shell::AppHostState;
use crate::theme::{
    canvas_section_heading, content_grid_width_dp,
};

pub(super) fn build_cast_tab(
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
                .child(canvas_section_heading(skin, "Characters & Voice Cast"))
                .child(adaptive_grid(skin, avail_w, 380.0, 14.0, cast_cards));
        }
        if !staff_cards.is_empty() {
            out = out
                .child(canvas_section_heading(skin, "Production Staff"))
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
        .child(canvas_section_heading(skin, "Characters & Voice Cast"))
        .child(adaptive_grid(skin, avail_w, 380.0, 14.0, cast_cards))
        .child(canvas_section_heading(skin, "Production Staff"))
        .child(adaptive_grid(skin, avail_w, 220.0, 14.0, staff_cards))
}

pub(super) fn build_relations_tab(s: &AppHostState, media: &Media, skin: &dyn Skin, ctx: ThemeContext) -> El {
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

