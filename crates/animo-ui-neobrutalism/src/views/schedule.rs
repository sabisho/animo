//! Screen 4: `Airing Schedule` (`route_key: "schedule"`).
//!
//! Weekday tabs respecting `settings.week_starts_sunday`, `My List Only` switch, and clickable
//! slot cards (whole card opens `detail:{id}`, zero redundant `OPEN` button) with quick `+1 EP`.

use animo_core::helpers::preferred_title;
use animo_core::{AppAction, Route, WeekdayKey};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier, PressConfig,
    ShadowPolarity, Skin, ThemeContext, adaptive_grid, badge, button, card, empty_state,
    pressable_surface_native, switch, tabs, tabs_scrollable, tonal_hover_surface,
};
use rune::{El, Tx, col, el, row, text};

use crate::shell::AppHostState;
use crate::theme::content_grid_width_dp;

pub fn schedule_view(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let order = if s.core.settings.week_starts_sunday {
        WeekdayKey::SUN_FIRST
    } else {
        WeekdayKey::MON_FIRST
    };
    let day_labels: [&str; 7] = [
        order[0].label(),
        order[1].label(),
        order[2].label(),
        order[3].label(),
        order[4].label(),
        order[5].label(),
        order[6].label(),
    ];
    let active_idx = order
        .iter()
        .position(|&d| d == s.core.schedule_day)
        .unwrap_or(0);

    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let day_tabs = if avail_w < 540.0 {
        tabs_scrollable(
            skin,
            ctx,
            "schedule-day-tabs",
            &day_labels,
            active_idx,
            move |st: &mut AppHostState, idx, tx| {
                let ord = if st.core.settings.week_starts_sunday {
                    WeekdayKey::SUN_FIRST
                } else {
                    WeekdayKey::MON_FIRST
                };
                if let Some(&day) = ord.get(idx) {
                    st.dispatch_action(AppAction::SetScheduleDay(day), tx);
                }
            },
        )
    } else {
        tabs(
            skin,
            ctx,
            "schedule-day-tabs",
            &day_labels,
            active_idx,
            move |st: &mut AppHostState, idx, tx| {
                let ord = if st.core.settings.week_starts_sunday {
                    WeekdayKey::SUN_FIRST
                } else {
                    WeekdayKey::MON_FIRST
                };
                if let Some(&day) = ord.get(idx) {
                    st.dispatch_action(AppAction::SetScheduleDay(day), tx);
                }
            },
        )
    };

    let deck = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        row()
            .w_full()
            .gap(sp.s3)
            .center_y()
            .justify_between()
            .flex_wrap()
            .child(el().grow(1.0).min_w(0.0).child(day_tabs))
            .child(switch(
                skin,
                ctx,
                "schedule-my-list-sw",
                "My List Only",
                s.core.schedule_my_list_only,
                false,
                |st: &mut AppHostState, tx| {
                    let next = !st.core.schedule_my_list_only;
                    st.dispatch_action(AppAction::SetScheduleMyListOnly(next), tx);
                },
            )),
    );

    let slots: Vec<_> = s
        .core
        .filtered_schedule()
        .into_iter()
        .filter(|slot| s.core.find_media(slot.media_id).is_some())
        .collect();
    let body = if slots.is_empty() {
        if s.core.schedule_my_list_only {
            empty_state(
                skin,
                ctx,
                "schedule-show-all",
                "∅",
                "No tracked shows airing today",
                "Switch off My List Only to browse the full day.",
                "Show All Airing",
                |st: &mut AppHostState, tx| {
                    st.dispatch_action(AppAction::SetScheduleMyListOnly(false), tx);
                },
            )
        } else {
            empty_state(
                skin,
                ctx,
                "schedule-jump-fri",
                "·",
                "No broadcasts scheduled",
                if s.core.settings.offline_read_only || !s.core.host_online {
                    "Reconnect to sync upcoming airing times from AniList."
                } else {
                    "No matching airing slots found for this day."
                },
                "Jump to Friday",
                |st: &mut AppHostState, tx| {
                    st.dispatch_action(AppAction::SetScheduleDay(WeekdayKey::Fri), tx);
                },
            )
        }
    } else {
        let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
        let cards: Vec<El> = slots
            .into_iter()
            .filter_map(|slot| {
                let m = s.core.find_media(slot.media_id)?;
                let mid = m.id;
                let title = preferred_title(m, s.core.settings.title_lang);
                let on_list = m.list_entry.is_some();
                let key = format!("sched-open-{mid}");
                let mut open_face = col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(4.0)
                    .fill(c.surface_card)
                    .child(
                        row()
                            .gap(sp.s2)
                            .center_y()
                            .flex_wrap()
                            .child(
                                el().min_w(0.0).clip_x().child(
                                    text(&slot.time_label)
                                        .single_line()
                                        .font(t.mono_md.to_text_style())
                                        .color(c.text_primary),
                                ),
                            )
                            .child(badge(
                                skin,
                                ctx,
                                &format!("Ep {}", slot.episode),
                                BadgeTone::Neutral,
                            ))
                            .child(badge(
                                skin,
                                ctx,
                                &slot.status_label,
                                if slot.aired {
                                    BadgeTone::Positive
                                } else {
                                    BadgeTone::Warning
                                },
                            )),
                    )
                    .child(
                        text(title)
                            .wrap()
                            .font(t.label_md.to_text_style())
                            .color(c.text_primary),
                    );
                if ctx.allow_hover_lift() {
                    open_face = open_face.group_fill(tonal_hover_surface(skin));
                }

                let mut inner = row()
                    .w_full()
                    .gap(sp.s3)
                    .center_y()
                    .justify_between()
                    .child(
                        pressable_surface_native(
                            skin,
                            ctx,
                            PressConfig::new(&key)
                                .label(title)
                                .tier(ElevationTier::Tier0)
                                .polarity(ShadowPolarity::Neutral),
                            open_face,
                            move |st: &mut AppHostState, tx: &mut Tx| {
                                let cur_y = st.ui.scroll.offset_y;
                                st.dispatch_action(
                                    AppAction::OpenDossier {
                                        route: Route::Detail { media_id: mid },
                                        current_scroll_y: cur_y,
                                    },
                                    tx,
                                );
                            },
                        )
                        .grow(1.0)
                        .min_w(0.0),
                    );

                if on_list {
                    let inc_key = format!("sched-inc-{mid}");
                    inner = inner.child(button(
                        skin,
                        ctx,
                        ButtonConfig::new(&inc_key, "+1 EP").variant(ButtonVariant::Primary),
                        move |st: &mut AppHostState, tx: &mut Tx| {
                            st.dispatch_action(AppAction::IncrementProgress { media_id: mid }, tx);
                        },
                    ));
                }

                Some(card(
                    skin,
                    ctx,
                    CardConfig::default_card(skin).padding(sp.s3),
                    inner,
                ))
            })
            .collect();
        adaptive_grid(skin, avail_w, 380.0, 14.0, cards)
    };

    col().w_full().gap(sp.s4).child(deck).child(body)
}
