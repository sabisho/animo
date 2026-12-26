//! `cast_pair_card` — split 2-half Character ⇄ Voice Actor card (collapses cleanly to solo mode
//! when no VA exists, e.g. Manga). Ready for `Media Detail`, `Character`, and `Staff` dossiers.

use neo_brutalism_rune::{
    CardConfig, ElevationTier, PressConfig, ShadowPolarity, Skin, ThemeContext, card,
    pressable_surface_native, tonal_hover_surface,
};
use rune::{El, Tx, col, el, row, text};

/// Renders a paired Character ⇄ Voice Actor card (or solo Character card if `va_name` is `None`).
#[allow(clippy::too_many_arguments)]
pub fn cast_pair_card<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    key_prefix: &str,
    char_name: &str,
    char_role: &str,
    va_name: Option<&str>,
    va_lang: Option<&str>,
    on_open_char: impl Fn(&mut S, &mut Tx) + 'static,
    on_open_va: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();

    let mut left_face = col()
        .w_full()
        .min_w(0.0)
        .clip_x()
        .gap(2.0)
        .fill(c.surface_card)
        .child(
            text(char_name)
                .w_full()
                .min_w(0.0)
                .wrap()
                .max_lines(2)
                .font(t.label_md.to_text_style())
                .color(c.text_primary),
        )
        .child(
            el().w_full().min_w(0.0).clip_x().child(
                text(char_role)
                    .single_line()
                    .font(t.body_sm.to_text_style())
                    .color(c.text_muted),
            ),
        );
    if ctx.allow_hover_lift() {
        left_face = left_face.group_fill(tonal_hover_surface(skin));
    }

    let char_key = format!("{key_prefix}-char");
    let left_btn = pressable_surface_native(
        skin,
        ctx,
        PressConfig::new(&char_key)
            .label(char_name)
            .tier(ElevationTier::Tier0)
            .polarity(ShadowPolarity::Neutral),
        left_face,
        on_open_char,
    )
    .grow(1.0)
    .min_w(0.0)
    .clip_x();

    let mut r = row().w_full().min_w(0.0).gap(sp.s3).center_y().child(left_btn);
    if let Some(va) = va_name {
        let mut right_face = col()
            .w_full()
            .min_w(0.0)
            .clip_x()
            .gap(2.0)
            .fill(c.surface_card)
            .child(
                text(va)
                    .w_full()
                    .min_w(0.0)
                    .wrap()
                    .max_lines(2)
                    .font(t.label_md.to_text_style())
                    .color(c.text_primary),
            )
            .child(
                el().w_full().min_w(0.0).clip_x().child(
                    text(va_lang.unwrap_or("Japanese"))
                        .single_line()
                        .font(t.body_sm.to_text_style())
                        .color(c.text_muted),
                ),
            );
        if ctx.allow_hover_lift() {
            right_face = right_face.group_fill(tonal_hover_surface(skin));
        }
        let va_key = format!("{key_prefix}-va");
        let right_btn = pressable_surface_native(
            skin,
            ctx,
            PressConfig::new(&va_key)
                .label(va)
                .tier(ElevationTier::Tier0)
                .polarity(ShadowPolarity::Neutral),
            right_face,
            on_open_va,
        )
        .grow(1.0)
        .min_w(0.0)
        .clip_x();

        r = r
            .child(el().w(skin.border_widths().thin).h(36.0).fill(c.border_subtle))
            .child(right_btn);
    }

    card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s3),
        r,
    )
}
