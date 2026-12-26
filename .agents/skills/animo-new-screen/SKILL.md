---
name: animo-new-screen
description: Add, modify, or remove a route, screen, dossier view, or overlay in Animo while preserving AppShell routing, NavStack scroll restoration, Escape focus return, responsive reflow, and state parity. Use whenever changing Animo navigation, adding a new screen/tab, or adding a modal/sheet.
---

# Animo Screen, Route & Overlay Skill

Read [docs/ARCHITECTURE.md](../../../docs/ARCHITECTURE.md), [docs/RUNE_NATIVE_APIS.md](../../../docs/RUNE_NATIVE_APIS.md), and activate `animo-design-system` before editing UI code.

## Adding or Modifying a Screen
0. **Golden Rule (100% Rune-native first):** Use Rune's native APIs (`rune::machine`, `rune::Latest`, `rune::task`, `rune::image`, `rune::prefs`, `rune::edit`, `rune::time`) and `neo_brutalism_rune` widgets before writing custom infrastructure or reaching for any third-party crate.
1. **Register the route cleanly (`router.rs`):**
   - Top-level `route_key`: snake_case (`my_list`, `browse`, `schedule`, `stats`, `feed`, `settings`).
   - Nested dossier `route_key`: `{kind}:{id}` (`detail:{media_id}`, `character:{id}`, `staff:{id}`, `studio:{id}`).
   - Top-level switches clear `nav_stack` and restore `scroll_by_route`. Nested dossiers push `HistoryEntry { route, scroll_offset, detail_tab }` so `[← Back]` and `Escape` restore exact scroll position.
2. **Wire `AppShell` & `TopBar`:**
   - Top-level routes show the exact matching label in the `TopBar` (no global search bar; compact shows `[A] ANIMO` or route name when outside the 5-slot `BottomBar`).
   - Dossier routes show `[← Back]` ONLY on left (no repeated title/format badge) and `Search AniList` + Theme toggle on right.
   - Keep `Sidebar` / `Rail` items evenly spaced tactile `Tier 1` buttons with **zero** `Alt+1..6` shortcut badges.
3. **Cover all UI states:**
   - Populate `loading`, `empty` (`empty_state` with actionable CTA like `Clear Filter` / `Browse Catalog`), `error` (inline problem + recovery), and populated states.
   - Use `bento_grid` (`12 → 6 → 1`) with `align-items: stretch` and exact row sums (`span-12` when a grid holds a single item). Cap scroll viewport content at `1360dp` centered.
   - Keep text inputs & live clear `×` buttons mounted during partial filtering so focus and IME never break.
4. **Mount overlays properly (`overlay_host`):**
   - Use `modal_with_return` on desktop/medium and `bottom_sheet_with_return` on compact (`< 600dp`).
   - Clamp modal dropdowns against the app viewport with upward flip near the bottom edge.
   - Keep `header`/`footer` non-shrinking (`flex-shrink: 0`) and body scrollable for short landscape (`844×390`).
   - Trap `Tab` focus inside dialogs and restore `focus_return` on `Escape`.
   - Maintain `Escape` precedence: dropdown → calendar → overlay → dossier `nav_stack`.
5. **Maintain state & action parity:**
   - Respect `settings.default_private` on every entry-creation path.
   - Run `normalize_auto_entry` on progress/status/edit saves.
   - Cap stacked toasts at `3` and provide `undo` for reversible mutations.
6. **Removing a feature/screen:**
   - Remove its `Route` variant, `NavItem`, `route_key` branch, unused helpers/CSS, and update `docs/ARCHITECTURE.md` + `DESIGN_BLUEPRINT.md` so documentation never drifts.
