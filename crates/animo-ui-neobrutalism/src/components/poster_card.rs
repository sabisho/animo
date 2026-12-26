//! Reusable 2:3 Title-First poster card composed over `neo_brutalism_rune` primitives.
//!
//! Strictly enforces Animo's locked card anatomy:
//! - 100% unobstructed 2:3 artwork (zero corner badges, zero ratings overlaid on art)
//! - 4 rows below art: Title -> plain-text context-aware metadata line -> progress/spec bar ->
//!   footer actions (`EDIT` + `+1 EP`/`START`/`DONE` on `My List`, single full-width
//!   `+ PLAN TO WATCH/READ` or semantic status button on `Browse`; zero redundant `OPEN` button)
//! - Tonal hover only + inward `40ms` slam via `pressable_surface_native` (`0ms` reduced motion)

use animo_core::helpers::{format_card_meta, preferred_title, status_text, total_of, unit_label};
use animo_core::{
    AppAction, FocusSlot, ListStatus, Media, MediaFormat, MediaType, PageInfo, Route, TitleLang,
};
use neo_brutalism_rune::{
    Breakpoint, ButtonConfig, ButtonVariant, CardConfig, ElevationTier, PaginationConfig,
    PressConfig, ShadowPolarity, Skin, ThemeContext, apply_inset_border, button, card, media_frame,
    pagination, pressable_surface_native, progress_bar_solid, tonal_hover_surface,
};
use rune::{El, GridTrack, Image, Shape, SurfaceFit, Tx, col, el, row, text};

use crate::shell::AppHostState;
use crate::theme::SHORT_LANDSCAPE_MAX_H_DP;

/// Action footer mode for [`poster_card`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PosterCardMode {
    List,
    Browse,
}

/// Reserved vertical height (`dp`) for every poster card title slot so 1-line and 2-line+
/// titles align pixel-for-pixel across every row of a grid.
pub const TITLE_SLOT_HEIGHT_DP: f32 = 42.0;

