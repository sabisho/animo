//! Entity dossiers: Character (`character:{id}`), Staff / VA (`staff:{id}`), and Studio (`studio:{id}`).

mod character;
mod staff;
mod studio;

pub use character::character_view;
pub use staff::staff_view;
pub use studio::studio_view;


use animo_core::helpers::{format_compact_count, parse_rich_review};
use neo_brutalism_rune::{
    Breakpoint, CardConfig, ElevationTier, Skin, ThemeContext, card,
};
use rune::{El, Image, SurfaceFit, col, el, text};

pub(super) fn entity_hero_metrics(skin: &dyn Skin, bp: Breakpoint, avail_w: f32) -> (f32, bool) {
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

pub(super) fn entity_portrait_tile(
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
                    .pixels_fit(img.pixels(), SurfaceFit::Fit),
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

pub(super) fn entity_initials(name: &str) -> String {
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

pub(super) fn entity_fav_metric_strip(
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

pub(super) fn entity_kv_row(skin: &dyn Skin, ctx: ThemeContext, label: &str, value: &str, divider: bool) -> El {
    crate::components::kv_row(skin, ctx, None, label, value, 32.0, divider, None)
}


pub(super) fn render_entity_bio(raw: &str, skin: &dyn Skin) -> El {
    crate::theme::render_rich_paragraphs(
        skin,
        parse_rich_review(raw),
        "No biography available on AniList.",
    )
}
