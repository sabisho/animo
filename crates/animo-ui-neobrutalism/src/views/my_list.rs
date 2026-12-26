//! Screen 1: `My List` (`route_key: "my_list"`).
//!
//! Unified Catalog Control Deck (`ANIME | MANGA`, airing badge, `Add Title`, status rail,
//! persistent search field + clear `×`, sort dropdown) above an auto-reflowing poster grid.

use animo_core::helpers::status_text;
use animo_core::{
    AppAction, FocusSlot, LIST_PER_PAGE, ListSort, ListStatus, MediaType, Overlay, Route,
};
use neo_brutalism_rune::{
    BadgeTone, Breakpoint, ButtonConfig, ButtonVariant, CardConfig, DropdownConfig,
    SearchInputConfig, Skin, ThemeContext, apply_inset_border_sides, badge, button, card,
    dropdown_with_highlight, empty_state, search_input, tabs, tabs_scrollable,
};
use rune::{El, Tx, col, el, row};

use crate::components::{
    PosterCardMode, pager_footer, poster_card_sized_with_cover, poster_grid,
    responsive_poster_grid_metrics,
};
use crate::shell::AppHostState;
use crate::theme::content_grid_width_dp;

pub fn my_list_view(s: &AppHostState, skin: &dyn Skin, ctx: ThemeContext, bp: Breakpoint) -> El {
    let c = skin.colors();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let is_compact = bp == Breakpoint::Compact;
    let mt = s.core.list_media_type;

    let type_idx = usize::from(mt == MediaType::Manga);
    let type_tabs = tabs(
        skin,
        ctx,
        "list-type-tabs",
        &["Anime", "Manga"],
        type_idx,
        |st: &mut AppHostState, idx, tx| {
            let next = if idx == 1 {
                MediaType::Manga
            } else {
                MediaType::Anime
            };
            st.dispatch_action(AppAction::SetListMediaType(next), tx);
        },
    );

    let mut row1_left = row().gap(sp.s3).center_y().flex_wrap().child(type_tabs);
    if mt == MediaType::Anime && !is_compact {
        let airing = s.core.airing_tracked_count(MediaType::Anime);
        if airing > 0 {
            row1_left = row1_left.child(badge(
                skin,
                ctx,
                &format!("{airing} Airing"),
                BadgeTone::Secondary,
            ));
        }
    }

    let add_btn = button(
        skin,
        ctx,
        ButtonConfig::new("list-add-title", if is_compact { "Add" } else { "Add Title" })
            .variant(ButtonVariant::Primary),
        |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(
                AppAction::OpenOverlay {
                    overlay: Overlay::CatalogSearch,
                    return_focus: Some(FocusSlot::Custom("list-add-title")),
                },
                tx,
            );
        },
    );

    let row1 = row()
        .w_full()
        .pb(sp.s3)
        .gap(sp.s2)
        .center_y()
        .justify_between()
        .child(row1_left)
        .child(add_btn);

    let status_counts = s.core.list_status_counts(mt);
    let status_labels_owned: Vec<String> = ListStatus::TABS
        .iter()
        .enumerate()
        .map(|(i, &st)| format!("{} ({})", status_text(st, mt), status_counts[i]))
        .collect();
    let status_label_refs: Vec<&str> = status_labels_owned.iter().map(String::as_str).collect();
    let active_status_idx = ListStatus::TABS
        .iter()
        .position(|&st| st == s.core.list_status)
        .unwrap_or(0);

    let avail_w = content_grid_width_dp(ctx, bp, s.ui.sidebar_collapsed, s.ui.sidebar_width_dp);
    let status_strip = if avail_w < 780.0 {
        tabs_scrollable(
            skin,
            ctx,
            "list-status-tabs",
            &status_label_refs,
            active_status_idx,
            |st: &mut AppHostState, idx, tx| {
                if let Some(&next) = ListStatus::TABS.get(idx) {
                    st.dispatch_action(AppAction::SetListStatus(next), tx);
                }
            },
        )
    } else {
        tabs(
            skin,
            ctx,
            "list-status-tabs",
            &status_label_refs,
            active_status_idx,
            |st: &mut AppHostState, idx, tx| {
                if let Some(&next) = ListStatus::TABS.get(idx) {
                    st.dispatch_action(AppAction::SetListStatus(next), tx);
                }
            },
        )
    };

    let row2 = apply_inset_border_sides(
        el().w_full().py(sp.s3).child(status_strip),
        [b.hairline, 0.0, b.hairline, 0.0],
        c.border_subtle,
        ctx.scale_factor,
    );

    let has_query = !s.core.list_query.trim().is_empty();
    let search_placeholder = if bp != Breakpoint::Expanded {
        "Search library..."
    } else {
        "Filter your list (title, studio, genre)..."
    };
    let search_el = search_input(
        skin,
        ctx,
        SearchInputConfig::new(
            "list-search-input",
            "list-search-clear",
            search_placeholder,
            has_query,
        ),
        &s.ui.list_search_edit,
        |st: &mut AppHostState| &mut st.ui.list_search_edit,
        |st: &mut AppHostState, tx: &mut Tx| {
            st.ui.list_search_edit.text.clear();
            st.dispatch_action(AppAction::SetListQuery(String::new()), tx);
        },
    );

    let sort_labels: [&str; 3] = [
        ListSort::Updated.label(),
        ListSort::Score.label(),
        ListSort::Title.label(),
    ];
    let sort_idx = ListSort::ALL
        .iter()
        .position(|&x| x == s.core.list_sort)
        .unwrap_or(0);
    let sort_open = s.ui.open_dropdown_id.as_deref() == Some("list-sort-dd");
    let card_inner_w = (avail_w - sp.s4 * 2.0 - 8.0).max(160.0);
    let sort_w = if is_compact {
        card_inner_w
    } else {
        190.0_f32.min(card_inner_w)
    };
    let sort_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("list-sort-dd", &sort_labels, sort_idx, sort_open)
            .highlighted(s.ui.dropdown_hi)
            .width(sort_w),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("list-sort-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("list-sort-dd".to_owned());
                st.ui.dropdown_hi = sort_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| {
            st.ui.dropdown_hi = hi;
        },
        |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            if let Some(&sort) = ListSort::ALL.get(idx) {
                st.dispatch_action(AppAction::SetListSort(sort), tx);
            }
        },
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
        },
    );

    let row3 = if is_compact {
        col().w_full().pt(sp.s3).gap(sp.s2).child(search_el).child(sort_dd)
    } else {
        row()
            .w_full()
            .pt(sp.s3)
            .gap(sp.s3)
            .center_y()
            .child(el().grow(1.0).min_w(0.0).child(search_el))
            .child(sort_dd)
    };

    let deck = card(
        skin,
        ctx,
        CardConfig::default_card(skin).padding(sp.s4),
        col().w_full().child(row1).child(row2).child(row3),
    );

    let (page_items, page_info) = s.core.current_list_page_items();
    let grid_section = if page_items.is_empty() {
        let heading = format!(
            "Nothing in {} yet",
            status_text(s.core.list_status, mt)
        );
        if has_query {
            empty_state(
                skin,
                ctx,
                "list-empty-clear",
                "∅",
                &heading,
                "No entries match your current search query.",
                "Clear Filter",
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.ui.list_search_edit.text.clear();
                    st.dispatch_action(AppAction::SetListQuery(String::new()), tx);
                },
            )
        } else {
            empty_state(
                skin,
                ctx,
                "list-empty-browse",
                "+",
                &heading,
                "Add titles from Browse or search the catalog.",
                "Browse Catalog",
                |st: &mut AppHostState, tx: &mut Tx| {
                    let cur_y = st.ui.scroll.offset_y;
                    st.dispatch_action(
                        AppAction::NavigateTopLevel {
                            route: Route::Browse,
                            current_scroll_y: cur_y,
                        },
                        tx,
                    );
                },
            )
        }
    } else {
        let card_pad = if is_compact { sp.s2 } else { sp.s3 };
        let (cols, _col_w, gap, art_h) =
            responsive_poster_grid_metrics(avail_w, bp, ctx.viewport_size.1, card_pad);
        let cards: Vec<El> = page_items
            .into_iter()
            .map(|m| {
                poster_card_sized_with_cover(
                    skin,
                    ctx,
                    m,
                    s.core.settings.title_lang,
                    PosterCardMode::List,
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
        "list-pager",
        page_info,
        LIST_PER_PAGE,
        |st: &mut AppHostState, page, tx| {
            st.dispatch_action(AppAction::SetListPage(page), tx);
        },
    );

    col()
        .w_full()
        .gap(sp.s4)
        .child(deck)
        .child(grid_section)
        .child(pager)
}