/// Picks an orphan-free responsive column count strictly from `{1, 2, 3, 4, 6}` (never `5`)
/// so `12`- and `24`-item pages divide evenly with zero ragged trailing rows at every viewport.
#[inline]
pub fn responsive_poster_grid_metrics(
    avail_w: f32,
    bp: Breakpoint,
    viewport_h: f32,
    card_pad_dp: f32,
) -> (usize, f32, f32, f32) {
    let is_compact = bp == Breakpoint::Compact;
    let gap = if is_compact { 12.0 } else { 16.0 };
    let cols: usize = if avail_w >= 1180.0 {
        6
    } else if avail_w >= 780.0 {
        4
    } else if avail_w >= 540.0 {
        3
    } else if avail_w >= 296.0 {
        2
    } else {
        1
    };
    let col_w = ((avail_w - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(100.0);
    let short_landscape = viewport_h <= SHORT_LANDSCAPE_MAX_H_DP;
    let art_h = poster_art_height_dp(col_w, card_pad_dp, short_landscape, is_compact && cols == 1);
    (cols, col_w, gap, art_h)
}

/// Uniform CSS-grid container using exact `cols` from [`responsive_poster_grid_metrics`] so
/// artwork sizing and track layout can never drift apart.
pub fn poster_grid(cols: usize, gap_dp: f32, items: Vec<El>) -> El {
    let tracks = vec![GridTrack::fr(1.0); cols.max(1)];
    let mut grid = el()
        .w_full()
        .grid_columns(&tracks)
        .gaps(gap_dp, gap_dp)
        .items_stretch();
    for item in items {
        grid = grid.child(item.min_w(0.0));
    }
    grid
}

/// Shared bottom pagination strip (`Showing 1–24 of 331` + `neo_brutalism_rune::pagination`)
/// used consistently across `My List`, `Browse`, `Studio`, `Stats`, and `Detail`.
#[allow(clippy::too_many_arguments)]
pub fn pager_footer<S: 'static>(
    skin: &dyn Skin,
    ctx: ThemeContext,
    bp: Breakpoint,
    avail_w: f32,
    key: &'static str,
    page_info: PageInfo,
    per_page: u32,
    on_page: impl Fn(&mut S, u32, &mut Tx) + Clone + 'static,
) -> El {
    if page_info.last_page <= 1 {
        return el();
    }
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let siblings = if avail_w >= 1150.0 {
        5
    } else if avail_w >= 900.0 {
        3
    } else if avail_w >= 680.0 {
        2
    } else {
        1
    };
    let start = ((page_info.current_page.saturating_sub(1)) * per_page) + 1;
    let end = (start + per_page - 1).min(page_info.total);
    let summary = if page_info.total > 0 {
        format!(
            "Page {} of {} · Showing {start}–{end} of {}",
            page_info.current_page, page_info.last_page, page_info.total
        )
    } else {
        format!("Page {} of {}", page_info.current_page, page_info.last_page)
    };
    col()
        .w_full()
        .py(sp.s2)
        .gap(sp.s2)
        .items_center()
        .child(
            pagination(
                skin,
                ctx,
                PaginationConfig::new(key, page_info.current_page, page_info.last_page, bp)
                    .siblings(siblings),
                on_page,
            ),
        )
        .child(
            text(&summary)
                .single_line()
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        )
}

/// Computes a crisp true `2:3` portrait artwork height for a card in an `adaptive_grid`.
#[inline]
pub fn poster_art_height_dp(
    col_width_dp: f32,
    card_pad_dp: f32,
    short_landscape: bool,
    compact_single_col: bool,
) -> f32 {
    let inner_w = (col_width_dp - 2.0 * card_pad_dp).max(96.0);
    let max_h = if short_landscape {
        228.0
    } else if compact_single_col {
        270.0
    } else {
        312.0
    };
    (inner_w * 1.5).clamp(168.0, max_h)
}

/// Renders the live AniList cover image (or placeholder) framed via `neo_brutalism_rune::media_frame`
/// (`2.5dp` snapped overlay border above content, hard `Tier 2` shadow, no inner gutter).
pub fn framed_poster_artwork(
    skin: &dyn Skin,
    ctx: ThemeContext,
    media: &Media,
    width_dp: f32,
    height_dp: f32,
    cover: Option<&Image>,
) -> El {
    media_frame(
        skin,
        ctx,
        width_dp,
        height_dp,
        poster_artwork_borderless(skin, ctx, media, width_dp, height_dp, cover),
    )
}

/// Renders the live cover image (`SurfaceFit::Fill`) or geometric placeholder without an outer
/// border so enclosing `media_frame` / `lightbox_with_return` containers own the single border.
pub fn poster_artwork_borderless(
    skin: &dyn Skin,
    _ctx: ThemeContext,
    media: &Media,
    width_dp: f32,
    height_dp: f32,
    cover: Option<&Image>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    if let Some(img) = cover
        && img.size().is_some()
    {
        return el()
            .w(width_dp)
            .h(height_dp)
            .fill(c.surface_subtle)
            .child(
                el().absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .pixels_fit(img.pixels(), SurfaceFit::Fill),
            );
    }
    let (bg, fg_accent) = match media.poster_accent_idx % 4 {
        0 => (c.accent_primary, c.text_on_accent),
        1 => (c.accent_secondary, c.text_on_accent),
        2 => (c.accent_pop, c.text_on_accent),
        _ => (c.surface_subtle, c.text_primary),
    };

    let motif = Shape::new()
        .fill(
            vec![[12.0, 22.0], [88.0, 22.0], [88.0, 34.0], [12.0, 34.0]],
            fg_accent.alpha(0.18),
        )
        .fill(
            vec![[12.0, 102.0], [64.0, 50.0], [88.0, 102.0]],
            fg_accent.alpha(0.22),
        )
        .stroke(
            vec![[12.0, 114.0], [88.0, 114.0]],
            3.0,
            fg_accent.alpha(0.32),
        )
        .view_box(100.0, 150.0);

    el().w(width_dp)
        .h(height_dp)
        .fill(bg)
        .child(el().absolute(0.0, 0.0).w_full().h_full().shape(motif))
        .child(
            col()
                .w_full()
                .h_full()
                .padding(10.0)
                .justify_end()
                .child(
                    text(&media.poster_code)
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg_accent),
                ),
        )
}

