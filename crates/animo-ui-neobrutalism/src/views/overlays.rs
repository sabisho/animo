//! Overlays: `CatalogSearch` (anime & manga ONLY — no jump-to-screen palette!) and `EditEntry`
//! (`modal_with_return` on desktop/medium, `bottom_sheet_with_return` on compact).

use animo_core::helpers::{format_card_meta, format_score, preferred_title, status_text, total_of, unit_label};
use animo_core::{AppAction, ListStatus, MediaType, Route};
use neo_brutalism_rune::{
    Breakpoint, ButtonConfig, ButtonVariant, CalendarViewMode, DatePickerConfig,
    DatePickerSelection, DropdownConfig, ElevationTier, NumericStepperConfig, PressConfig,
    SearchInputConfig, ShadowPolarity, Skin, TextInputConfig, ThemeContext,
    apply_inset_border_sides, bottom_sheet_with_return, button, date_picker,
    dropdown_with_highlight, lightbox_with_return, modal_with_return, numeric_stepper,
    pressable_surface_native, search_input, shadow_gutter_dp, switch, tabs, text_input,
    tonal_hover_surface,
};
use rune::{El, ScrollSpec, SurfaceFit, Tx, col, el, row, text};

use crate::shell::{AppHostState, EditDateTarget};
use crate::theme::{
    SCORE_PRESETS, focus_slot_key, from_calendar_date, score_preset_index, static_focus_slot_key,
    to_calendar_date,
};

pub fn catalog_search_overlay(
    s: &AppHostState,
    skin: &dyn Skin,
    ctx: ThemeContext,
    is_compact: bool,
) -> El {
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let b = skin.border_widths();
    let return_key = s
        .core
        .overlay_return_focus
        .map(focus_slot_key)
        .unwrap_or_else(|| "topbar-search".to_owned());

    let type_idx = match s.core.catalog_search_type {
        None => 0,
        Some(MediaType::Anime) => 1,
        Some(MediaType::Manga) => 2,
    };
    let type_tabs = tabs(
        skin,
        ctx,
        "catalog-search-type",
        &["All", "Anime", "Manga"],
        type_idx,
        |st: &mut AppHostState, idx, tx| {
            let next = match idx {
                1 => Some(MediaType::Anime),
                2 => Some(MediaType::Manga),
                _ => None,
            };
            st.dispatch_action(AppAction::SetCatalogSearchType(next), tx);
        },
    );

    let has_q = !s.core.catalog_search_query.trim().is_empty();
    let search_bar = search_input(
        skin,
        ctx,
        SearchInputConfig::new(
            "catalog-search-input",
            "catalog-search-clear",
            "Search anime or manga...",
            has_q,
        ),
        &s.ui.catalog_search_edit,
        |st: &mut AppHostState| &mut st.ui.catalog_search_edit,
        |st: &mut AppHostState, tx: &mut Tx| {
            st.ui.catalog_search_edit.text.clear();
            st.dispatch_action(AppAction::SetCatalogSearchQuery(String::new()), tx);
        },
    );

    let results = s.core.catalog_search_results();
    let mut list_col = col().w_full();
    if results.is_empty() {
        list_col = list_col.child(
            el().w_full().py(sp.s5).center().child(
                text("No matching anime or manga")
                    .font(t.body_md.to_text_style())
                    .color(c.text_muted),
            ),
        );
    } else {
        for m in results {
            let id = m.id;
            let title = preferred_title(m, s.core.settings.title_lang);
            let meta = format_card_meta(m, m.list_entry.is_some());
            let row_key = format!("catalog-hit-{id}");
            let mut face = col()
                .w_full()
                .min_w(0.0)
                .clip_x()
                .px(sp.s3)
                .py(sp.s3)
                .gap(2.0)
                .fill(c.surface_card)
                .child(
                    text(title)
                        .w_full()
                        .min_w(0.0)
                        .wrap()
                        .max_lines(2)
                        .font(t.label_md.to_text_style())
                        .color(c.text_primary),
                )
                .child(
                    el().w_full().min_w(0.0).clip_x().child(
                        text(meta)
                            .single_line()
                            .font(t.body_sm.to_text_style())
                            .color(c.text_muted),
                    ),
                );
            if ctx.allow_hover_lift() {
                face = face.group_fill(tonal_hover_surface(skin));
            }
            let hit = pressable_surface_native(
                skin,
                ctx,
                PressConfig::new(&row_key)
                    .label(title)
                    .tier(ElevationTier::Tier0)
                    .polarity(ShadowPolarity::Neutral),
                apply_inset_border_sides(
                    face,
                    [0.0, 0.0, b.hairline, 0.0],
                    c.border_subtle,
                    ctx.scale_factor,
                ),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    let cur_y = st.ui.scroll.offset_y;
                    st.dispatch_action(AppAction::CloseOverlay, tx);
                    st.dispatch_action(
                        AppAction::OpenDossier {
                            route: Route::Detail { media_id: id },
                            current_scroll_y: cur_y,
                        },
                        tx,
                    );
                },
            );
            list_col = list_col.child(hit);
        }
    }

    let max_list_h = if ctx.viewport_size.1 <= 620.0 {
        180.0
    } else {
        320.0
    };
    let body = col()
        .w_full()
        .gap(sp.s3)
        .child(type_tabs)
        .child(search_bar)
        .child(
            col()
                .key("catalog-search-results")
                .w_full()
                .max_h(max_list_h)
                .min_h(0.0)
                .shrink()
                .scroll(ScrollSpec { stick_bottom: false })
                .child(list_col),
        );

    if is_compact {
        bottom_sheet_with_return(
            skin,
            ctx,
            "catalog-search-sheet",
            "Search AniList",
            body,
            Some(&return_key),
            |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::CloseOverlay, tx);
            },
        )
    } else {
        let footer = button(
            skin,
            ctx,
            ButtonConfig::new("catalog-search-close", "Close").variant(ButtonVariant::Secondary),
            |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::CloseOverlay, tx);
            },
        );
        let modal_w = (ctx.viewport_size.0 - 48.0).clamp(240.0, 560.0);
        let static_ret = s
            .core
            .overlay_return_focus
            .and_then(static_focus_slot_key)
            .or(Some("topbar-search"));
        modal_with_return(
            skin,
            ctx,
            "catalog-search-modal",
            "Search AniList",
            body,
            Some(footer),
            modal_w,
            static_ret,
            |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::CloseOverlay, tx);
            },
        )
    }
}

