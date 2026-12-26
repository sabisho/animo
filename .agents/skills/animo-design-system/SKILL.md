---
name: animo-design-system
description: Enforce Animo's finalized Neo-Brutalism v3.2 (neo_brutalism_rune) design rules, Title-First layouts, card anatomy, zero-redundancy checks, and responsive parity. Use whenever creating, editing, or reviewing any Animo UI screen, widget, card, header, overlay, or mockup.
---

# Animo Design System Skill

Follow this skill for **every** UI change in Animo. Read only the compact references you need:
- Tokens, breakpoints, & screen rules: [docs/DESIGN_TOKENS_QUICKREF.md](../../../docs/DESIGN_TOKENS_QUICKREF.md)
- Detailed screen layout: [DESIGN_BLUEPRINT.md](../../../DESIGN_BLUEPRINT.md)
- Visual reference prototype: [design/animo-mockup.html](../../../design/animo-mockup.html)

## Workflow
0. **Golden Rule (100% Rune-native first):** Check [docs/RUNE_NATIVE_APIS.md](../../../docs/RUNE_NATIVE_APIS.md) and the downloaded pinned `anomalyco/rune` checkout (`$RUNE_CHECKOUT_DIR/crates/`) before adding any crate or writing any custom helper (`rune::image`, `rune::edit`, `rune::time`, `rune::clipboard`, `rune::file_dialog`, `rune::machine`, etc.).
1. **Pick library widgets first:** Reuse `neo_brutalism_rune` widgets (`COMPONENT_CATALOG.md`) and `skin` tokens (`skin.colors()`, `skin.spacing()`, `skin.border_widths()`, `skin.typography()`). Never hardcode hex colors, border widths, radii, font names, or shadow offsets in app code.
2. **Promote reusable gaps upstream:** If a reusable widget is missing (see [docs/UPSTREAM_LIBRARY_PROMOTIONS.md](../../../docs/UPSTREAM_LIBRARY_PROMOTIONS.md)), add it to `crates/neo_brutalism_rune/` with tests rather than hacking one-off chrome in Animo.
3. **Preserve Animo's locked visual rules:**
   - **0dp radius, 2.5dp snapped borders, solid hard offset shadows** (`Tier 0..4`: `0/3/4/6/8dp`), outer shadow gutters on the scroll viewport only (never double-pad child grids).
   - **Retained-mode press physics:** Tonal hover fill shift ONLY (pointer devices); inward `40ms` slam flush into shadow bed (`60ms` release; `0ms` under `reduced_motion`). **Never** add hover-lift pop-outs (`translate(-1px,-1px)`).
   - **No soft effects:** No blur, gradients, `truncate_fade()`, `ellipsis`, or `opacity: 0.5` disabled states. Use diagonal WGSL `Hatch` for disabled controls and `.wrap()` / `.single_line().clip_x()` for text overflow.
   - **80 / 15 / 5 restraint:** At most **1** `StatCardVariant::AccentHero` per screen; reserve `accent.primary` for the single primary CTA or active state.
   - **Unified header seam:** Sidebar/rail brand header and main `TopBar` share one exact `topbar_h` (`60dp` Expanded/Medium, `56dp` Compact, `52dp` short landscape).
   - **Title-First hierarchy:** Both entity dossiers (`Media Detail`, `Character`, `Staff`, `Studio`) AND poster cards place the **title FIRST** — never place kicker badges or format chips above a title.
   - **Unobstructed posters & readable card meta:** Zero corner badges over poster artwork. No rating on poster cards. Single readable context-aware line (`TV · Ep 9 in 1d 4h`, `Movie · Released 2025`, `Manga · 6 vol · 2022`, `One-shot · 2025`).
   - **Zero redundancy:** Never repeat the same fact across two zones on the same view (airing countdown lives once in hero badges; `Format`/`Status` once in hero badges; `Studio` once in `DETAILS`; Manga `Country` once in primary Browse filters; no redundant `OPEN` buttons where card/title already opens the dossier; no raw GraphQL field names in UI labels).
   - **Banned widgets:** No `marquee` / `marquee_with_pause`, no sidebar `Alt+1..6` keycap badges, no "jump to screen" command palette, no redundant global topbar search (`Search AniList` on dossier routes only), no native OS `<select>` or range sliders.
4. **Verify before finishing:** Run `cargo test` and verify the 7-viewport matrix (`1920×1080`, `1280×800`, `1024×768`, `768×1024`, `360×780`, `320×700`, `844×390`) in both Light Paper and Warm-Stone Dark Mode (`docs/BUILD_ROADMAP.md`).