/// Deterministic Neo-Brutalist geometric poster placeholder (zero corner badges, zero ratings).
pub fn poster_artwork(
    skin: &dyn Skin,
    ctx: ThemeContext,
    media: &Media,
    height_dp: f32,
) -> El {
    poster_artwork_with_cover(skin, ctx, media, height_dp, None)
}

/// Renders the live AniList cover image via Rune's native GPU `Image` (`SurfaceFit::Fill`) once
/// decoded, falling back smoothly to the geometric placeholder while loading or offline.
pub fn poster_artwork_with_cover(
    skin: &dyn Skin,
    ctx: ThemeContext,
    media: &Media,
    height_dp: f32,
    cover: Option<&Image>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let b = skin.border_widths();
    let border_overlay = apply_inset_border(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert(),
        b.strong,
        c.border_strong,
        ctx.scale_factor,
    );
    if let Some(img) = cover
        && img.size().is_some()
    {
        return el()
            .w_full()
            .h(height_dp)
            .fill(c.surface_subtle)
            .child(
                el().absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .pixels_fit(img.pixels(), SurfaceFit::Fill),
            )
            .child(border_overlay);
    }
    let (bg, fg_accent) = match media.poster_accent_idx % 4 {
        0 => (c.accent_primary, c.text_on_accent),
        1 => (c.accent_secondary, c.text_on_accent),
        2 => (c.accent_pop, c.text_on_accent),
        _ => (c.surface_subtle, c.text_primary),
    };

    let motif = Shape::new()
        .fill(
            vec![[12.0, 22.0], [88.0, 22.0], [88.0, 34.0], [12.0, 34.0]],
            fg_accent.alpha(0.18),
        )
        .fill(
            vec![[12.0, 102.0], [64.0, 50.0], [88.0, 102.0]],
            fg_accent.alpha(0.22),
        )
        .stroke(
            vec![[12.0, 114.0], [88.0, 114.0]],
            3.0,
            fg_accent.alpha(0.32),
        )
        .view_box(100.0, 150.0);

    el().w_full()
        .h(height_dp)
        .fill(bg)
        .child(el().absolute(0.0, 0.0).w_full().h_full().shape(motif))
        .child(
            col()
                .w_full()
                .h_full()
                .padding(10.0)
                .justify_end()
                .child(
                    text(&media.poster_code)
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(fg_accent),
                ),
        )
        .child(border_overlay)
}

/// Renders one Title-First 4-row Neo-Brutalist poster card with default 2:3 art height.
pub fn poster_card(
    skin: &dyn Skin,
    ctx: ThemeContext,
    media: &Media,
    title_lang: TitleLang,
    mode: PosterCardMode,
) -> El {
    let sp = skin.spacing();
    poster_card_sized(skin, ctx, media, title_lang, mode, 240.0, sp.s3)
}

/// Renders one Title-First 4-row Neo-Brutalist poster card with explicit art height & padding.
pub fn poster_card_sized(
    skin: &dyn Skin,
    ctx: ThemeContext,
    media: &Media,
    title_lang: TitleLang,
    mode: PosterCardMode,
    art_height_dp: f32,
    card_pad_dp: f32,
) -> El {
    poster_card_sized_with_cover(skin, ctx, media, title_lang, mode, art_height_dp, card_pad_dp, None)
}