pub fn edit_entry_overlay(
    s: &AppHostState,
    skin: &dyn Skin,
    ctx: ThemeContext,
    is_compact: bool,
) -> Option<(El, Option<El>)> {
    let draft = s.core.edit_draft.as_ref()?;
    let media = s.core.find_media(draft.media_id)?;
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let title = preferred_title(media, s.core.settings.title_lang);
    let max = total_of(media);
    let unit = unit_label(media.media_type);
    let return_key = s
        .core
        .overlay_return_focus
        .map(focus_slot_key)
        .unwrap_or_else(|| format!("edit-card-{}", media.id));

    let status_labels: Vec<&str> = ListStatus::TABS
        .iter()
        .map(|&st| status_text(st, media.media_type))
        .collect();
    let status_idx = ListStatus::TABS
        .iter()
        .position(|&st| st == draft.status)
        .unwrap_or(0);
    let status_open = s.ui.open_dropdown_id.as_deref() == Some("edit-status-dd");
    let modal_w = (ctx.viewport_size.0 - 48.0).clamp(240.0, 560.0);
    let sheet_inner_w = (ctx.viewport_size.0 - sp.s4 * 2.0 - 16.0).clamp(160.0, 420.0);
    let status_dd_w = if is_compact {
        sheet_inner_w
    } else {
        ((modal_w - sp.s4 * 2.0 - sp.s3) * 0.55).clamp(160.0, 260.0)
    };
    let score_dd_w = if is_compact {
        sheet_inner_w
    } else {
        ((modal_w - sp.s4 * 2.0 - sp.s3) * 0.45).clamp(140.0, 200.0)
    };
    let status_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("edit-status-dd", &status_labels, status_idx, status_open)
            .label("Status")
            .highlighted(s.ui.dropdown_hi)
            .width(status_dd_w),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("edit-status-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("edit-status-dd".to_owned());
                st.ui.dropdown_hi = status_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            if let (Some(mut d), Some(&next_status)) =
                (st.core.edit_draft.clone(), ListStatus::TABS.get(idx))
            {
                d.status = next_status;
                st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
            }
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    );

    let score_labels_owned: Vec<String> = SCORE_PRESETS
        .iter()
        .map(|&val| format_score(val, s.core.settings.score_format))
        .collect();
    let score_label_refs: Vec<&str> = score_labels_owned.iter().map(String::as_str).collect();
    let score_idx = score_preset_index(draft.score);
    let score_open = s.ui.open_dropdown_id.as_deref() == Some("edit-score-dd");
    let score_dd = dropdown_with_highlight(
        skin,
        ctx,
        DropdownConfig::new("edit-score-dd", &score_label_refs, score_idx, score_open)
            .label("Score")
            .highlighted(s.ui.dropdown_hi)
            .width(score_dd_w),
        move |st: &mut AppHostState, _tx: &mut Tx| {
            if st.ui.open_dropdown_id.as_deref() == Some("edit-score-dd") {
                st.ui.open_dropdown_id = None;
            } else {
                st.ui.open_dropdown_id = Some("edit-score-dd".to_owned());
                st.ui.dropdown_hi = score_idx;
            }
        },
        |st: &mut AppHostState, hi, _tx: &mut Tx| st.ui.dropdown_hi = hi,
        |st: &mut AppHostState, idx, tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            if let (Some(mut d), Some(&next_score)) =
                (st.core.edit_draft.clone(), SCORE_PRESETS.get(idx))
            {
                d.score = next_score;
                st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
            }
        },
        |st: &mut AppHostState, _tx: &mut Tx| st.ui.open_dropdown_id = None,
    );

    let stepper = numeric_stepper(
        skin,
        ctx,
        NumericStepperConfig::new("edit-progress", draft.progress, max, unit),
        |st: &mut AppHostState, tx: &mut Tx| {
            if let Some(mut d) = st.core.edit_draft.clone() {
                d.progress = (d.progress - 1).max(0);
                st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
            }
        },
        move |st: &mut AppHostState, tx: &mut Tx| {
            if let Some(mut d) = st.core.edit_draft.clone() {
                d.progress = match max {
                    Some(limit) => (d.progress + 1).min(limit),
                    None => d.progress + 1,
                };
                st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
            }
        },
    );

    let bp = if is_compact {
        Breakpoint::Compact
    } else {
        Breakpoint::Expanded
    };
    let today_cal = to_calendar_date(s.core.today);
    let (start_vis_y, start_vis_m) = s.ui.edit_start_date_ym;
    let (finish_vis_y, finish_vis_m) = s.ui.edit_finish_date_ym;

    let volumes_row = (media.media_type == MediaType::Manga).then(|| {
        let vol_max = media.volumes;
        numeric_stepper(
            skin,
            ctx,
            NumericStepperConfig::new("edit-volumes", draft.progress_volumes, vol_max, "VOL"),
            |st: &mut AppHostState, tx: &mut Tx| {
                if let Some(mut d) = st.core.edit_draft.clone() {
                    d.progress_volumes = (d.progress_volumes - 1).max(0);
                    st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
                }
            },
            move |st: &mut AppHostState, tx: &mut Tx| {
                if let Some(mut d) = st.core.edit_draft.clone() {
                    d.progress_volumes = match vol_max {
                        Some(limit) => (d.progress_volumes + 1).min(limit),
                        None => d.progress_volumes + 1,
                    };
                    st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
                }
            },
        )
    });

    let repeat_label = if media.media_type == MediaType::Manga {
        "Rereads"
    } else {
        "Rewatches"
    };
    let repeat_stepper = col()
        .gap(4.0)
        .child(
            text(t.label_sm.format_text(repeat_label))
                .font(t.label_sm.to_text_style())
                .color(c.text_muted),
        )
        .child(numeric_stepper(
            skin,
            ctx,
            NumericStepperConfig::new("edit-repeat", draft.repeat, Some(99), "×"),
            |st: &mut AppHostState, tx: &mut Tx| {
                if let Some(mut d) = st.core.edit_draft.clone() {
                    d.repeat = (d.repeat - 1).max(0);
                    st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
                }
            },
            |st: &mut AppHostState, tx: &mut Tx| {
                if let Some(mut d) = st.core.edit_draft.clone() {
                    d.repeat = (d.repeat + 1).min(99);
                    st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
                }
            },
        ));

    let start_open = s.ui.edit_date_picker_open == Some(EditDateTarget::Start);
    let start_sel = match draft.started_at {
        Some(d) => DatePickerSelection::Single(to_calendar_date(d)),
        None => DatePickerSelection::None,
    };
    let (start_trigger, start_popover) = date_picker(
        skin,
        ctx,
        DatePickerConfig::new(
            "edit-start-date",
            start_sel,
            start_vis_y,
            start_vis_m,
            today_cal,
            start_open,
            bp,
        )
        .label("Start Date")
        .view_mode(s.ui.edit_start_date_mode),
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            st.ui.edit_date_picker_open =
                if st.ui.edit_date_picker_open == Some(EditDateTarget::Start) {
                    None
                } else {
                    if let Some(d) = st.core.edit_draft.as_ref().and_then(|x| x.started_at) {
                        st.ui.edit_start_date_ym = (d.year, d.month);
                    }
                    st.ui.edit_start_date_mode = CalendarViewMode::Days;
                    Some(EditDateTarget::Start)
                };
        },
        |st: &mut AppHostState, date, tx: &mut Tx| {
            st.ui.edit_date_picker_open = None;
            if let Some(mut d) = st.core.edit_draft.clone() {
                d.started_at = Some(from_calendar_date(date));
                st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
            }
        },
        |st: &mut AppHostState, y, m, _tx: &mut Tx| {
            st.ui.edit_start_date_ym = (y, m);
        },
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.edit_start_date_mode = match st.ui.edit_start_date_mode {
                CalendarViewMode::Days => CalendarViewMode::Months,
                CalendarViewMode::Months => CalendarViewMode::Days,
            };
        },
    );

    let finish_open = s.ui.edit_date_picker_open == Some(EditDateTarget::Completed);
    let finish_sel = match draft.completed_at {
        Some(d) => DatePickerSelection::Single(to_calendar_date(d)),
        None => DatePickerSelection::None,
    };
    let (finish_trigger, finish_popover) = date_picker(
        skin,
        ctx,
        DatePickerConfig::new(
            "edit-finish-date",
            finish_sel,
            finish_vis_y,
            finish_vis_m,
            today_cal,
            finish_open,
            bp,
        )
        .label("Finish Date")
        .view_mode(s.ui.edit_finish_date_mode),
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.open_dropdown_id = None;
            st.ui.edit_date_picker_open =
                if st.ui.edit_date_picker_open == Some(EditDateTarget::Completed) {
                    None
                } else {
                    if let Some(d) = st.core.edit_draft.as_ref().and_then(|x| x.completed_at) {
                        st.ui.edit_finish_date_ym = (d.year, d.month);
                    }
                    st.ui.edit_finish_date_mode = CalendarViewMode::Days;
                    Some(EditDateTarget::Completed)
                };
        },
        |st: &mut AppHostState, date, tx: &mut Tx| {
            st.ui.edit_date_picker_open = None;
            if let Some(mut d) = st.core.edit_draft.clone() {
                d.completed_at = Some(from_calendar_date(date));
                st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
            }
        },
        |st: &mut AppHostState, y, m, _tx: &mut Tx| {
            st.ui.edit_finish_date_ym = (y, m);
        },
        |st: &mut AppHostState, _tx: &mut Tx| {
            st.ui.edit_finish_date_mode = match st.ui.edit_finish_date_mode {
                CalendarViewMode::Days => CalendarViewMode::Months,
                CalendarViewMode::Months => CalendarViewMode::Days,
            };
        },
    );

    let active_popover = start_popover.or(finish_popover);
    let mut start_col = col().gap(4.0).child(start_trigger);
    if draft.started_at.is_some() {
        start_col = start_col.child(button(
            skin,
            ctx,
            ButtonConfig::new("edit-clear-start", "Clear").variant(ButtonVariant::Ghost),
            |st: &mut AppHostState, tx: &mut Tx| {
                if let Some(mut d) = st.core.edit_draft.clone() {
                    d.started_at = None;
                    st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
                }
            },
        ));
    }
    let mut finish_col = col().gap(4.0).child(finish_trigger);
    if draft.completed_at.is_some() {
        finish_col = finish_col.child(button(
            skin,
            ctx,
            ButtonConfig::new("edit-clear-finish", "Clear").variant(ButtonVariant::Ghost),
            |st: &mut AppHostState, tx: &mut Tx| {
                if let Some(mut d) = st.core.edit_draft.clone() {
                    d.completed_at = None;
                    st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
                }
            },
        ));
    }

    let dates_row = if is_compact {
        col().w_full().gap(sp.s2).child(start_col).child(finish_col)
    } else {
        row().w_full().gap(sp.s3).flex_wrap().child(start_col).child(finish_col)
    };

    let private_sw = switch(
        skin,
        ctx,
        "edit-private-sw",
        "Private Entry",
        draft.private,
        false,
        |st: &mut AppHostState, tx: &mut Tx| {
            if let Some(mut d) = st.core.edit_draft.clone() {
                d.private = !d.private;
                st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
            }
        },
    );

    let notes_field = text_input(
        skin,
        ctx,
        TextInputConfig::new("edit-notes-input", "Optional personal notes...")
            .label("Notes")
            .multiline(true),
        &s.ui.edit_notes_edit,
        |st: &mut AppHostState| &mut st.ui.edit_notes_edit,
    );

    let media_id = media.id;
    let is_new = draft.is_new;
    let mut body = col()
        .w_full()
        .gap(sp.s3)
        .child(
            text(title)
                .wrap()
                .font(t.heading_2.to_text_style())
                .color(c.text_primary),
        )
        .child(
            if is_compact {
                col().w_full().gap(sp.s2).child(status_dd).child(score_dd)
            } else {
                row().w_full().gap(sp.s3).child(status_dd).child(score_dd)
            },
        )
        .child(stepper);
    if let Some(vol_el) = volumes_row {
        body = body.child(vol_el);
    }
    body = body
        .child(repeat_stepper)
        .child(dates_row)
        .child(private_sw)
        .child(notes_field);

    let actions = {
        let mut group = row().gap(sp.s2).flex_wrap().center_y();
        group = group
            .child(button(
                skin,
                ctx,
                ButtonConfig::new("edit-cancel-btn", "Cancel").variant(ButtonVariant::Secondary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::CloseOverlay, tx);
                },
            ))
            .child(button(
                skin,
                ctx,
                ButtonConfig::new("edit-save-btn", "Save Entry").variant(ButtonVariant::Primary),
                |st: &mut AppHostState, tx: &mut Tx| {
                    if let Some(mut d) = st.core.edit_draft.clone() {
                        d.notes = st.ui.edit_notes_edit.text.clone();
                        st.dispatch_action(AppAction::UpdateEditDraft(d), tx);
                    }
                    st.dispatch_action(AppAction::SaveEditEntry, tx);
                },
            ));
        let mut bar = row().w_full().gap(sp.s2).justify_between().center_y().flex_wrap();
        if !is_new {
            bar = bar.child(button(
                skin,
                ctx,
                ButtonConfig::new("edit-remove-btn", "Remove")
                    .variant(ButtonVariant::Destructive),
                move |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::RemoveEntry { media_id }, tx);
                },
            ));
        }
        bar.child(group)
    };

    if is_compact {
        Some((
            bottom_sheet_with_return(
                skin,
                ctx,
                "edit-entry-sheet",
                "Edit Entry",
                col().w_full().gap(sp.s3).child(body).child(actions),
                Some(&return_key),
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::CloseOverlay, tx);
                },
            ),
            active_popover,
        ))
    } else {
        // `modal_with_return` requires `&'static str`; dynamic `EditCard(id)` slots are restored
        // via `AppEffect::RestoreFocus` without leaking heap memory.
        let static_ret = s.core.overlay_return_focus.and_then(static_focus_slot_key);
        Some((
            modal_with_return(
                skin,
                ctx,
                "edit-entry-modal",
                "Edit Entry",
                body,
                Some(actions),
                modal_w,
                static_ret,
                |st: &mut AppHostState, tx: &mut Tx| {
                    st.dispatch_action(AppAction::CloseOverlay, tx);
                },
            ),
            active_popover,
        ))
    }
}

