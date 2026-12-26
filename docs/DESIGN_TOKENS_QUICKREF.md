# Animo — Design Tokens & Layout Quick Reference

Zero-lookup cheat sheet matching `neo_brutalism_rune` v1.0.0 (`Neo-Brutalism v3.2.0`) and finalized `design/animo-mockup.html`.

> **Rule:** Never hardcode hex values, radii, border widths, font names, or shadow offsets in Rust app code — read them from `skin.colors()`, `skin.spacing()`, `skin.border_widths()`, `skin.typography()`, and `neo_brutalism_rune` widgets.

## 1. Exact Token Values (Reference Only)

| Role | Light (`NeoBrutalismLight`) | Dark (`NeoBrutalismDark`) |
|---|---|---|
| `surface.canvas` | `#F4F4F0` (+ `DotGrid`) | `#16161A` (+ `DotGrid` `#52504A`) |
| `surface.chrome` | `#FFFFFF` | `#121216` |
| `surface.card` | `#FFFFFF` | `#222228` |
| `surface.subtle` | `#EAEAE2` | `#2C2C34` |
| `surface.range_tint` | `#B3F7FF` (opaque) | `#2F4A52` (opaque) |
| `border.strong` / `shadow.*` | `#000000` | `#827F77` (warm stone) |
| `border.subtle` | `#C8C8C0` | `#3A3A44` |
| `text.primary` / `text.muted` | `#000000` / `#5A5A55` | `#E6E4DC` / `#A09E98` |
| `text.on_accent` | `#000000` | `#111114` |
| `accent.primary` | `#FFE600` | `#E5C947` |
| `accent.secondary` | `#00E5FF` | `#5AC8D8` |
| `accent.pop` | `#FF2E93` | `#DF5D8C` |
| `status.success` | `#00E676` | `#4CC38A` |
| `status.warning` | `#FF9500` | `#E5A047` |
| `status.danger` | `#FF3B30` | `#E05A5A` |

## 2. Geometry, Fonts & Motion

- **Radius:** `0dp` everywhere.
- **Borders:** `1dp` hairline · `1.5dp` thin · `2dp` standard · `2.5dp` strong (physical-pixel snapped).
- **Shadows (hard `0dp` blur):** `Tier 0 = 0dp` · `Tier 1 = 3dp` · `Tier 2 = 4dp` · `Tier 3 = 6dp` · `Tier 4 = 8dp`.
- **Shadow gutters:** `>= 8dp` on outer scroll viewport ONLY (never double-pad child grids).
- **Fonts:** `Space Grotesk` (Display/KPI) · `Public Sans` (Body/Labels) · `JetBrains Mono` (Meta/Badges/Tabular Numbers `tnum`).
- **Motion:** `40ms` press slam in · `60ms` release out · `0ms` instant under `reduced_motion`. **NO hover-lift pop-out.** Tonal hover fill shift only (gated to pointer devices).
- **Disabled controls:** Diagonal WGSL `Hatch` overlay — **never** `opacity: 0.5`.
- **Overflow:** `.wrap()` or `.single_line().clip_x()` — **never** `truncate_fade()` or soft ellipsis.
- **80 / 15 / 5 restraint:** ~80% neutral canvas/card, ~15% ink/borders/shadows, ~5% chroma. Max **1** `StatCardVariant::AccentHero` per screen.

## 3. Shell Dimensions & Breakpoints (`±20dp` hysteresis)

| Breakpoint | Width | Nav Surface | Layout |
|---|---|---|---|
| `Expanded` | `> 1024dp` | `Sidebar` (`240dp`, clamped `180..=340dp`) | `bento_grid` 12 cols · `max-width: 1360dp` centered · centered modals |
| `Medium` | `600–1024dp` | Icon `Rail` (`64dp`) | `bento_grid` 6 cols · stacked tracker split & left-rail links |
| `Compact` | `346–599dp` | `BottomBar` (`64dp` + safe area) | `bento_grid` 1 col · 2-col poster grid · bottom sheets |
| `Compact 320` | `<= 345dp` | `BottomBar` (`64dp` + safe area) | `bento_grid` 1 col · 1-col poster grid · 1-col facts grid |

