//! Screen 6: `Feed & Notifications` (`route_key: "feed"`).
//!
//! Includes category tabs, `Mark All Read`, activity composer with inline validation, `Like`,
//! and `OPEN` button (kept specifically on Feed because message body text is not a link).

use animo_core::{AppAction, AuthStatus, FeedKind, FeedTab, Route};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, Skin, TextInputConfig,
    ThemeContext, badge, button, card, empty_state, tabs, tabs_scrollable, text_input,
};
use rune::{El, Tx, col, el, row, text};

use crate::shell::AppHostState;
use crate::theme::content_grid_width_dp;

pub fn feed_view(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let signed_in = matches!(s.core.auth_status, AuthStatus::SignedIn { .. });
    if !signed_in {
        return empty_state(
            skin,
            ctx,
            "feed-sign-in-btn",
            "·",
            "Sign in to view your feed",
            "Connect your AniList account in Settings to post updates and read notifications.",
            "Open Settings",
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
        );
    }
    let tab_labels: [&str; 4] = [
        FeedTab::All.label(),
        FeedTab::Airing.label(),
        FeedTab::Activity.label(),
        FeedTab::Mentions.label(),
    ];
    let active_idx = FeedTab::ALL
        .iter()
        .position(|&x| x == s.core.feed_tab)
        .unwrap_or(0);
    let unread = s.core.unread_feed_count();

    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let filter_tabs = if avail_w < 560.0 {
        tabs_scrollable(
            skin,
            ctx,
            "feed-filter-tabs",
            &tab_labels,
            active_idx,
            |st: &mut AppHostState, idx, tx| {
                if let Some(&tab) = FeedTab::ALL.get(idx) {
                    st.dispatch_action(AppAction::SetFeedTab(tab), tx);
                }
            },
        )
    } else {
        tabs(
            skin,
            ctx,
            "feed-filter-tabs",
            &tab_labels,
            active_idx,
            |st: &mut AppHostState, idx, tx| {
                if let Some(&tab) = FeedTab::ALL.get(idx) {
                    st.dispatch_action(AppAction::SetFeedTab(tab), tx);
                }
            },
        )
    };
    let unread_badge = badge(
        skin,
        ctx,
        &format!("{unread} Unread"),
        if unread > 0 {
            BadgeTone::Warning
        } else {
            BadgeTone::Neutral
        },
    );
    let refresh_btn = button(
        skin,
        ctx,
        ButtonConfig::new(
            "feed-refresh-btn",
            if s.core.feed_loading {
                "Refreshing…"
            } else {
                "Refresh"
            },
        )
        .variant(ButtonVariant::Secondary)
        .disabled(s.core.feed_loading),
        |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::FetchFeed, tx);
        },
    );
    let mark_read_btn = button(
        skin,
        ctx,
        ButtonConfig::new("feed-mark-read", "Mark All Read")
            .variant(ButtonVariant::Secondary)
            .disabled(unread == 0),
        |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::MarkAllFeedRead, tx);
        },
    );
    let buttons_pair = row()
        .gap(sp.s2)
        .center_y()
        .flex_wrap()
        .child(refresh_btn)
        .child(mark_read_btn);
    let header = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        if avail_w < 720.0 {
            col()
                .w_full()
                .gap(sp.s3)
                .child(el().w_full().min_w(0.0).child(filter_tabs))
                .child(
                    col()
                        .w_full()
                        .gap(sp.s2)
                        .child(el().self_start().child(unread_badge))
                        .child(buttons_pair),
                )
        } else {
            row()
                .w_full()
                .gap(sp.s3)
                .center_y()
                .justify_between()
                .flex_wrap()
                .child(el().min_w(0.0).child(filter_tabs))
                .child(
                    row()
                        .gap(sp.s2)
                        .center_y()
                        .flex_wrap()
                        .child(unread_badge)
                        .child(buttons_pair),
                )
        },
    );

    let is_composer_err = s
        .core
        .feed_error
        .as_deref()
        .is_some_and(|e| e.contains("Write a short status"));
    let mut composer_cfg = TextInputConfig::new("feed-composer-input", "Share an update...")
        .label("New Activity")
        .multiline(true);
    if is_composer_err
        && let Some(err) = &s.core.feed_error
    {
        composer_cfg = composer_cfg.error(err);
    }
    let composer = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col()
            .w_full()
            .gap(sp.s3)
            .child(text_input(
                skin,
                ctx,
                composer_cfg,
                &s.ui.feed_composer_edit,
                |st: &mut AppHostState| &mut st.ui.feed_composer_edit,
            ))
            .child(
                row().w_full().justify_end().child(button(
                    skin,
                    ctx,
                    ButtonConfig::new("feed-post-btn", "Post Update")
                        .variant(ButtonVariant::Primary),
                    |st: &mut AppHostState, tx: &mut Tx| {
                        let msg = st.ui.feed_composer_edit.text.clone();
                        st.dispatch_action(AppAction::PostActivity { text: msg }, tx);
                        if st.core.feed_error.is_none() {
                            st.ui.feed_composer_edit.text.clear();
                        }
                    },
                )),
            ),
    );

    let items = s.core.filtered_feed();
    let list_section = if s.core.feed_loading && !s.core.feed_live_loaded {
        card(
            skin,
            ctx,
            CardConfig::default_card(skin).padding(sp.s5),
            col()
                .w_full()
                .items_center()
                .gap(sp.s2)
                .child(
                    text("Loading feed from AniList…")
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    text("Fetching your recent notifications and activity.")
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
        )
    } else if !is_composer_err
        && let Some(err) = &s.core.feed_error
    {
        empty_state(
            skin,
            ctx,
            "feed-retry-btn",
            "!",
            "Could not load feed from AniList",
            err,
            "Retry",
            |st: &mut AppHostState, tx| {
                st.dispatch_action(AppAction::FetchFeed, tx);
            },
        )
    } else if items.is_empty() {
        empty_state(
            skin,
            ctx,
            "feed-empty-reset",
            "·",
            "Nothing here yet",
            "No notifications or activities match this filter.",
            if s.core.feed_tab == FeedTab::All {
                "Refresh"
            } else {
                "Show All"
            },
            |st: &mut AppHostState, tx| {
                if st.core.feed_tab == FeedTab::All {
                    st.dispatch_action(AppAction::FetchFeed, tx);
                } else {
                    st.dispatch_action(AppAction::SetFeedTab(FeedTab::All), tx);
                }
            },
        )
    } else {
        let mut stack = col().w_full().gap(sp.s3);
        for item in items {
            let fid = item.id;
            let (kind_lbl, kind_tone) = match item.kind {
                FeedKind::Airing => ("Airing", BadgeTone::Secondary),
                FeedKind::Activity => ("Activity", BadgeTone::Neutral),
                FeedKind::Mention => ("Mention", BadgeTone::Pop),
            };
            let like_key = format!("feed-like-{fid}");
            let like_lbl = format!(
                "{} {}",
                if item.is_liked { "Liked" } else { "Like" },
                item.like_count
            );

            let mut actions = row().gap(sp.s2).center_y().flex_wrap();
            if item.kind == FeedKind::Activity {
                actions = actions.child(button(
                    skin,
                    ctx,
                    ButtonConfig::new(&like_key, &like_lbl).variant(if item.is_liked {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    }),
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        st.dispatch_action(AppAction::ToggleFeedLike { id: fid }, tx);
                    },
                ));
            }
            if let Some(mid) = item.media_id {
                let open_key = format!("feed-open-{fid}");
                actions = actions.child(button(
                    skin,
                    ctx,
                    ButtonConfig::new(&open_key, "Open").variant(ButtonVariant::Secondary),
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
                ));
            }

            stack = stack.child(card(
                skin,
                ctx,
                CardConfig::default_card(skin).padding(sp.s4),
                col()
                    .w_full()
                    .gap(sp.s2)
                    .child(
                        row()
                            .w_full()
                            .gap(sp.s2)
                            .center_y()
                            .justify_between()
                            .flex_wrap()
                            .child(
                                row()
                                    .gap(sp.s2)
                                    .center_y()
                                    .flex_wrap()
                                    .child(badge(skin, ctx, kind_lbl, kind_tone))
                                    .child(
                                        text(&item.author)
                                            .font(t.label_md.to_text_style())
                                            .color(c.text_primary),
                                    )
                                    .child(if item.unread {
                                        badge(skin, ctx, "New", BadgeTone::Warning)
                                    } else {
                                        el()
                                    }),
                            )
                            .child(
                                text(&item.time_label)
                                    .font(t.body_sm.to_text_style())
                                    .color(c.text_muted),
                            ),
                    )
                    .child(
                        text(&item.message)
                            .wrap()
                            .font(t.body_md.to_text_style())
                            .color(c.text_primary),
                    )
                    .child(actions),
            ));
        }
        stack
    };

    col()
        .w_full()
        .gap(sp.s4)
        .child(header)
        .child(composer)
        .child(list_section)
}