/// Confirmation dialog before deleting a custom list in `Settings -> Lists & Scoring`.
pub fn confirm_delete_list_overlay(
    s: &AppHostState,
    index: usize,
    skin: &dyn Skin,
    ctx: ThemeContext,
    is_compact: bool,
) -> Option<El> {
    let list = s.core.custom_lists.get(index)?;
    let c = skin.colors();
    let t = skin.typography();
    let sp = skin.spacing();
    let body = text(format!("Delete custom list \"{}\"? This cannot be undone.", list.name))
        .wrap()
        .font(t.body_md.to_text_style())
        .color(c.text_primary);
    let actions = row()
        .w_full()
        .gap(sp.s2)
        .justify_end()
        .child(button(
            skin,
            ctx,
            ButtonConfig::new("confirm-cancel-btn", "Cancel").variant(ButtonVariant::Secondary),
            |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::CloseOverlay, tx);
            },
        ))
        .child(button(
            skin,
            ctx,
            ButtonConfig::new("confirm-delete-btn", "Delete").variant(ButtonVariant::Destructive),
            move |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::ConfirmDeleteCustomList { index }, tx);
            },
        ));
    let return_key = s.core.overlay_return_focus.map(focus_slot_key);
    let return_ref = return_key.as_deref();
    if is_compact {
        Some(bottom_sheet_with_return(
            skin,
            ctx,
            "confirm-delete-sheet",
            "Confirm Delete",
            col().w_full().gap(sp.s3).child(body).child(actions),
            return_ref,
            |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::CloseOverlay, tx);
            },
        ))
    } else {
        let confirm_w = (ctx.viewport_size.0 - 48.0).clamp(240.0, 440.0);
        let static_ret = s.core.overlay_return_focus.and_then(static_focus_slot_key);
        Some(modal_with_return(
            skin,
            ctx,
            "confirm-delete-modal",
            "Confirm Delete",
            body,
            Some(actions),
            confirm_w,
            static_ret,
            |st: &mut AppHostState, tx: &mut Tx| {
                st.dispatch_action(AppAction::CloseOverlay, tx);
            },
        ))
    }
}

