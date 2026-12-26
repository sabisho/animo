//! Screen 3: `Browse & Seasonal` (`route_key: "browse"`).
//!
//! Full AniList-style filter deck (`ANIME | MANGA`, result count, `More Filters`, search + sort,
//! primary filter row, removable active chips) + uniform poster grid with single full-width
//! `+ Plan to Watch/Read` or status action button.

use animo_core::helpers::{format_label_readable, title_case_season};
use animo_core::{
    AppAction, BrowseListMode, BrowseSort, MediaFormat, MediaSeason, MediaStatus, MediaType,
};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, DropdownConfig,
    SearchInputConfig, Skin, ThemeContext, apply_inset_border_sides, badge, button, card,
    dropdown_with_highlight, empty_state, search_input, slider, switch, tabs,
};
use rune::{El, Tx, col, el, row, text};

use crate::components::{
    PosterCardMode, pager_footer, poster_card_sized_with_cover, poster_grid,
    responsive_poster_grid_metrics,
};
use crate::shell::AppHostState;
use crate::theme::{SHORT_LANDSCAPE_MAX_H_DP, content_grid_width_dp};

const ANIME_FORMATS: [MediaFormat; 7] = [
    MediaFormat::Tv,
    MediaFormat::TvShort,
    MediaFormat::Movie,
    MediaFormat::Special,
    MediaFormat::Ova,
    MediaFormat::Ona,
    MediaFormat::Music,
];
const MANGA_FORMATS: [MediaFormat; 3] = [
    MediaFormat::Manga,
    MediaFormat::Novel,
    MediaFormat::OneShot,
];
const COUNTRIES: [&str; 5] = ["Any Country", "JP", "KR", "CN", "TW"];
const YEAR_PRESETS: [i32; 10] = [2027, 2026, 2025, 2024, 2023, 2022, 2021, 2020, 2019, 2018];
const SOURCE_KEYS: [&str; 7] = [
    "ORIGINAL",
    "MANGA",
    "LIGHT_NOVEL",
    "VISUAL_NOVEL",
    "VIDEO_GAME",
    "NOVEL",
    "WEB_MANGA",
];
const SOURCE_LABELS: [&str; 8] = [
    "Any Source",
    "Original",
    "Manga",
    "Light Novel",
    "Visual Novel",
    "Video Game",
    "Novel",
    "Web Manga",
];
const SEASONS: [MediaSeason; 4] = [
    MediaSeason::Winter,
    MediaSeason::Spring,
    MediaSeason::Summer,
    MediaSeason::Fall,
];

fn source_label(raw: &str) -> &str {
    SOURCE_KEYS
        .iter()
        .position(|&k| k.eq_ignore_ascii_case(raw))
        .and_then(|i| SOURCE_LABELS.get(i + 1).copied())
        .unwrap_or(raw)
}
const STATUSES: [MediaStatus; 5] = [
    MediaStatus::Releasing,
    MediaStatus::Finished,
    MediaStatus::NotYetReleased,
    MediaStatus::Hiatus,
    MediaStatus::Cancelled,
];

fn status_filter_label(st: MediaStatus) -> &'static str {
    match st {
        MediaStatus::Releasing => "Airing / Ongoing",
        MediaStatus::Finished => "Finished",
        MediaStatus::NotYetReleased => "Upcoming",
        MediaStatus::Hiatus => "On Hiatus",
        MediaStatus::Cancelled => "Cancelled",
    }
}

