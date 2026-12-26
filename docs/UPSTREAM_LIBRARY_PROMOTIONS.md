# Upstream Library Promotion Backlog (`neo_brutalism_rune`)

Per `AGENTS.md` Rule #3, promote genuinely reusable widgets into `crates/neo_brutalism_rune/` (with unit/Runtime tests + `COMPONENT_CATALOG.md` entries) instead of hacking custom chrome inside Animo.

## Priority Candidates

| # | Widget / Change | Why Animo Needs It | Target Module in `neo_brutalism_rune` |
|---|---|---|---|
| 1 | **Tactile `Tier 1` Sidebar / Rail `NavItem` variant** | `app_shell.rs` currently styles inactive nav items flat (`border_subtle`, `Tier 0`). Animo uses evenly spaced bordered tactile buttons (`surface.card`, `2.5dp` stroke, `3dp` shadow, `44dp` min height, tonal hover only, inward `40ms` slam). | `src/app_shell.rs` |
| 2 | **`poster_card`** | Reusable 2:3 `media_frame` + Title-First 4-row editorial hierarchy (Title → readable plain-text metadata → progress/spec bar → footer action slot) with `pressable_surface_native` slam physics. | `src/display.rs` (or new `src/cards.rs`) |
| 3 | **`numeric_stepper`** | Mechanical `− / numeric text_input / +1` stepper with `tnum` fraction readout (`07 / 12`), optional unit suffix (`EP`/`CH`/`VOL`), and diagonal-hatch disabled bounds. | `src/controls.rs` |
| 4 | **`search_input`** | `text_input` wrapper keeping a live clear `×` button mounted without breaking focus/IME during partial filtering. | `src/controls.rs` |
| 5 | **`cast_pair_card`** | Split 2-half card linking Character ⇄ Voice Actor (collapses cleanly to solo mode when no VA exists, e.g., Manga). | `src/display.rs` |
| 6 | **Closed-border `tabs` verification** | Confirm the final tab in `overlays.rs::tabs` renders its right border cleanly with zero trailing empty box when fewer tabs exist than container width (matching Animo's Settings `Schedule & API` fix). | `src/overlays.rs` |

## Future v2 Option: Hover-Reveal Poster Corner Badges
Verified directly against pinned `anomalyco/rune` (`rev = fe9b5cf`, `crates/rune-el/src/el/visuals/interaction.rs:305-315`):
- **Rune natively supports zero-state hover reveal** using:
  1. `.hover_group_pointer()` (pointer-only hover group; does not trigger from focus alone)
  2. `.group_opacity(0.0, 1.0)` (hidden at rest, visible on hover, zero `view()` rebuild)
  3. `.group_motion(Anim::INSTANT, Anim::INSTANT)` (crisp instant Neo-Brutalist snap, no fade blur)
- **Requirement if added in v2:** Pair with a `ctx.hover_none()` fallback so touch/mobile users never lose access to hidden metadata.
- **v1 decision in Animo:** Posters remain 100% unobstructed, ratings live on Detail / `Sort: Score`, and readable format/status text lives below the title.