/// Full-viewport Neo-Brutalist cover artwork lightbox built on `lightbox_with_return`
/// (`modal_trap`, `a11y_modal`, `>= 24dp` safe margin + `Tier 4` gutter, single overlay border,
/// `Escape` dismissal, and `focus_return("detail-cover-btn")`).
pub fn cover_lightbox_overlay(
    s: &AppHostState,
    media_id: i32,
    skin: &dyn Skin,
    ctx: ThemeContext,
) -> Option<El> {
    let media = s.core.find_media(media_id)?;
    let c = skin.colors();
    let lg = shadow_gutter_dp(skin, ElevationTier::Tier4);
    let max_h = (ctx.viewport_size.1 - 48.0 - lg).clamp(160.0, 742.0);
    let max_w = (ctx.viewport_size.0 - 48.0 - lg).clamp(160.0, 540.0);
    // Preserve exact 2:3 portrait ratio without ever clipping vertically or horizontally.
    let frame_h = max_h.min(max_w * 1.5);
    let frame_w = (frame_h / 1.5).min(max_w);

    let art_el = if let Some(img) = s.ui.cover_images.get(&media_id)
        && img.size().is_some()
    {
        el().size(frame_w, frame_h)
            .fill(c.surface_subtle)
            .child(
                el().absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .pixels_fit(img.pixels(), SurfaceFit::Fit),
            )
    } else {
        crate::components::poster_artwork_borderless(skin, ctx, media, frame_w, frame_h, None)
    };

    Some(lightbox_with_return(
        skin,
        ctx,
        "cover-lightbox",
        art_el,
        Some("detail-cover-btn"),
        |st: &mut AppHostState, tx: &mut Tx| {
            st.dispatch_action(AppAction::CloseOverlay, tx);
        },
    ))
}
