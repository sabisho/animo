//! `Settings -> Account` tab.

use animo_core::{
    AppAction, SettingsTab,
};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier,
    ShadowPolarity, Skin, ThemeContext, apply_inset_border,
    apply_inset_border_sides, badge, button, card, elevated_surface,
    media_frame,
};
use rune::{El, SurfaceFit, Tx, col, el, row, text};

use crate::shell::AppHostState;

pub(super) fn account_tab(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, _bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    match SettingsTab::Account {
        SettingsTab::Account => {
            match &s.core.auth_status {
                animo_core::AuthStatus::SignedIn {
                    username,
                    viewer_id,
                    ..
                } => {
                    let (mut anime_count, mut manga_count) = (0usize, 0usize);
                    for m in &s.core.media {
                        if m.list_entry.is_some() {
                            match m.media_type {
                                animo_core::MediaType::Anime => anime_count += 1,
                                animo_core::MediaType::Manga => manga_count += 1,
                            }
                        }
                    }
                    let initial = username
                        .chars()
                        .next()
                        .map(|ch| ch.to_ascii_uppercase().to_string())
                        .unwrap_or_else(|| "A".to_owned());
                    let avatar_inner = if let Some(img) = &s.ui.viewer_avatar
                        && img.size().is_some()
                    {
                        el().w_full().h_full().fill(c.surface_subtle).child(
                            el().absolute(0.0, 0.0)
                                .w_full()
                                .h_full()
                                .pixels_fit(img.pixels(), SurfaceFit::Fit),
                        )
                    } else {
                        el().w_full()
                            .h_full()
                            .center()
                            .fill(c.accent_primary)
                            .child(
                                text(&initial)
                                    .font(t.heading_1.to_text_style())
                                    .color(c.text_on_accent),
                            )
                    };
                    let avatar = media_frame(skin, ctx, 96.0, 96.0, avatar_inner);
                    let sync_lbl = if s.ui.syncing { "Syncing..." } else { "Sync List" };

                    card(
                        skin,
                        ctx,
                        CardConfig::default_card(skin).padding(sp.s5),
                        col()
                            .w_full()
                            .gap(sp.s4)
                            .child(
                                row()
                                    .w_full()
                                    .gap(sp.s4)
                                    .center_y()
                                    .flex_wrap()
                                    .child(avatar)
                                    .child(
                                        col()
                                            .grow(1.0)
                                            .min_w(0.0)
                                            .gap(sp.s2)
                                            .child(
                                                text(username)
                                                    .wrap()
                                                    .font(t.heading_1.to_text_style())
                                                    .color(c.text_primary),
                                            )
                                            .child(
                                                row()
                                                    .gap(sp.s2)
                                                    .center_y()
                                                    .flex_wrap()
                                                    .child(badge(
                                                        skin,
                                                        ctx,
                                                        &format!("ID #{viewer_id}"),
                                                        BadgeTone::Neutral,
                                                    ))
                                                    .child(badge(
                                                        skin,
                                                        ctx,
                                                        &format!("{anime_count} Anime"),
                                                        BadgeTone::Secondary,
                                                    ))
                                                    .child(badge(
                                                        skin,
                                                        ctx,
                                                        &format!("{manga_count} Manga"),
                                                        BadgeTone::Neutral,
                                                    )),
                                            ),
                                    ),
                            )
                            .child(apply_inset_border_sides(
                                row()
                                    .w_full()
                                    .pt(sp.s4)
                                    .gap(sp.s2)
                                    .flex_wrap()
                                    .child(button(
                                        skin,
                                        ctx,
                                        ButtonConfig::new("settings-sync-now", sync_lbl)
                                            .variant(ButtonVariant::Primary)
                                            .disabled(
                                                s.ui.syncing || s.core.settings.offline_read_only,
                                            ),
                                        |st: &mut AppHostState, tx: &mut Tx| {
                                            st.dispatch_action(AppAction::SyncAccountData, tx);
                                        },
                                    ))
                                    .child(button(
                                        skin,
                                        ctx,
                                        ButtonConfig::new("settings-sign-out", "Sign Out")
                                            .variant(ButtonVariant::Secondary),
                                        |st: &mut AppHostState, tx: &mut Tx| {
                                            st.dispatch_action(AppAction::SignOut, tx);
                                        },
                                    )),
                                [b.hairline, 0.0, 0.0, 0.0],
                                c.border_subtle,
                                ctx.scale_factor,
                            )),
                    )
                }
                animo_core::AuthStatus::Authorizing | animo_core::AuthStatus::Verifying => {
                    let heading = if matches!(s.core.auth_status, animo_core::AuthStatus::Verifying)
                    {
                        "Signing you in..."
                    } else {
                        "Continue in your browser"
                    };
                    card(
                        skin,
                        ctx,
                        CardConfig::default_card(skin).padding(sp.s6),
                        col()
                            .w_full()
                            .items_center()
                            .gap(sp.s3)
                            .child(
                                text(heading)
                                    .font(t.heading_2.to_text_style())
                                    .color(c.text_primary),
                            )
                            .child(
                                text("Approve Animo on AniList to sync your profile and lists.")
                                    .wrap()
                                    .font(t.body_md.to_text_style())
                                    .color(c.text_muted),
                            )
                            .child(row().w_full().center().child(button(
                                skin,
                                ctx,
                                ButtonConfig::new("settings-cancel-login", "Cancel")
                                    .variant(ButtonVariant::Secondary),
                                |st: &mut AppHostState, tx: &mut Tx| {
                                    st.dispatch_action(AppAction::CancelSignIn, tx);
                                },
                            ))),
                    )
                }
                animo_core::AuthStatus::SignedOut => {
                    let emblem = elevated_surface(
                        skin,
                        ElevationTier::Tier2,
                        ShadowPolarity::Neutral,
                        ctx.scale_factor,
                        apply_inset_border(
                            el().size(56.0, 56.0)
                                .center()
                                .fill(c.accent_primary)
                                .child(
                                    text("A")
                                        .font(t.heading_1.to_text_style())
                                        .color(c.text_on_accent),
                                ),
                            b.strong,
                            c.border_strong,
                            ctx.scale_factor,
                        ),
                    );
                    card(
                        skin,
                        ctx,
                        CardConfig::default_card(skin).padding(sp.s6),
                        col()
                            .w_full()
                            .items_center()
                            .gap(sp.s4)
                            .child(emblem)
                            .child(
                                col()
                                    .items_center()
                                    .gap(sp.s1)
                                    .child(
                                        text("AniList")
                                            .font(t.heading_1.to_text_style())
                                            .color(c.text_primary),
                                    )
                                    .child(
                                        text("Sync your lists, progress, and profile picture.")
                                            .wrap()
                                            .font(t.body_md.to_text_style())
                                            .color(c.text_muted),
                                    ),
                            )
                            .child(row().w_full().center().child(button(
                                skin,
                                ctx,
                                ButtonConfig::new("settings-login-one-click", "Login with AniList")
                                    .variant(ButtonVariant::Primary),
                                |st: &mut AppHostState, tx: &mut Tx| {
                                    st.dispatch_action(AppAction::StartLoopbackSignIn, tx);
                                },
                            ))),
                    )
                }
            }
        }

        _ => unreachable!(),
    }
}