/// Renders one Title-First 4-row Neo-Brutalist poster card with optional live cover image.
#[allow(clippy::too_many_arguments)]
pub fn poster_card_sized_with_cover(
    skin: &dyn Skin,
    ctx: ThemeContext,
    media: &Media,
    title_lang: TitleLang,
    mode: PosterCardMode,
    art_height_dp: f32,
    card_pad_dp: f32,
    cover: Option<&Image>,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();

    let id = media.id;
    let title = preferred_title(media, title_lang);
    let entry = media.list_entry.as_ref();
    let max = total_of(media);
    let unit = unit_label(media.media_type);
    let meta_line = format_card_meta(media, entry.is_some());

    let art_key = format!("poster-open-{id}");
    let art_label = format!("Open {title}");
    let art_btn = el().w_full().min_w(0.0).child(
        pressable_surface_native(
            skin,
            ctx,
            PressConfig::new(&art_key)
                .label(&art_label)
                .tier(ElevationTier::Tier0)
                .polarity(ShadowPolarity::Neutral),
            el().w_full()
                .h(art_height_dp)
                .child(poster_artwork_with_cover(
                    skin,
                    ctx,
                    media,
                    art_height_dp,
                    cover,
                )),
            move |st: &mut AppHostState, tx: &mut Tx| {
                let cur_y = st.ui.scroll.offset_y;
                st.dispatch_action(
                    AppAction::OpenDossier {
                        route: Route::Detail { media_id: id },
                        current_scroll_y: cur_y,
                    },
                    tx,
                );
            },
        )
        .w_full()
        .min_w(0.0),
    );

    let title_btn = {
        let title_key = format!("poster-title-{id}");
        let mut face = el()
            .w_full()
            .min_w(0.0)
            .h(TITLE_SLOT_HEIGHT_DP)
            .py(2.0)
            .fill(c.surface_card)
            .child(
                text(title)
                    .w_full()
                    .min_w(0.0)
                    .wrap()
                    .max_lines(2)
                    .font(t.label_md.to_text_style())
                    .color(c.text_primary),
            );
        if ctx.allow_hover_lift() {
            face = face.group_fill(tonal_hover_surface(skin));
        }
        el().w_full()
            .min_w(0.0)
            .h(TITLE_SLOT_HEIGHT_DP)
            .child(
                pressable_surface_native(
                    skin,
                    ctx,
                    PressConfig::new(&title_key)
                        .label(title)
                        .tier(ElevationTier::Tier0)
                        .polarity(ShadowPolarity::Neutral),
                    face,
                    move |st: &mut AppHostState, tx: &mut Tx| {
                        let cur_y = st.ui.scroll.offset_y;
                        st.dispatch_action(
                            AppAction::OpenDossier {
                                route: Route::Detail { media_id: id },
                                current_scroll_y: cur_y,
                            },
                            tx,
                        );
                    },
                )
                .w_full()
                .min_w(0.0),
            )
    };

    let meta_el = text(&meta_line)
        .single_line()
        .font(t.body_sm.to_text_style())
        .color(if media.next_airing.is_some() {
            c.text_primary
        } else {
            c.text_muted
        });

    let progress_el = if let Some(e) = entry
        && !(e.status == ListStatus::Planning && e.progress == 0)
    {
        let pct = match max {
            Some(limit) if limit > 0 => (e.progress as f32 / limit as f32).clamp(0.0, 1.0),
            _ if e.progress > 0 => 0.45,
            _ => 0.0,
        };
        let label = match max {
            Some(limit) => format!("{:02} / {:02} {unit}", e.progress, limit),
            None => format!("{:02} / ? {unit}", e.progress),
        };
        let fill_color = match e.status {
            ListStatus::Completed => c.status_success,
            ListStatus::Paused => c.status_warning,
            ListStatus::Dropped => c.status_danger,
            ListStatus::Repeating => c.accent_pop,
            _ => c.accent_secondary,
        };
        col()
            .w_full()
            .gap(4.0)
            .child(
                el().w_full().h(18.0).clip_x().child(
                    text(&label)
                        .single_line()
                        .font(t.mono_md.to_text_style())
                        .color(c.text_primary),
                ),
            )
            .child(progress_bar_solid(
                skin,
                ctx,
                None,
                None,
                pct,
                16.0,
                fill_color,
                e.status == ListStatus::Current,
            ))
    } else {
        let browse_spec = match media.media_type {
            MediaType::Manga => {
                if media.format == MediaFormat::OneShot {
                    media.studio.clone()
                } else {
                    format!(
                        "{} CH · {}",
                        media.chapters.map_or("?".to_owned(), |v| v.to_string()),
                        media.studio
                    )
                }
            }
            MediaType::Anime => {
                if media.format == MediaFormat::Movie
                    && let Some(dur) = media.duration
                {
                    format!("{dur} min · {}", media.studio)
                } else {
                    format!(
                        "{} EP · {}",
                        media.episodes.map_or("?".to_owned(), |v| v.to_string()),
                        media.studio
                    )
                }
            }
        };
        el().w_full().h(18.0).clip_x().child(
            text(&browse_spec)
                .single_line()
                .font(t.body_sm.to_text_style())
                .color(c.text_primary),
        )
    };

    let edit_key = format!("edit-card-{id}");
    let edit_btn = button(
        skin,
        ctx,
        ButtonConfig::new(&edit_key, "Edit").variant(ButtonVariant::Secondary),
        move |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(
                AppAction::OpenEditEntry {
                    media_id: id,
                    return_focus: Some(FocusSlot::EditCard(id)),
                },
                tx,
            );
        },
    );

    let actions_el = if mode == PosterCardMode::List
        && let Some(e) = entry
    {
        let is_done = e.status == ListStatus::Completed || max.is_some_and(|l| e.progress >= l);
        let inc_key = format!("inc-card-{id}");
        let start_key = format!("start-card-{id}");
        let primary = if e.status == ListStatus::Planning {
            button(
                skin,
                ctx,
                ButtonConfig::new(&start_key, "Start").variant(ButtonVariant::Primary),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::StartEntry { media_id: id }, tx);
                },
            )
        } else {
            let lbl = if is_done {
                "Done".to_owned()
            } else {
                format!("+1 {unit}")
            };
            button(
                skin,
                ctx,
                ButtonConfig::new(&inc_key, &lbl)
                    .variant(ButtonVariant::Primary)
                    .disabled(is_done),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::IncrementProgress { media_id: id }, tx);
                },
            )
        };
        row()
            .w_full()
            .gap(if card_pad_dp <= sp.s2 { sp.s1 } else { sp.s2 })
            .justify_between()
            .center_y()
            .flex_wrap()
            .child(edit_btn)
            .child(primary)
    } else if let Some(e) = entry {
        let lbl = status_text(e.status, media.media_type);
        let status_key = format!("browse-status-{id}");
        button(
            skin,
            ctx,
            ButtonConfig::new(&status_key, lbl)
                .variant(ButtonVariant::Secondary)
                .full_width(true),
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(
                    AppAction::OpenEditEntry {
                        media_id: id,
                        return_focus: Some(FocusSlot::EditCard(id)),
                    },
                    tx,
                );
            },
        )
    } else {
        let plan_lbl = if media.media_type == MediaType::Manga {
            "+ Plan to Read"
        } else {
            "+ Plan to Watch"
        };
        let plan_key = format!("plan-card-{id}");
        button(
            skin,
            ctx,
            ButtonConfig::new(&plan_key, plan_lbl)
                .variant(ButtonVariant::Primary)
                .full_width(true),
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::AddToPlanning { media_id: id }, tx);
            },
        )
    };

    let body = col()
        .w_full()
        .h_full()
        .min_w(0.0)
        .justify_between()
        .gap(sp.s2)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(sp.s2)
                .child(art_btn)
                .child(title_btn)
                .child(el().w_full().min_w(0.0).h(18.0).clip_x().child(meta_el))
                .child(el().w_full().min_w(0.0).child(progress_el)),
        )
        .child(el().w_full().child(actions_el));

    card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(card_pad_dp),
        body,
    )
}
