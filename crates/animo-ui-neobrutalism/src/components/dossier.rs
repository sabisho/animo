//! Shared dossier specification row helper (`kv_row`).

use neo_brutalism_rune::{
    ElevationTier, PressConfig, ShadowPolarity, Skin, ThemeContext, apply_inset_border_sides,
    pressable_surface_native, tonal_hover_surface,
};
use rune::{El, Tx, col, el, row, text};

use crate::shell::AppHostState;

/// Optional click handler attached to a dossier key/value row.
pub type FactAction = Box<dyn Fn(&mut AppHostState, &mut Tx)>;

/// Single key/value specification row used across `Media Detail`, `Character`, `Staff`, and `Studio`.
#[allow(clippy::too_many_arguments)]
pub fn kv_row(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key: Option<&str>,
    label: &str,
    value: &str,
    min_h_dp: f32,
    show_divider: bool,
    on_click: Option<FactAction>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let display_val = if on_click.is_some() {
        format!("{value} ↗")
    } else {
        value.to_owned()
    };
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
                text(&display_val)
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
            .min_h(min_h_dp)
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
                    text(&display_val)
                        .single_line()
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                ),
            )
    };
    let content = match (on_click, key) {
        (Some(cb), Some(k)) => {
            let mut face = inner.fill(c.surface_card);
            if ctx.allow_hover_lift() {
                face = face.group_fill(tonal_hover_surface(skin));
            }
            pressable_surface_native(
                skin,
                ctx,
                PressConfig::new(k)
                    .label(value)
                    .tier(ElevationTier::Tier0)
                    .polarity(ShadowPolarity::Neutral),
                face,
                move |st: &mut AppHostState, tx: &mut Tx| cb(st, tx),
            )
            .w_full()
            .min_w(0.0)
        }
        _ => inner,
    };
    if show_divider {
        apply_inset_border_sides(
            content,
            [0.0, 0.0, b.hairline, 0.0],
            c.border_subtle,
            ctx.scale_factor,
        )
    } else {
        content
    }
}