pub fn browse_view(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let is_compact = bp == Breakpoint::Compact;
    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let card_inner_w = (avail_w - sp.s4 * 2.0 - 8.0).max(160.0);
    let dd_w = |default: f32| {
        if is_compact {
            card_inner_w
        } else {
            default.min(card_inner_w)
        }
    };
    let short_landscape = ctx.viewport_size.1 <= SHORT_LANDSCAPE_MAX_H_DP;
    let collapse_primary_dropdowns = ctx.viewport_size.0 < 540.0 || short_landscape;
    let mt = s.core.browse_media_type;
    let f = &s.core.browse_filters;
    let (filtered, page_info) = s.core.current_browse_page_items();
    let result_count = if page_info.total > 0 {
        page_info.total as usize
    } else {
        filtered.len()
    };

    let type_tabs = tabs(
        skin,
        ctx,
        "browse-type-tabs",
        &["Anime", "Manga"],
        usize::from(mt == MediaType::Manga),
        |st: &mut AppHostState, idx, tx| {
            let next = if idx == 1 {
                MediaType::Manga
            } else {
                MediaType::Anime
            };
            st.dispatch_action(AppAction::SetBrowseMediaType(next), tx);
        },
    );

    let mut more_count = f.more_count(mt);
    if collapse_primary_dropdowns {
        if f.year.is_some() {
            more_count += 1;
        }
        if if mt == MediaType::Anime {
            f.season.is_some()
        } else {
            f.country.is_some()
        } {
            more_count += 1;
        }
        if f.format.is_some() {
            more_count += 1;
        }
        if f.status.is_some() {
            more_count += 1;
        }
    }
    let more_label = if more_count > 0 {
        format!("More Filters ({more_count})")
    } else {
        "More Filters".to_owned()
    };
    let more_btn = button(
        skin,
        ctx,
        ButtonConfig::new("browse-more-toggle", &more_label).variant(if s.ui.browse_more_open {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        }),
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.browse_more_open = !st.ui.browse_more_open;
        },
    );

    let mut row1 = row()
        .w_full()
        .pb(sp.s3)
        .gap(sp.s2)
        .center_y()
        .justify_between()
        .flex_wrap()
        .child(
            row()
                .gap(sp.s3)
                .center_y()
                .flex_wrap()
                .child(type_tabs)
                .child(badge(
                    skin,
                    ctx,
                    &if s.core.browse_loading {
                        "Loading page...".to_owned()
                    } else {
                        format!("{result_count} Results")
                    },
                    if s.core.browse_loading {
                        BadgeTone::Warning
                    } else {
                        BadgeTone::Neutral
                    },
                )),
        );
    if !collapse_primary_dropdowns {
        row1 = row1.child(more_btn.clone());
    }

    let has_query = !f.query.trim().is_empty();
    let search_placeholder = if bp != Breakpoint::Expanded {
        "Search catalog..."
    } else {
        "Search catalog (title, studio, genre, tag)..."
    };
    let search_el = search_input(
        skin,
        ctx,
        SearchInputConfig::new(
            "browse-search-input",
            "browse-search-clear",
            search_placeholder,
            has_query,
        ),
        &s.ui.browse_search_edit,
        |st: &mut AppHostState| &mut st.ui.browse_search_edit,
        |st: &mut AppHostState, tx: &mut Tx| {
            st.ui.browse_search_edit.text.clear();
            st.dispatch_action(AppAction::SetBrowseQuery(String::new()), tx);
        },
    );

    let sort_labels: [&str; 6] = [
        BrowseSort::Trending.label(),
        BrowseSort::Popularity.label(),
        BrowseSort::Score.label(),
        BrowseSort::Favourites.label(),
        BrowseSort::StartDate.label(),
        BrowseSort::TitleRomaji.label(),
    ];
    let sort_idx = BrowseSort::ALL
        .iter()
        .position(|&x| x == f.sort)
        .unwrap_or(0);
    let sort_open = s.ui.open_dropdown_id.as_deref() == Some("browse-sort-dd");
    let sort_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("browse-sort-dd", &sort_labels, sort_idx, sort_open)
            .highlighted(s.ui.dropdown_hi)
            .width(dd_w(180.0)),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("browse-sort-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("browse-sort-dd".to_owned());
                st.ui.dropdown_hi = sort_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| {
            st.ui.dropdown_hi = hi;
        },
        |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            if let Some(&sort) = BrowseSort::ALL.get(idx) {
                st.dispatch_action(AppAction::SetBrowseSort(sort), tx);
            }
        },
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
        },
    );

    let row2 = apply_inset_border_sides(
        if is_compact {
            col().w_full().py(sp.s3).gap(sp.s2).child(search_el).child(sort_dd)
        } else {
            row()
                .w_full()
                .py(sp.s3)
                .gap(sp.s3)
                .center_y()
                .child(el().grow(1.0).min_w(0.0).child(search_el))
                .child(sort_dd)
        },
        [b.hairline, 0.0, b.hairline, 0.0],
        c.border_subtle,
        ctx.scale_factor,
    );

    // Primary filter row (Genres toggle, Format, Status, Season [Anime] or Country [Manga]).
    let genres_btn_lbl = if f.genres.is_empty() {
        "Genres".to_owned()
    } else {
        format!("Genres ({})", f.genres.len())
    };
    let genres_toggle = button(
        skin,
        ctx,
        ButtonConfig::new("browse-genres-toggle", &genres_btn_lbl).variant(
            if s.ui.browse_genres_open || !f.genres.is_empty() {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
        ),
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.browse_genres_open = !st.ui.browse_genres_open;
        },
    );

    let formats: &[MediaFormat] = if mt == MediaType::Anime {
        &ANIME_FORMATS
    } else {
        &MANGA_FORMATS
    };
    let mut fmt_opts: Vec<&str> = vec!["Any Format"];
    for &fmt in formats {
        fmt_opts.push(format_label_readable(fmt));
    }
    let fmt_idx = f
        .format
        .and_then(|sel| formats.iter().position(|&x| x == sel))
        .map_or(0, |i| i + 1);
    let fmt_open = s.ui.open_dropdown_id.as_deref() == Some("browse-fmt-dd");
    let fmt_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("browse-fmt-dd", &fmt_opts, fmt_idx, fmt_open)
            .highlighted(s.ui.dropdown_hi)
            .width(dd_w(160.0)),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("browse-fmt-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("browse-fmt-dd".to_owned());
                st.ui.dropdown_hi = fmt_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            let list: &[MediaFormat] = if st.core.browse_media_type == MediaType::Anime {
                &ANIME_FORMATS
            } else {
                &MANGA_FORMATS
            };
            let next = if idx == 0 {
                None
            } else {
                list.get(idx - 1).copied()
            };
            st.dispatch_action(AppAction::SetBrowseFormat(next), tx);
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    );

    let mut status_opts: Vec<&str> = vec!["Any Status"];
    for &st_item in &STATUSES {
        status_opts.push(status_filter_label(st_item));
    }
    let status_idx = f
        .status
        .and_then(|sel| STATUSES.iter().position(|&x| x == sel))
        .map_or(0, |i| i + 1);
    let status_open = s.ui.open_dropdown_id.as_deref() == Some("browse-status-dd");
    let status_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("browse-status-dd", &status_opts, status_idx, status_open)
            .highlighted(s.ui.dropdown_hi)
            .width(dd_w(175.0)),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("browse-status-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("browse-status-dd".to_owned());
                st.ui.dropdown_hi = status_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            let next = if idx == 0 {
                None
            } else {
                STATUSES.get(idx - 1).copied()
            };
            st.dispatch_action(AppAction::SetBrowseStatus(next), tx);
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    );

    let slot_4 = if mt == MediaType::Anime {
        let mut season_opts: Vec<&str> = vec!["Any Season"];
        for &sn in &SEASONS {
            season_opts.push(title_case_season(sn));
        }
        let sn_idx = f
            .season
            .and_then(|sel| SEASONS.iter().position(|&x| x == sel))
            .map_or(0, |i| i + 1);
        let sn_open = s.ui.open_dropdown_id.as_deref() == Some("browse-season-dd");
        dropdown_with_highlight(
            skin,
            ctx,
            DropdownConfig::new("browse-season-dd", &season_opts, sn_idx, sn_open)
                .highlighted(s.ui.dropdown_hi)
                .width(dd_w(160.0)),
            move |st: &mut AppHostState, _tx: &mut Tx| {
                if st.ui.open_dropdown_id.as_deref() == Some("browse-season-dd") {
                    st.ui.open_dropdown_id = None;
                } else {
                    st.ui.open_dropdown_id = Some("browse-season-dd".to_owned());
                    st.ui.dropdown_hi = sn_idx;
                }
            },
            |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
            |st: &mut AppHostState, idx, tx: &mut Tx| {
                st.ui.open_dropdown_id = None;
                let next = if idx == 0 {
                    None
                } else {
                    SEASONS.get(idx - 1).copied()
                };
                st.dispatch_action(AppAction::SetBrowseSeason(next), tx);
            },
            |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
        )
    } else {
        let c_idx = f
            .country
            .as_deref()
            .and_then(|sel| COUNTRIES[1..].iter().position(|&x| x.eq_ignore_ascii_case(sel)))
            .map_or(0, |i| i + 1);
        let c_open = s.ui.open_dropdown_id.as_deref() == Some("browse-country-dd");
        dropdown_with_highlight(
            skin,
            ctx,
            DropdownConfig::new("browse-country-dd", &COUNTRIES, c_idx, c_open)
                .highlighted(s.ui.dropdown_hi)
                .width(dd_w(160.0)),
            move |st: &mut AppHostState, _tx: &mut Tx| {
                if st.ui.open_dropdown_id.as_deref() == Some("browse-country-dd") {
                    st.ui.open_dropdown_id = None;
                } else {
                    st.ui.open_dropdown_id = Some("browse-country-dd".to_owned());
                    st.ui.dropdown_hi = c_idx;
                }
            },
            |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
            |st: &mut AppHostState, idx, tx: &mut Tx| {
                st.ui.open_dropdown_id = None;
                let next = if idx == 0 {
                    None
                } else {
                    COUNTRIES.get(idx).map(|&s| s.to_owned())
                };
                st.dispatch_action(AppAction::SetBrowseCountry(next), tx);
            },
            |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
        )
    };

    let mut year_opts_owned: Vec<String> = vec!["Any Year".to_owned()];
    for yr in YEAR_PRESETS {
        year_opts_owned.push(yr.to_string());
    }
    let year_opt_refs: Vec<&str> = year_opts_owned.iter().map(String::as_str).collect();
    let yr_idx = f
        .year
        .and_then(|sel| YEAR_PRESETS.iter().position(|&x| x == sel))
        .map_or(0, |i| i + 1);
    let yr_open = s.ui.open_dropdown_id.as_deref() == Some("browse-year-dd");
    let year_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("browse-year-dd", &year_opt_refs, yr_idx, yr_open)
            .highlighted(s.ui.dropdown_hi)
            .width(dd_w(140.0)),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("browse-year-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("browse-year-dd".to_owned());
                st.ui.dropdown_hi = yr_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            let next = if idx == 0 {
                None
            } else {
                YEAR_PRESETS.get(idx - 1).copied()
            };
            st.dispatch_action(AppAction::SetBrowseYear(next), tx);
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    );

    let row3 = if collapse_primary_dropdowns {
        row()
            .w_full()
            .pt(sp.s3)
            .gap(sp.s2)
            .flex_wrap()
            .center_y()
            .justify_between()
            .child(genres_toggle)
            .child(more_btn)
    } else {
        row()
            .w_full()
            .pt(sp.s3)
            .gap(sp.s2)
            .flex_wrap()
            .center_y()
            .child(genres_toggle)
            .child(year_dd.clone())
            .child(slot_4.clone())
            .child(fmt_dd.clone())
            .child(status_dd.clone())
    };

    let mut deck_body = col().w_full().child(row1).child(row2).child(row3);

    if s.ui.browse_genres_open {
        let mut chip_row = row().w_full().pt(sp.s3).gap(sp.s2).flex_wrap();
        for genre in s.core.available_genres(mt) {
            let active = f.genres.iter().any(|g| g.eq_ignore_ascii_case(&genre));
            let key = format!("browse-genre-{genre}");
            let g_clone = genre.clone();
            chip_row = chip_row.child(button(
                skin,
                ctx,
                ButtonConfig::new(&key, &genre).variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                }),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::ToggleBrowseGenre(g_clone.clone()), tx);
                },
            ));
        }
        deck_body = deck_body.child(chip_row);
    }

    if s.ui.browse_more_open {
        let list_mode_labels: [&str; 3] = [
            BrowseListMode::All.label(),
            BrowseListMode::HideOnList.label(),
            BrowseListMode::OnlyOnList.label(),
        ];
        let lm_idx = BrowseListMode::ALL
            .iter()
            .position(|&x| x == f.list_mode)
            .unwrap_or(0);
        let lm_open = s.ui.open_dropdown_id.as_deref() == Some("browse-lm-dd");
        let list_mode_dd = dropdown_with_highlight(
            skin,
            ctx,
            DropdownConfig::new("browse-lm-dd", &list_mode_labels, lm_idx, lm_open)
                .highlighted(s.ui.dropdown_hi)
                .width(dd_w(180.0)),
            move |st: &mut AppHostState, _tx: &mut Tx| {
                if st.ui.open_dropdown_id.as_deref() == Some("browse-lm-dd") {
                    st.ui.open_dropdown_id = None;
                } else {
                    st.ui.open_dropdown_id = Some("browse-lm-dd".to_owned());
                    st.ui.dropdown_hi = lm_idx;
                }
            },
            |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
            |st: &mut AppHostState, idx, tx: &mut Tx| {
                st.ui.open_dropdown_id = None;
                if let Some(&mode) = BrowseListMode::ALL.get(idx) {
                    st.dispatch_action(AppAction::SetBrowseListMode(mode), tx);
                }
            },
            |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
        );

        let src_idx = f
            .source
            .as_deref()
            .and_then(|sel| SOURCE_KEYS.iter().position(|&x| x.eq_ignore_ascii_case(sel)))
            .map_or(0, |i| i + 1);
        let src_open = s.ui.open_dropdown_id.as_deref() == Some("browse-source-dd");
        let source_dd = dropdown_with_highlight(
            skin,
            ctx,
            DropdownConfig::new("browse-source-dd", &SOURCE_LABELS, src_idx, src_open)
                .highlighted(s.ui.dropdown_hi)
                .width(dd_w(170.0)),
            move |st: &mut AppHostState, _tx: &mut Tx| {
                if st.ui.open_dropdown_id.as_deref() == Some("browse-source-dd") {
                    st.ui.open_dropdown_id = None;
                } else {
                    st.ui.open_dropdown_id = Some("browse-source-dd".to_owned());
                    st.ui.dropdown_hi = src_idx;
                }
            },
            |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
            |st: &mut AppHostState, idx, tx: &mut Tx| {
                st.ui.open_dropdown_id = None;
                let next = if idx == 0 {
                    None
                } else {
                    SOURCE_KEYS.get(idx - 1).map(|&k| k.to_owned())
                };
                st.dispatch_action(AppAction::SetBrowseSource(next), tx);
            },
            |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
        );

        let licensed_sw = switch(
            skin,
            ctx,
            "browse-licensed-sw",
            "Licensed Only",
            f.licensed_only,
            false,
            |st: &mut AppHostState, tx: &mut Tx| {
                let next = !st.core.browse_filters.licensed_only;
                st.dispatch_action(AppAction::SetBrowseLicensedOnly(next), tx);
            },
        );

        let min_score_lbl = if f.min_score > 0 {
            format!("Min Score: {}+", f.min_score)
        } else {
            "Min Score: Any".to_owned()
        };
        let min_score_slider = col()
            .gap(4.0)
            .child(
                text(&min_score_lbl)
                    .single_line()
                    .font(t.label_sm.to_text_style())
                    .color(c.text_muted),
            )
            .child(slider(
                skin,
                ctx,
                "browse-min-score-slider",
                "Minimum score",
                (f.min_score as f32 / 90.0).clamp(0.0, 1.0),
                180.0_f32.min(card_inner_w),
                false,
                |st: &mut AppHostState, val, tx| {
                    let snapped = ((val * 9.0).round() as i32 * 10).clamp(0, 90);
                    if snapped != st.core.browse_filters.min_score {
                        st.dispatch_action(AppAction::SetBrowseMinScore(snapped), tx);
                    }
                },
            ));

        let mut drawer_row = row()
            .w_full()
            .mt(sp.s3)
            .pt(sp.s3)
            .gap(sp.s3)
            .flex_wrap()
            .center_y();
        if collapse_primary_dropdowns {
            drawer_row = drawer_row
                .child(year_dd)
                .child(slot_4)
                .child(fmt_dd)
                .child(status_dd);
        }
        drawer_row = drawer_row.child(source_dd).child(list_mode_dd);
        if mt == MediaType::Anime {
            let c_idx = f
                .country
                .as_deref()
                .and_then(|sel| {
                    COUNTRIES[1..]
                        .iter()
                        .position(|&x| x.eq_ignore_ascii_case(sel))
                })
                .map_or(0, |i| i + 1);
            let c_open = s.ui.open_dropdown_id.as_deref() == Some("browse-country-dd");
            drawer_row = drawer_row.child(dropdown_with_highlight(
                skin,
                ctx,
                DropdownConfig::new("browse-country-dd", &COUNTRIES, c_idx, c_open)
                    .highlighted(s.ui.dropdown_hi)
                    .width(dd_w(155.0)),
                move |st: &mut AppHostState, _tx: &mut Tx| {
                    if st.ui.open_dropdown_id.as_deref() == Some("browse-country-dd") {
                        st.ui.open_dropdown_id = None;
                    } else {
                        st.ui.open_dropdown_id = Some("browse-country-dd".to_owned());
                        st.ui.dropdown_hi = c_idx;
                    }
                },
                |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
                |st: &mut AppHostState, idx, tx: &mut Tx| {
                    st.ui.open_dropdown_id = None;
                    let next = if idx == 0 {
                        None
                    } else {
                        COUNTRIES.get(idx).map(|&s| s.to_owned())
                    };
                    st.dispatch_action(AppAction::SetBrowseCountry(next), tx);
                },
                |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
            ));
        }
        drawer_row = drawer_row.child(licensed_sw).child(min_score_slider);

        let drawer = apply_inset_border_sides(
            drawer_row,
            [b.hairline, 0.0, 0.0, 0.0],
            c.border_subtle,
            ctx.scale_factor,
        );
        deck_body = deck_body.child(drawer);
    }

    let is_default_anime_year = mt == MediaType::Anime && f.year == Some(s.core.today.year);
    let is_default_anime_season =
        mt == MediaType::Anime && f.season == Some(s.core.today.current_season());
    let is_default_anime_status = mt == MediaType::Anime && f.status == Some(MediaStatus::Releasing);
    let hide_default_chips = is_compact || short_landscape;
    let show_year_chip = f.year.is_some() && !(hide_default_chips && is_default_anime_year);
    let show_season_chip = f.season.is_some() && !(hide_default_chips && is_default_anime_season);
    let show_status_chip = f.status.is_some() && !(hide_default_chips && is_default_anime_status);
    let has_visible_chips = !f.query.trim().is_empty()
        || !f.genres.is_empty()
        || show_year_chip
        || show_season_chip
        || f.format.is_some()
        || show_status_chip
        || f.country.is_some()
        || f.source.is_some()
        || f.list_mode != BrowseListMode::All
        || f.licensed_only
        || f.min_score > 0;

    if has_visible_chips {
        let mut active_row = row().w_full().pt(sp.s3).gap(sp.s2).flex_wrap().center_y();
        if !f.query.trim().is_empty() {
            let lbl = format!("Query: {} ×", f.query.trim());
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-query", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.ui.browse_search_edit.text.clear();
                    st.dispatch_action(AppAction::SetBrowseQuery(String::new()), tx);
                },
            ));
        }
        for g in &f.genres {
            let lbl = format!("Genre: {g} ×");
            let key = format!("chip-genre-{g}");
            let g_clone = g.clone();
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new(&key, &lbl).variant(ButtonVariant::Secondary),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::ToggleBrowseGenre(g_clone.clone()), tx);
                },
            ));
        }
        if show_year_chip
            && let Some(yr) = f.year
        {
            let lbl = format!("Year: {yr} ×");
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-year", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseYear(None), tx);
                },
            ));
        }
        if show_season_chip
            && let Some(sn) = f.season
        {
            let lbl = format!("Season: {} ×", title_case_season(sn));
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-season", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseSeason(None), tx);
                },
            ));
        }
        if let Some(fmt) = f.format {
            let lbl = format!("Format: {} ×", format_label_readable(fmt));
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-format", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseFormat(None), tx);
                },
            ));
        }
        if show_status_chip
            && let Some(st_val) = f.status
        {
            let lbl = format!("Status: {} ×", status_filter_label(st_val));
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-status", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseStatus(None), tx);
                },
            ));
        }
        if let Some(country) = &f.country {
            let lbl = format!("Country: {country} ×");
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-country", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseCountry(None), tx);
                },
            ));
        }
        if let Some(source) = &f.source {
            let lbl = format!("Source: {} ×", source_label(source));
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-source", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseSource(None), tx);
                },
            ));
        }
        if f.list_mode != BrowseListMode::All {
            let lbl = format!("{} ×", f.list_mode.label());
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-list-mode", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseListMode(BrowseListMode::All), tx);
                },
            ));
        }
        if f.licensed_only {
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-licensed", "Licensed Only ×")
                    .variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseLicensedOnly(false), tx);
                },
            ));
        }
        if f.min_score > 0 {
            let lbl = format!("Min Score: {}+ ×", f.min_score);
            active_row = active_row.child(button(
                skin,
                ctx,
                ButtonConfig::new("chip-min-score", &lbl).variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::SetBrowseMinScore(0), tx);
                },
            ));
        }
        active_row = active_row.child(button(
            skin,
            ctx,
            ButtonConfig::new("browse-clear-all", "Clear All").variant(ButtonVariant::Ghost),
            |st: &mut AppHostState, tx: &mut Tx| {
                st.ui.browse_search_edit.text.clear();
                st.dispatch_action(AppAction::ClearBrowseFilters, tx);
            },
        ));
        deck_body = deck_body.child(active_row);
    }

    let deck = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        deck_body,
    );

    let grid_section = if filtered.is_empty() {
        empty_state(
            skin,
            ctx,
            "browse-empty-clear",
            "∅",
            "No matching titles",
            "Try clearing one or more active filters.",
            "Clear All",
            |st: &mut AppHostState, tx: &mut Tx| {
                st.ui.browse_search_edit.text.clear();
                st.dispatch_action(AppAction::ClearBrowseFilters, tx);
            },
        )
    } else {
        let card_pad = if is_compact { sp.s2 } else { sp.s3 };
        // Strict {1, 2, 3, 4, 6} columns match `BROWSE_PER_PAGE = 24` with zero orphan rows!
        let (cols, _col_w, gap, art_h) =
            responsive_poster_grid_metrics(avail_w, bp, ctx.viewport_size.1, card_pad);
        let cards: Vec<El> = filtered
            .into_iter()
            .map(|m| {
                poster_card_sized_with_cover(
                    skin,
                    ctx,
                    m,
                    s.core.settings.title_lang,
                    PosterCardMode::Browse,
                    art_h,
                    card_pad,
                    s.ui.cover_images.get(&m.id),
                )
            })
            .collect();
        poster_grid(cols, gap, cards)
    };

    let pager = pager_footer(
        skin,
        ctx,
        bp,
        avail_w,
        "browse-pager",
        page_info,
        animo_core::BROWSE_PER_PAGE,
        |st: &mut AppHostState, page, tx| {
            st.dispatch_action(AppAction::SetBrowsePage(page), tx);
        },
    );

    let footer_text = if s.core.browse_live_active {
        format!(
            "Page {} of {} · {} per page · API quota {}/{} remaining",
            page_info.current_page,
            page_info.last_page,
            animo_core::BROWSE_PER_PAGE,
            s.core.rate_limit.remaining,
            s.core.rate_limit.limit
        )
    } else if s.core.browse_loading {
        "Fetching page from AniList...".to_owned()
    } else {
        "Showing offline sample page. Live AniList pages load automatically when online.".to_owned()
    };

    let footer_el = apply_inset_border_sides(
        el().w_full().pt(sp.s2).pb(sp.s1).child(
            text(&footer_text)
                .wrap()
                .font(t.body_sm.to_text_style())
                .color(c.text_muted),
        ),
        [b.hairline, 0.0, 0.0, 0.0],
        c.border_subtle,
        ctx.scale_factor,
    );

    col()
        .w_full()
        .gap(if is_compact { sp.s3 } else { sp.s4 })
        .child(deck)
        .child(el().w_full().child(grid_section))
        .child(pager)
        .child(footer_el)
}
