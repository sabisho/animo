//! Unified `TopBar` matching Animo's Neo-Brutalism v3.2 chrome seam and action parity rules.
//!
//! - Top-level routes: exact route label (`MY LIST`, `BROWSE`, ...), NO global search bar.
//!   On `Compact`, shows `[A] ANIMO` (or `SETTINGS` inside Settings) + uniform `40×40dp`
//!   Theme & Settings icon squares (`44dp` min on touch).
//! - Dossier routes (`detail`, `character`, `staff`, `studio`): `[← Back]` ONLY on left,
//!   `Search AniList` (collapses to `40×40dp` icon-only `<= 640dp`) + Theme toggle on right.

use animo_core::Route;
use neo_brutalism_rune::{
    Breakpoint, ButtonConfig, ButtonVariant, Skin, ThemeContext, apply_inset_border,
    apply_inset_border_sides, button, snap_dp,
};
use rune::{Color, El, Shape, Tx, el, row, text};

use crate::shell::AppHostState;
use crate::theme::COMPACT_SEARCH_ICON_MAX_W_DP;

fn icon_back(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(vec![[10.0, 3.0], [5.0, 8.0], [10.0, 13.0]], w, color)
            .stroke(vec![[5.5, 8.0], [13.5, 8.0]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn icon_search(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(
                vec![
                    [4.5, 2.5],
                    [9.5, 2.5],
                    [11.0, 4.0],
                    [11.0, 9.0],
                    [9.5, 10.5],
                    [4.5, 10.5],
                    [3.0, 9.0],
                    [3.0, 4.0],
                    [4.5, 2.5],
                ],
                w,
                color,
            )
            .stroke(vec![[10.5, 10.0], [13.5, 13.0]], w, color)
            .view_box(16.0, 16.0),
    )
}

fn icon_theme(is_dark: bool, color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    let shape = if is_dark {
        Shape::new()
            .stroke(vec![[8.0, 2.5], [8.0, 4.2]], w, color)
            .stroke(vec![[8.0, 11.8], [8.0, 13.5]], w, color)
            .stroke(vec![[2.5, 8.0], [4.2, 8.0]], w, color)
            .stroke(vec![[11.8, 8.0], [13.5, 8.0]], w, color)
            .stroke(
                vec![
                    [5.5, 5.5],
                    [10.5, 5.5],
                    [10.5, 10.5],
                    [5.5, 10.5],
                    [5.5, 5.5],
                ],
                w,
                color,
            )
            .view_box(16.0, 16.0)
    } else {
        Shape::new()
            .stroke(
                vec![
                    [10.5, 3.0],
                    [6.0, 3.5],
                    [3.5, 7.0],
                    [4.5, 11.0],
                    [8.0, 13.0],
                    [12.0, 12.0],
                ],
                w,
                color,
            )
            .stroke(
                vec![[10.5, 3.0], [8.0, 6.5], [9.5, 10.0], [12.0, 12.0]],
                w,
                color,
            )
            .view_box(16.0, 16.0)
    };
    el().size(16.0, 16.0).shape(shape)
}

/// Shared 16×16 2dp-stroke Settings sliders vector icon (reused by `TopBar` and `AppShell` nav).
pub fn icon_settings(color: Color, scale: f32) -> El {
    let w = snap_dp(2.0, scale);
    el().size(16.0, 16.0).shape(
        Shape::new()
            .stroke(vec![[2.5, 4.5], [13.5, 4.5]], w, color)
            .stroke(vec![[2.5, 8.0], [13.5, 8.0]], w, color)
            .stroke(vec![[2.5, 11.5], [13.5, 11.5]], w, color)
            .stroke(vec![[5.0, 3.0], [5.0, 6.0]], w, color)
            .stroke(vec![[11.0, 6.5], [11.0, 9.5]], w, color)
            .stroke(vec![[7.0, 10.0], [7.0, 13.0]], w, color)
            .view_box(16.0, 16.0),
    )
}

/// Renders the unified header bar shared across every route.
#[allow(clippy::too_many_arguments)]
pub fn top_bar(
    skin: &dyn Skin,
    ctx: ThemeContext,
    route: Route,
    bp: Breakpoint,
    height_dp: f32,
    on_back: impl Fn(&mut AppHostState, &mut Tx) + 'static,
    on_open_search: impl Fn(&mut AppHostState, &mut Tx) + 'static,
    on_toggle_theme: impl Fn(&mut AppHostState, &mut Tx) + 'static,
    on_open_settings: impl Fn(&mut AppHostState, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let sp = skin.spacing();
    let is_compact = bp == Breakpoint::Compact;
    let is_dossier = route.is_dossier();
    let icon_only_search = ctx.viewport_size.0 <= COMPACT_SEARCH_ICON_MAX_W_DP;

    let left = if is_dossier {
        button(
            skin,
            ctx,
            ButtonConfig::new("topbar-back", "Back")
                .variant(ButtonVariant::Secondary)
                .icon_el(icon_back(c.text_primary, ctx.scale_factor)),
            on_back,
        )
    } else if is_compact && route != Route::Settings {
        row()
            .gap(8.0)
            .center_y()
            .child(apply_inset_border(
                el().size(30.0, 30.0)
                    .center()
                    .fill(c.accent_primary)
                    .child(
                        text("A")
                            .font(t.heading_2.to_text_style())
                            .color(c.text_on_accent),
                    ),
                b.standard,
                c.border_strong,
                ctx.scale_factor,
            ))
            .child(
                text("ANIMO")
                    .single_line()
                    .font(t.heading_2.to_text_style())
                    .color(c.text_primary),
            )
    } else {
        text(t.label_md.format_text(route.label()))
            .single_line()
            .font(t.label_md.to_text_style())
            .color(c.text_primary)
    };

    let mut right = row().gap(sp.s2).center_y();
    if is_dossier {
        if icon_only_search {
            right = right.child(button(
                skin,
                ctx,
                ButtonConfig::new("topbar-search", "Search AniList")
                    .variant(ButtonVariant::Icon)
                    .icon_el(icon_search(c.text_primary, ctx.scale_factor)),
                on_open_search,
            ));
        } else {
            right = right.child(button(
                skin,
                ctx,
                ButtonConfig::new("topbar-search", "Search AniList")
                    .variant(ButtonVariant::Secondary)
                    .icon_el(icon_search(c.text_primary, ctx.scale_factor)),
                on_open_search,
            ));
        }
    }

    right = right.child(button(
        skin,
        ctx,
        ButtonConfig::new(
            "topbar-theme",
            if ctx.mode.is_dark() {
                "Switch to light mode"
            } else {
                "Switch to dark mode"
            },
        )
        .variant(ButtonVariant::Icon)
        .icon_el(icon_theme(
            ctx.mode.is_dark(),
            c.text_primary,
            ctx.scale_factor,
        )),
        on_toggle_theme,
    ));

    if is_compact && !is_dossier {
        right = right.child(button(
            skin,
            ctx,
            ButtonConfig::new("topbar-settings", "Settings")
                .variant(ButtonVariant::Icon)
                .icon_el(icon_settings(c.text_primary, ctx.scale_factor)),
            on_open_settings,
        ));
    }

    let bar = row()
        .key("animo-topbar")
        .w_full()
        .h(height_dp + ctx.safe_area.top)
        .pt(ctx.safe_area.top)
        .pl(sp.s4 + ctx.safe_area.left)
        .pr(sp.s4 + ctx.safe_area.right)
        .gap(sp.s2)
        .center_y()
        .justify_between()
        .fill(c.surface_chrome)
        .child(if is_dossier {
            el().min_w(0.0).child(left)
        } else {
            el().min_w(0.0).clip_x().child(left)
        })
        .child(right);

    apply_inset_border_sides(
        bar,
        [0.0, 0.0, b.strong, 0.0],
        c.border_strong,
        ctx.scale_factor,
    )
}