Additional reflow thresholds:
- **`<= 1180dp`:** Detail `PROGRESS` | `LIST ENTRY` stacks to 1 col; Browse 5-up filter bar wraps to 3 cols (last spans 2).
- **`<= 1120dp`:** Person hero uses `200dp + 1fr`; Detail external links stack vertically; Stats inline KPIs wrap to 2-up + full-width bottom cell.
- **`<= 640dp` (`Medium`):** Detail TopBar `Search AniList` button collapses to `40×40dp` icon-only.
- **`<= 620dp` height (short landscape):** `topbar_h = 52dp`, tighter viewport/modal padding, poster max-height `300dp`, modal max-height `94%`.
- **TopBar ↔ Sidebar seam:** Single shared `topbar_h` (`60dp` Expanded/Medium, `56dp` Compact, `52dp` short landscape) so the `2.5dp` horizontal divider is perfectly continuous.
- **Touch (`hover_none` / coarse pointer):** `>= 44dp` hit targets (buttons, inputs, dropdown triggers, calendar days, toast dismiss `×`), safe-area insets on TopBar, BottomBar, bottom sheets, and toasts.

## 4. Screen Anatomy Rules (Finalized — Do Not Drift)

- **Global TopBar:**
  - Top-level routes: NO search bar; exact sidebar label (`MY LIST`, `BROWSE`, `SCHEDULE`, `STATS`, `FEED`, `SETTINGS`); compact shows `[A] ANIMO` (or `SETTINGS` inside Settings) + uniform `40×40dp` Theme & Settings squares.
  - Dossier routes (`detail`, `character`, `staff`, `studio`): `[← Back]` ONLY on left (no repeated title, no redundant `ANIME · TV` badge); `Search AniList` + Theme on right.
- **Poster Card (`My List`, `Browse`, `Studio`, `Recs`, `Stats` Favs):**
  - **2:3 artwork:** 100% unobstructed — zero corner badges overlaid. *(Optional v2 library idea documented in `UPSTREAM_LIBRARY_PROMOTIONS.md`.)*
  - **4 rows below art (Title-First):** Title → single plain-text context-aware meta line (NO rating, NO bordered chips) → progress/spec track → action footer (`EDIT` + `+1 EP`/`START`/`DONE` on `My List`; single full-width `+ PLAN TO WATCH / READ` or semantic status button on `Browse` — **zero** redundant `OPEN` button).
- **Entity Dossiers (`Media Detail`, `Character`, `Staff`, `Studio`):**
  - **Title-First header:** Primary title → Native/Romaji subtitle → metadata badges **below** (`12dp` gap).
  - **Media Detail order:** Hero Title → Synopsis card (genres only in footer; NO `FULL TEXT`) → Tracker (`PROGRESS` | `LIST ENTRY` split cards; NO duplicate airing countdown in footer; NO duplicate `%` inside bar) → Tabs (`Overview`, `Characters & Staff`, `Relations`, `Reviews & Stats`).
  - `DETAILS` facts card holds only non-duplicated specs (`EPISODES`/`CHAPTERS`, `DURATION`/`VOLUMES`, `SEASON`/`START YEAR`, `SOURCE`, `STUDIO`/`IMPRINT`, `COUNTRY` = clean 2×3 grid).
- **Zero Redundancy Checkpoints:**
  - Manga `Country` filter lives ONLY in the primary bar (not duplicated in `More Filters`; Manga advanced row uses 2-up grid).
  - `Stats`: 1 `AccentHero` (`clamp(36dp, 4vw, 56dp)`), `204dp` score `bar_chart` (`6×34dp` ruleline cadence), **48-week** scrollable heatmap with sticky weekday axis, zero duplicated `312 VOLUMES` / `PEAK AT 80` / `SYNTHETIC DATA` / `TOP: SCI-FI` footer.
  - `Relations` & `Schedule`: whole row clickable (no redundant `OPEN` button). `Feed` keeps `OPEN` because message body text is not a link.
  - Closed right border on `tabs` with zero trailing empty space.
- **Banned in Animo:** `marquee` / `marquee_with_pause`, sidebar `Alt+1..6` badges, "jump to screen" command palette, native OS `<select>` or range sliders, raw GraphQL field names in UI labels.
