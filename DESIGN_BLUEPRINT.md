# Animo — Design Blueprint (Neo-Brutalism v3.2 × `neo_brutalism_rune` × AniList API v2)

> **Status:** `FINALIZED & LOCKED` (2026-12-26) — Ready for native Rust implementation.
> **Quick Entry Points:** [docs/README.md](docs/README.md) · [docs/DESIGN_TOKENS_QUICKREF.md](docs/DESIGN_TOKENS_QUICKREF.md) · [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · [docs/ANILIST_GRAPHQL_REF.md](docs/ANILIST_GRAPHQL_REF.md) · Visual reference: [design/animo-mockup.html](design/animo-mockup.html).
> **Design System Authority:** Strictly `sabisho/neobrutalist-rune` v1.0.0 (`neo_brutalism_rune`, Neo-Brutalism v3.2 on `anomalyco/rune` `rev = fe9b5cf`).
> Zero custom colors, radii, borders, shadows, fonts, or soft effects.

---

## 1. Visual System & Global Token Contract

| Token Role | Light Mode (`NeoBrutalismLight`) | Dark Mode (`NeoBrutalismDark`) | Usage in Animo |
|---|---|---|---|
| `surface.canvas` | `#F4F4F0` + `DotGrid` WGSL | `#16161A` + `DotGrid` (`#52504A`) | AppShell root backdrop |
| `surface.chrome` | `#FFFFFF` | `#121216` | Sidebar / Rail / BottomBar / Top bar |
| `surface.card` | `#FFFFFF` | `#222228` | Media cards, synopsis box, stat panels |
| `surface.subtle` | `#EAEAE2` | `#2C2C34` | Progress tracks, muted wells, table stripes |
| `surface.range_tint` | `#B3F7FF` (opaque!) | `#2F4A52` (opaque!) | DatePicker selected range & active highlights |
| `border.strong` | `#000000` (`2.5dp`) | `#827F77` (`2.5dp`) | All structural strokes & hard offset shadows |
| `text.primary` / `text.muted` | `#000000` / `#5A5A55` | `#E6E4DC` / `#A09E98` | Primary titles/body vs metadata/subtitles |
| `text.on_accent` | `#000000` | `#111114` | Text on acid yellow / cyan / magenta / green |
| `accent.primary` | `#FFE600` | `#E5C947` | **Single primary CTA**, active nav, AccentHero KPI |
| `accent.secondary` | `#00E5FF` | `#5AC8D8` | Anime/info tags, secondary bar series |
| `accent.pop` | `#FF2E93` | `#DF5D8C` | Manga tag / airing highlight / favorites |
| `status.success` | `#00E676` | `#4CC38A` | `COMPLETED` status, `▲` positive delta |
| `status.warning` | `#FF9500` | `#E5A047` | `PAUSED` status, airing-soon alert |
| `status.danger` | `#FF3B30` | `#E05A5A` | `DROPPED` / destructive delete action |
| Typography | `Space Grotesk` (Display/KPI), `Public Sans` (Body/Labels), `JetBrains Mono` (Badges/Meta/Tabular Numbers) | Identical (bundled SIL OFL 1.1 via `configure_app_fonts`) | `tnum` on all `EP`/`CH` counters, scores, countdowns |
| Geometry | `0dp` radius, `2.5dp` snapped borders, `0dp`-blur shadows (`Tier 0..4`: `0 / 3 / 4 / 6 / 8dp`), `>= 8dp` shadow gutters | Identical | Mechanical press-slam (`40ms` in / `60ms` out; `0ms` reduced motion) |

**80 / 15 / 5 Accent Rule:** ~80% neutral paper/charcoal surfaces, ~15% structural ink/borders/hard shadows, ~5% high-chroma accents. Maximum **1** `StatCardVariant::AccentHero` per screen.

---

## 2. Responsive Shell & Navigation Choreography

Root composition wraps every route inside `app_shell_full(skin, ctx, cfg, content, ...)` + `overlay_host(shell, overlays)` with `chor.sync_for_view(bp, ctx.reduced_motion)`.

- **TopBar & Sidebar header seam parity:** Both the sidebar/rail brand header and main window `TopBar` share one exact height (`60dp` desktop/medium, `56dp` compact, `52dp` short landscape) and identical bottom `2.5dp` `border.strong` rule so the horizontal separator runs continuously across the entire app width with `0dp` vertical offset.
- **TopBar action button parity (`Compact`):** All action buttons in the compact top bar (Search on Detail, Light/Dark, Settings) use identical `40dp × 40dp` square `icon-only` geometry (`44dp` minimum hit area on touch devices) so icons sit centered at identical visual weight and height.

| Breakpoint | Width | Navigation Surface | Layout Reflow |
|---|---|---|---|
| `Expanded` (Desktop) | `> 1024dp` | Collapsible & resizable Left `Sidebar` (`240dp`, clamped `180..=340dp`) | `bento_grid` 12 cols; `adaptive_grid` 4–6 poster cards/row; `modal_with_return` dialogs; scroll content capped around `1360dp` centered for ultra-wide monitors |
| `Medium` (Tablet / Half-screen) | `600–1024dp` | Slim `64dp` Icon `Rail` | `bento_grid` 6 cols; `adaptive_grid` 3–4 poster cards/row; side-by-side detail header stacks gently |
| `Compact` (Phone / Narrow) | `< 600dp` (tested down to `320dp`) | Fixed `64dp` `BottomBar` (+ safe-area inset) | `bento_grid` 1 col; `adaptive_grid` 2 poster cards/row (1 col `< 350dp` min width `148dp`); `bottom_sheet_with_return` replaces modals & date pickers |

*Note on `±20dp` hysteresis & short landscape viewports:* Managed automatically by `BreakpointState` + `NavChoreography` so dragging near `600dp` or `1024dp` never flickers. On short landscape heights (`<= 620dp`), chrome padding tightens, poster heights cap to keep context visible above the fold, and modals expand to `94%` max height.

### Global Navigation Items (`NavItem`)

No shortcut keycap badges (`Alt+1`..`Alt+6`) are shown inside the sidebar or navigation rail, and there is no "jump to screen" command palette in Animo.

**Tactile button physics (matching retained-mode `pressable_surface_native` in `press.rs`):** Every sidebar and icon-rail nav button renders as a crisp, evenly spaced tactile button (`surface.card`, `2.5dp` `border.strong`, `Tier 1` `3dp` hard shadow, `44dp` min height, `10dp` uniform gap) rather than borderless ghost text — the active route fills `accent.primary`. Because Rune `fe9b5cf` has no zero-state `hover_offset(dx, dy)`, hover applies **tonal fill shift only** (`tonal_hover_surface` / `tonal_hover_accent` — **NO hover lift / pop-out!**), and press slams inward `(+3dp, +3dp)` flush into the shadow bed in `40ms` (`60ms` release; `0ms` under Reduced Motion).

**Tactile media cards:** Poster cards (`My List`, `Browse`, `Recommendations`) and schedule/relation cards use `pressable_surface_native` (`Tier 2`: **no hover lift**, tonal fill shift only on hover, inward `(+4dp, +4dp)` `40ms` press-slam flush into the shadow bed when pressing the poster/title; inner `EDIT` / `+1 EP` buttons slam independently).

| Label | Route Key | Compact BottomBar |
|---|---|---|
| My List | `my_list` | Primary tab 1 |
| Browse | `browse` | Primary tab 2 |
| Schedule | `schedule` | Primary tab 3 |
| Stats | `stats` | Primary tab 4 |
| Feed | `feed` | Primary tab 5 (unread dot) |
| Settings | `settings` | TopBar icon button on `Compact` (keeps BottomBar clean at 5 slots) |

*Keyboard behavior:* `Escape` closes the active modal/sheet/search overlay or pops `detail:{media_id}` back to its originating tab (`focus_return`).

---

## 3. Screen-by-Screen Component Blueprint

- **Global Top Bar (minimal, zero redundant search bar, zero duplicate anime name!):**
  - On top-level routes (`My List`, `Browse`, `Schedule`, `Stats`, `Feed`, `Settings`): NO global search bar in the top bar (each catalog view owns its own purposeful search). Desktop/Medium shows the exact section name matching the sidebar (`MY LIST`, `BROWSE`, `SCHEDULE`, `STATS`, `FEED`, `SETTINGS`) on left and uniform square Theme toggle on right. Compact shows `[A] ANIMO` + `40×40dp` Theme & Settings buttons (`44dp` hit area on touch).
  - On **`Detail` / entity dossier routes**: left slot shows `[← Back]` ONLY (**never repeats the series title or duplicates the `ANIME · TV` badge shown under the title**). Right slot reveals the **`Search AniList`** trigger (opens the dedicated AniList catalog search modal/sheet — anime & manga ONLY, never "jump to screen"!) alongside the Theme toggle.
- **Banned widgets/patterns in Animo:** No `marquee` / `marquee_with_pause`, no sidebar shortcut badges (`Alt+1..6`), and no "jump to screen" command palette.

### Screen 1: `My List` (`route_key: "my_list"`)
**Goal:** Uncluttered, poster-first grid of personal anime & manga entries with one-click `+1 EP` / `+1 CH` logging.

- **Unified Catalog Control Deck (`card` Tier 2, segmented hairline rows):**
  - **Row 1 (Chrome strip):** `tabs` switcher (`ANIME` | `MANGA`) + compact airing count `badge` (`2 AIRING`, Anime only — no duplicate `ACTIVE` count!) + single `ButtonVariant::Primary` `Add Title`.
  - **Row 2 (Status rail):** `tabs` (horizontal scrollable on compact): `CURRENT (6)` · `PLANNING (14)` · `COMPLETED (48)` · `PAUSED (2)` · `DROPPED (1)` · `REPEATING (1)`.
  - **Row 3 (Filter row):** Brutalist `text_input` search field (welded icon well + clear `×`, hard `3dp` shadow) + custom-chevron `dropdown` Sort (`Last Updated`, `Score`, `Title`).
- **Slim Summary Strip (optional collapsed/compact on mobile):**
  - `bento_grid` row with 1 `stat_card(Neutral)` inline OR subtle mono counter line (`6 ACTIVE · 2 AIRING TODAY`) to preserve vertical poster space and avoid dashboard clutter on the list view.
- **Main Poster Grid (`adaptive_grid` with `min_item_w: 185dp` desktop / `152dp` compact, `gap_dp: 16dp`):**
  - Each **List Poster Card** is composed strictly from:
    - `card` (`CardConfig::default_card(skin)`, `Tier 2`, `2.5dp` border, `4dp` hard shadow, `0dp` radius, `>= 8dp` shadow gutter)
    - `media_frame` (2:3 aspect poster image — **100% unobstructed artwork, zero corner badges overlaid on the cover!** Works identically on desktop and touch without hover-only hidden info. *Future `neo_brutalism_rune` v2 option:* Rune `fe9b5cf` natively supports `hover_group_pointer()` + `group_opacity(0.0, 1.0)` + `group_motion(Anim::INSTANT, Anim::INSTANT)` for zero-state pointer hover-reveal overlays once a `poster_card` primitive with `ctx.hover_none()` fallback is promoted.)
    - Below poster — **clean Title-First 4-row editorial hierarchy (zero boxed badge clutter above the title!)**:
      1. **Title** (`heading_2` / `label_md`, max 2 lines `.wrap()` — zero `truncate_fade()`)
      2. **Single readable metadata line (plain text, NO rating & NO bordered chips!):** context-aware per format & status so every card gives useful info without repeating the progress track:
         - **Anime releasing:** `TV · Ep 9 in 1d 4h` (bold primary ink, leading zeros stripped) or `TV · Airing · 2026` if no schedule yet
         - **Movie:** `Movie · 112 min · 2025` (when tracked, since progress bar shows `00 / 01 EP`) or `Movie · Released 2025` (on Browse, where progress bar shows `112 min · Studio`)
         - **Anime finished:** `OVA · Finished 2026`, `TV · Finished 2025`
         - **Upcoming / Cancelled / Hiatus:** `ONA · Summer 2026`, `TV · Cancelled 2025`, `TV · On hiatus`
         - **Manga:** `Manga · Ongoing 2021`, `Manga · 6 vol · 2022` (finished w/ volumes), `Novel · On hiatus · 4 vol`, `One-shot · 2025`
         - Rating stays on the Detail page and in `Sort: Score`.
      3. **`progress_bar_solid`** (`height_dp: 14–16dp`, e.g. `07 / 12 EP` on `My List`, or `12 EP · Studio` / `112 min · Studio` / `Imprint` for one-shots on unowned `Browse` cards; active diagonal WGSL `Hatch` when `CURRENT`, paused under `reduced_motion`)
      4. **Single clean action row:** `button(Secondary, "EDIT")` + `button(Primary, "+1 EP" / "+1 CH" / "START")` on `My List`; single full-width `+ PLAN TO WATCH / READ` or matching semantic status button on `Browse`. Disabled state on completed items uses WGSL diagonal hatch.
- **Empty State:** `empty_state` ("Nothing in Watching yet", CTA: `Browse Seasonal`).
- **Pagination:** `pagination` (`Default` desktop / `Compact` mobile) when list exceeds page size (`24` cards/page).

---

### Screen 2: `Media Detail` (`route_key: "detail:{media_id}"`) ⭐ Core Focus
**Goal:** Deep, calm, scannable series dossier with a dedicated **full-synopsis box**, clear **Plan to Watch / Plan to Read** button, and tactile **Episode / Chapter Progress Stepper**.

- **Top Breadcrumb / Back Bar:**
  - `button(Ghost, "← BACK")` (returns to previous `route_key` with scroll preserved) + `badge` (`ANIME` / `MANGA` + `TV` / `MOVIE` / `MANGA` / `LN`) + Favorite `button(Icon)` + `Share / Copy Link` `button(Icon)`.
- **Hero Split (`bento_grid` 12 cols → `4 + 8` on Expanded, `6` stacked on Medium, `1` stacked on Compact; `align-items: stretch` for clean symmetrical column bottoms):**
  - **Left Column (`BentoSpan::Third` — Poster & Quick Metric Rail):**
    - `media_frame` (tall 2:3 poster, `Tier 2` bordered frame, hard shadow, fills column width cleanly)
    - 2-up equal-height mini stat cards underneath: `MEAN SCORE` (`88%` tabular mono) | `POPULARITY` (`#14`).
    - Balanced action block: `FAVORITE` full-width button + 2-up `ANILIST ↗` | `TRAILER ↗` (or full-width `ANILIST ↗` for Manga).
  - **Right Column (`BentoSpan::TwoThirds` — Title-First Header, Full Synopsis FIRST, then Split Symmetrical Tracker):**
    - **Title Block (clean topmost element — zero badges above the title!):**
      - `display` title (preferred language: Romaji / English / Native) — topmost with breathing room.
      - Muted secondary subtitle line (`Native · Romaji`).
      - Tight metadata `badge` row placed **below** the titles: `ANIME` / `MANGA`, `TV` / `MOVIE` / `MANGA`, `RELEASING` (`Positive`), airing countdown `badge(Warning)` (`EP 9 · 1D 04H`).
    - **Card 1 — Dedicated Full Synopsis Card (`card`, `Tier 2`, placed ABOVE the tracker so context comes before controls!):**
      - Eyebrow label: `SYNOPSIS` (`label_sm`, mono uppercase).
      - Full, un-truncated description (`body_md`, comfortable measure `<= 72ch`, clean HTML stripping).
      - Clean bottom footer strip: genre `badge(Neutral)` chips + Studio/Source label.
    - **Card Row 2 — Split Symmetrical Tracker (2 equal-height cards side-by-side on desktop/medium, stacked on compact — never jammed into one giant box!):**
      - **Case A — Not on user's list (single calm horizontal card):**
        - Primary CTA: `button(Primary, "+ PLAN TO WATCH")` (Anime) or `button(Primary, "+ PLAN TO READ")` (Manga) + secondary `button(Secondary, "START WATCHING")` / `"START READING"`.
      - **Case B — On user's list (two focused cards):**
        - **Left Card (~58% width) — `PROGRESS`:**
          - Header: `EPISODES WATCHED` (or `CHAPTERS READ`) + `tnum` readout **`07 / 12`**.
          - Clean 3-control stepper filling row evenly: `button(Secondary, "−")` · numeric `text_input` · `button(Primary, "+1 EP")` / `"+1 CH"` (for Manga, compact secondary `VOLUMES` `− / +1` row directly underneath).
          - Visual bar: `progress_bar_segmented` (`total <= 24`) or `progress_bar_solid` (`total > 24` or `?`, diagonal WGSL `Hatch` when `CURRENT`).
          - Footer baseline: airing context (`NEXT: EP 9 · 1D 04H`) on left + `button(Ghost, "COMPLETE")` on right when `progress < total`.
        - **Right Card (~42% width) — `LIST ENTRY`:**
          - `STATUS` `dropdown` (full width, clean label above)
          - `SCORE` `dropdown` (full width, respects AniList score format)
          - Compact date summary line (`START 2026-04-04 · END —`, `mono` `tnum`)
          - Full-width `button(Secondary, "FULL EDITOR")` opening the modal/sheet with Start/Finish `date_picker`, Rewatches, Private switch, Notes, and Remove.
- **Detail Sub-Navigation (`tabs`):**
  - `OVERVIEW` | `CHARACTERS & STAFF` | `RELATIONS` | `REVIEWS & STATS`
  - **Overview:**
    - `bento_grid` (`Third` + `TwoThirds`):
      - **Metadata Facts Card** (`card`): Format, Episodes/Chapters, Volumes, Status, Start/End Dates, Season, Duration, Country, Source, Studios/Producers, Synonyms.
      - **Tags & Spoilers** (`accordion`, collapsed by default for `isMediaSpoiler` tags!) with rank % badges.
    - **Recommendations** (`adaptive_grid` mini poster cards with `+ Plan` toggle).
  - **Characters & Staff:**
    - Paired AniList-style split cards (`cast_pair_card` — left half clickable → **`character:{id}`**, right half clickable → **`staff:{id}`** voice actor; Manga omits the VA half cleanly).
    - Below Cast: dedicated **Production Staff** grid (`Director`, `Music`, `Series Composition`, etc.), each clickable → **`staff:{id}`**.
  - **Every metadata link is interactive (zero dead ends):** Clicking **Genres**, **Tags**, **Format**, **Status**, **Season/Year**, **Source**, or **Country** jumps straight to `Browse` pre-filtered with that criterion. Clicking **Studio / Imprint** opens **`studio:{id}`**. Review `@username` badges open `https://anilist.co/user/{name}` in the browser.

### Screen 2B: `Character Dossier` (`route_key: "character:{id}"`)
- **API:** `query Character($id: Int) { id name { full native } description image { large } age gender dateOfBirth favourites siteUrl media { edges { characterRole node { id title format } voiceActors { id name languageV2 image } } } }`
- **UI:** Portrait + Favorite toggle (`ToggleFavourite`) + `ANILIST ↗` browser button; Bio card with collapsible spoiler note (`accordion`); paired **Appearances & Voice Actors** grid (each half clickable to `detail:{id}` or `staff:{id}`).

### Screen 2C: `Staff / Voice Actor Dossier` (`route_key: "staff:{id}"`)
- **API:** `query Staff($id: Int) { id name { full native } languageV2 primaryOccupations description image { large } dateOfBirth homeTown yearsActive favourites siteUrl characters { nodes { id name image } } staffMedia { edges { staffRole node { id title seasonYear format } } } }`
- **UI:** Portrait + Favorite toggle + `ANILIST ↗` browser button; Profile card (bio, birthday, hometown, years active); **Voiced Characters** paired grid (`character:{id}` ⇄ `detail:{id}`); **Production Credits** grid (`detail:{id}`).

### Screen 2D: `Studio / Imprint Catalog` (`route_key: "studio:{id}"`)
- **API:** `query Studio($id: Int) { id name isAnimationStudio favourites siteUrl media { nodes { ... } } }`
- **UI:** Studio header card (type, founded, city, Favorite toggle, `ANILIST ↗`) + `adaptive_grid` poster catalog of all works produced by that studio.

*Entity dossier header order:* `Media Detail`, `Character`, `Staff / Voice Actor`, and `Studio / Imprint` all follow the same **Title-First** hierarchy — primary name (`display`), native/romaji subtitle underneath, and metadata badges cleanly below (never cluttering above the title).

*Navigation stack:* Deep routes (`detail`, `character`, `staff`, `studio`) push onto a `Vec<HistoryEntry>` storing `{ route_key, scroll_offset }` so `[← Back]` and `Escape` always unwind cleanly with exact scroll restoration.
  - **Relations:**
    - Grouped relation cards (`PREQUEL`, `SEQUEL`, `ADAPTATION`, `SIDE STORY`, `SPIN OFF`) clickable to push `detail:{related_id}`.
  - **Reviews & Stats:**
    - **Status Distribution:** `stacked_progress_bar` (Current / Planning / Completed / Paused / Dropped).
    - **Score Distribution:** `bar_chart` (10 → 100 vertical bars with diagonal `Hatch` on peak bar + hover `tooltip`).
    - **Trend Sparkline:** `sparkline` inside a `stat_card` showing `MediaTrend` popularity trajectory.
    - **User Reviews:** Expandable `accordion` review cards with score `badge`, summary, spoiler warning flag, helpful rating, and full body.

---

### Screen 3: `Browse & Seasonal` (`route_key: "browse"`)
**Goal:** Full real AniList discovery engine matching `Page.media(...)` GraphQL v2 filters without clutter.

- **Unified Catalog Control Deck (`card`, `Tier 2`):**
  - **Row 1 (Chrome strip):** `tabs` (`ANIME` | `MANGA`) + live result count `badge` + `More Filters (n)` toggle button.
  - **Row 2 (Search + Sort):** Brutalist `text_input` search field (welded icon well + clear `×`, hard `3dp` shadow; matches Romaji/English/Native/studio) + custom-chevron `dropdown` Sort (`TRENDING_DESC`, `POPULARITY_DESC`, `SCORE_DESC`, `FAVOURITES_DESC`, `START_DATE_DESC`, `TITLE_ROMAJI`).
  - **Row 3 (Primary 5-up AniList Filters matching `anilist.co/search`):**
    1. **Genres** multi-select chip drawer (`genre_in` — matches all selected)
    2. **Year** (`seasonYear` / `startDate_like`)
    3. **Season** (`WINTER`, `SPRING`, `SUMMER`, `FALL` — Anime only; swaps to Country for Manga)
    4. **Format** (`format_in` — Anime: `TV`, `TV_SHORT`, `MOVIE`, `SPECIAL`, `OVA`, `ONA`, `MUSIC`; Manga: `MANGA`, `NOVEL`, `ONE_SHOT`)
    5. **Status** (`RELEASING`, `FINISHED`, `NOT_YET_RELEASED`, `CANCELLED`, `HIATUS`)
  - **Expandable `More Filters` drawer:** Country of Origin (`JP`, `KR`, `CN`, `TW`), Source Material (`ORIGINAL`, `MANGA`, `LIGHT_NOVEL`, `VISUAL_NOVEL`, `VIDEO_GAME`), My List Membership (`All` / `Hide On My List` / `Only On My List`), Min Average Score slider (`0–90%`), `Licensed Only` switch (`isLicensed`), and clickable Tags (`tag_in`).
  - **Active Filter Summary Strip:** Removable chips (`GENRE: SCI-FI ×`, `SEASON: SPRING ×`) + `Clear All`.
- **Results Grid (`adaptive_grid`):**
  - Same crisp Neo-Brutalist poster card anatomy as `My List`, except bottom action row uses **one consistent full-width slot** (NO redundant `OPEN` button — clicking poster or title opens the dossier): **`+ PLAN TO WATCH` / `+ PLAN TO READ`** (`button(Primary)`) if not on list, or a matching full-width semantic **status button** (`WATCHING`, `PLAN TO WATCH`, `COMPLETED`, etc., opening the Edit Entry modal) if already tracked. Text wraps cleanly centered so it never overflows at narrow card widths.
- **Pagination:** `pagination` (`Default` / `Compact`).

---

### Screen 4: `Airing Schedule` (`route_key: "schedule"`)
**Goal:** Know exactly what airs today and this week, with countdowns and instant catch-up logging.

- **Controls:**
  - `tabs`: `MON` · `TUE` · `WED` · `THU` · `FRI` · `SAT` · `SUN` (defaults to today).
  - `switch`: `"My List Only"` (filters `airingSchedules` to IDs in user's `CURRENT`/`PLANNING` list).
  - `date_picker` trigger to jump to any week/date (floating popover desktop → compact `bottom_sheet` on mobile).
- **Schedule List (`bento_grid` 2-up on Expanded, 1-up on Compact):**
  - Each slot card: Airing time (`JetBrains Mono` `tnum`, e.g., `18:30`), mini `media_frame` poster, Title, `EP 9` `badge`, countdown `badge(Warning)` (`IN 2H 14M`) or `AIRED` `badge(Positive)`, and quick `button(Primary, "+1 EP")` if on user's list and aired.
- **Empty State:** `empty_state` when `"My List Only"` has no shows airing that day (CTA: `Show All Airing`).

---

### Screen 5: `Stats & Profile` (`route_key: "stats"`)
**Goal:** High-impact, magazine-grade analytics dashboard strictly built from `neo_brutalism_rune` widgets with unmistakable visual hierarchy (max **1** `AccentHero`).

- **Row 1 — Editorial Masthead (`TwoThirds`) + Primary Milestone (`Third`):**
  - **Left (Masthead `card`, neutral):** Avatar, username, `ANIME | MANGA` `tabs`, **3 inline headline metrics** (`COMPLETED`, `EPISODES LOGGED` / `VOLUMES READ`, `MEAN SCORE` with inline `sparkline`), plus an integrated **Status Split** `stacked_progress_bar` + legend along the bottom.
  - **Right (SINGLE `StatCardVariant::AccentHero`):** Giant responsive `tnum` focal numeral (`clamp(36dp, 4vw, 56dp)` — `48.6 DAYS` / `2,840 CH`, single line), positive delta badge, hours/average comparison line, and **8-week pace `sparkline`**.
- **Row 2 — `TwoThirds` + `Third`:**
  - **Left (`bar_chart`):** Vertical Score Distribution (`10`–`100`) with peak bar in `accent.primary` and live hover readout badge.
  - **Right (`card`):** Format Mix `stacked_progress_bar` + tabular rows (`TV`, `MOVIE`, `OVA / ONA`), Completion Rate `progress_bar_solid`, and Longest / Rewatched strip.
- **Row 3 — Full-Width `activity_heatmap` (`span-12`):** **48-week** discrete matrix (horizontally scrollable on narrow screens) with **month labels**, **weekday axis**, live hover/focus/tap badge, legend, and **4-up summary cards** (`Total Logged`, `Best Day`, `Longest Streak`, `Active Days`).
- **Row 4 — Taste Profile (`Half` + `Half`):**
  - **Left:** Ranked clickable **Top Genres** horizontal bar chart (count + mean score; clicking jumps to `Browse` filtered by that genre).
  - **Right:** Clickable **Favorite Studios / Imprints** chip strip (`studio:{id}`) + recent milestones `activity_list`.
- **Row 5 — Favorites Spotlight:** Mini `poster_card` showcase strip clickable to `detail:{id}`.

---

### Screen 6: `Feed & Notifications` (`route_key: "feed"`)
**Goal:** Unified inbox for AniList airing alerts, activity updates, mentions, and social posts.

- **Header:** `tabs` (`ALL` | `AIRING` | `ACTIVITY` | `MENTIONS`) + `button(Secondary, "MARK ALL READ")`.
- **Composer Card (authenticated only):** `text_input` (`multiline`, placeholder `"Share a status update…"`) + `button(Primary, "POST")` (`SaveTextActivity`).
- **Feed Items:** Bordered `card` rows with avatar/poster `media_frame`, timestamp (`micro_axis`), message body (`.wrap()`), type `badge`, and Like toggle `button(Ghost, "♥ 12")` (`ToggleLike`) + direct link to `detail:{media_id}` for `AiringNotification` entries.

---

### Screen 7: `Settings & Account` (`route_key: "settings"`)
**Goal:** Comprehensive, cleanly tabbed AniList + app preferences hub (symmetrical 2-column `bento_grid` inside each tab).

- **`Account & Sync`:** AniList OAuth2 profile card (avatar, UID, token expiry, bio preview, `Open on AniList ↗`, `Sign Out`) + Sync & Local Cache card (frequency dropdown, last sync, cache size, `Offline Read-Only` switch, `Export JSON`, `Clear Cache`, `Refresh Now`).
- **`Lists & Scoring`:** Title Language (`English`/`Romaji`/`Native`), Character/Staff Name Language, Score Format (`100`, `10 Decimal`, `10`, `5 Star`, `3 Smiley`), Default Status Tab & Sort, Auto-tracking switches (`Auto-complete`, `Auto-set Start Date`, `Split Completed by Format`), and **Custom Lists manager** (add/remove/visibility badges).
- **`Appearance`:** Theme Mode (`Light Paper` / `Dark Warm-Stone`), Layout Density (`Comfortable` / `Compact`), Poster Grid size, Default Launch Media Type, Reduced Motion (`0ms`), Double-Stroke Focus Rings.
- **`Notifications & Privacy`:** Airing alerts (`Watching`, `Planning`, reminder lead time), social alerts (`Replies & @mentions`, `Likes`, `Follows`, `Related media`), privacy switches (`Default Private entries`, `Followers-only feed`, `Spoiler Tags default`, `Include Adult 18+`, `Mask Adult Cover Art`).
- **`Schedule & API`:** Timezone selector, First Day of Week (`Mon`/`Sun`), Schedule default `My List Only` switch, AniList endpoint readout, live Rate Limit Budget `progress_bar_solid` (`88 / 90 req/min`), app/library version facts, and `Reset Defaults`.

---

## 4. Overlays (Mounted via `overlay_host`)

| Overlay | Desktop (`Expanded`/`Medium`) | Mobile (`Compact`) | `focus_return` |
|---|---|---|---|
| **AniList Catalog Search** | `modal_with_return` (triggered **only from Detail pages** — searches Anime/Manga/All directly into `detail:{id}`; NO "jump to screen") | `bottom_sheet_with_return` | Detail topbar search button key |
| **List Entry Editor** | `modal_with_return` (Status, Score, Progress, Volumes/Rewatches, Start/Finish `date_picker`, Private `switch`, Notes, Remove) | `bottom_sheet_with_return` | `"Full Editor & Dates"` button key |
| **Date Picker** | Tiled calendar with opaque `surface.range_tint` (`#B3F7FF` / `#2F4A52`) | Compact `BottomSheet` automatically handled by `date_picker` | Date trigger key |
| **Feedback Toasts** | `toast` (`Success` / `Warning` / `Danger` / `Info`) with `UNDO` action | Viewport-clamped bottom toast above BottomBar | — |

---

## 5. AniList GraphQL API v2 Mapping

All network calls hit `POST https://graphql.anilist.co` with JSON `{ query, variables }` (+ `Authorization: Bearer <token>` when signed in).

| Feature / Screen | GraphQL Operation | Auth | Key Fields |
|---|---|---|---|
| My List (Anime / Manga) | `query MediaListCollection` | Optional (public usernames) / Auth (`Viewer.id`) | `lists { name status entries { id progress progressVolumes score(format) repeat private notes startedAt completedAt updatedAt media { id type format status title { romaji english native } episodes chapters volumes coverImage { large } nextAiringEpisode { episode timeUntilAiring airingAt } averageScore } } }` |
| Media Detail | `query Media` | Optional | `title`, `description(asHtml: false)`, `coverImage`, `bannerImage`, `format`, `status`, `episodes`, `chapters`, `volumes`, `duration`, `season`, `seasonYear`, `source`, `countryOfOrigin`, `averageScore`, `meanScore`, `popularity`, `favourites`, `genres`, `tags { name rank isMediaSpoiler }`, `studios { edges { isMain node { name } } }`, `nextAiringEpisode`, `relations`, `characters`, `staff`, `recommendations`, `reviews`, `stats { scoreDistribution statusDistribution }`, `trends`, `trailer`, `externalLinks`, `mediaListEntry` |
| Browse & Search | `query Page { media(...) }` | Public | Filters: `search`, `type`, `season`, `seasonYear`, `genre_in`, `format_in`, `sort`, `isAdult`, `pageInfo` |
| Airing Schedule | `query Page { airingSchedules(...) }` | Public | `airingAt_greater`, `airingAt_lesser`, `mediaId_in`, `notYetAired`, `sort: TIME`, `media` |
| Stats & Profile | `query Viewer / User { statistics }` | Auth / Public | `anime { count meanScore minutesWatched episodesWatched statuses scores genres formats }`, `manga { count meanScore chaptersRead volumesRead ... }`, `activityHistory` |
| Feed & Notifications | `query Page { notifications, activities }` | Auth (notif) / Public (feed) | Union inline fragments (`AiringNotification`, `ActivityLikeNotification`, `TextActivity`, `ListActivity`, `MessageActivity`) |
| Plan to Watch / Read & Progress `+1` | `mutation SaveMediaListEntry` | **OAuth2 Required** | `mediaId`, `status`, `progress`, `progressVolumes`, `score`, `repeat`, `private`, `notes`, `startedAt`, `completedAt` |
| Remove Entry | `mutation DeleteMediaListEntry` | **OAuth2 Required** | `id` |
| Favorite Toggle | `mutation ToggleFavourite` | **OAuth2 Required** | `animeId` / `mangaId` |
| Post Status / Like | `mutation SaveTextActivity` / `ToggleLike` | **OAuth2 Required** | `text`, `id`, `type` |

---

## 6. Upstream Library Promotion Candidates

Strict rule from `APP_AGENTS_TEMPLATE.md`: do not hack one-off custom chrome inside `animo`. During native Rust implementation, promote these reusable additions into `crates/neo_brutalism_rune/` (with unit/Runtime tests and `COMPONENT_CATALOG.md` entries):

1. **Tactile `Tier 1` Sidebar / Rail `NavItem` variant** — `app_shell.rs` currently renders inactive nav items flat (`border_subtle`, `Tier 0`). Promote a bordered, evenly spaced `Tier 1` tactile button variant (`surface.card`, `2.5dp` `border.strong`, `3dp` hard shadow, `44dp` min height, tonal hover only, inward `40ms` press-slam) so Animo does not duplicate `AppShell` styling.
2. **`numeric_stepper`** — reusable `− / numeric input / +1` mechanical stepper with `tnum` fraction readout (`07 / 12`), optional disabled diagonal hatch at bounds, and unit suffix (`EP`/`CH`/`VOL`).
3. **`poster_card`** — reusable 2:3 `media_frame` + capped corner badges + clean 4-row card layout + tactile `pressable_surface_native` wrapper for gallery/catalog grids (`My List`, `Browse`, `Recommendations`).
4. **`search_input`** — reusable brutalist `text_input` wrapper with welded search-icon well and clear `×` button (`My List`, `Browse`, Detail catalog search modal).
5. **`cast_pair_card`** — reusable AniList-style split card linking character ⇄ voice actor (or collapsing cleanly to solo mode for Manga).

Also verify upstream `overlays.rs` **`tabs`** renders closed right borders on the last tab with zero trailing dead space (matching the Settings fix in the mockup).

---

## 7. Finalized Mockup → Native Rust Parity Contract

`design/animo-mockup.html` is a **visual reference prototype only** — HTML/CSS fixes do not automatically compile into Rust. When building the native `rune` binary, implement and test every rule below directly in Rust layout & widgets:

| Finalized Rule | Native Rust / `neo_brutalism_rune` Implementation Target |
|---|---|
| **Title-First entity headers & zero redundancy** | `Media Detail`, `Character`, `Staff`, `Studio` render **primary title → native/romaji subtitle → metadata badges below** (`12dp` gap). Never duplicate data across zones on the same screen: airing countdown lives **only** in the hero badge row (not repeated in `PROGRESS`); `Format`/`Status` live **only** in the hero badge row (not repeated in TopBar or `DETAILS`); `Studio` lives **only** in `DETAILS` (not repeated in Synopsis footer); Manga `Country` filter renders **only** in the primary bar (not repeated in `More Filters`); remove tautological labels (`FULL TEXT`, `SIMILAR TITLES`, `ANILIST * API`, `VIEW →`, `OPEN →`, `2 ACTIVE`, repeated `312 VOLUMES` / `PEAK AT 80` / `SYNTHETIC DATA`). |
| **Unified header horizontal seam** | Sidebar/rail `.brand-box` and main `.top-bar` share a single `--topbar-h` height (`60dp` Expanded/Medium, `56dp` Compact, `52dp` short landscape) so the `2.5dp` bottom divider aligns continuously at `0.0dp` offset across the shell. |
| **No hover lift / pop-out** | Use retained-mode `pressable_surface_native` (tonal fill shift on hover only; inward `40ms` press slam flush into shadow bed; `0ms` under `reduced_motion`). |
| **Exact breakpoint & mid-width reflow** | `BreakpointState` ±`20dp` hysteresis (`>1024` Expanded, `600..=1024` Medium, `346..=599` Compact, `<=345` Compact 320). Reflow: tracker split & 5→3 Browse filters at `<=1180dp`; person hero (`200dp + 1fr`), stacked left-rail links, & 2-up Stats KPIs at `<=1120dp`; Detail topbar `Search AniList` icon-only at `<=640dp`; short-landscape (`<=620dp` height) tightens chrome, caps poster height, and sets modal max-height to `94%`. |
| **Ultra-wide containment** | Cap scrollable content width at `1360dp` centered so `1920px+` / `2560px` windows do not over-stretch cards or sparklines. |
| **Symmetry & grid seams** | Shared outer shadow gutters on scroll viewport only (zero duplicate right-padding inside child grids); exact 12→6→1 `bento_grid` seams; uniform `Tier 2` (`4dp`) sibling shadows; score `bar_chart` height `204dp` (`6×34dp` ruleline cadence); `span-12` when a grid holds a single item; `rec_strip` shows all 3 items (3rd spans 2 on compact). |
| **Dropdowns, tabs, & overlays** | **Zero** native OS `<select>` or `<input type="range">` equivalents — use `neo_brutalism_rune` `dropdown_with_highlight` (with viewport clamping & upward flip inside modals/sheets), `slider`, `date_picker`, and closed-border `tabs`. |
| **Safe areas, touch, & accessibility** | Apply OS safe-area insets to TopBar, BottomBar, bottom sheets, and toasts; `>=44dp` touch targets on touch platforms (including calendar days & toast dismiss); cap stacked toasts at 3 and keep them clear of open modal headers; modal Tab focus trap + initial focus; focusable/tappable heatmap squares, score bars, & schedule thumbnails; `aria-pressed` + full-date labels on calendar days; respect OS `reduced_motion`. |
| **State & action parity** | Unify search matching across `My List`, `Browse`, and Detail catalog search; keep clear `×` button synced live during typing; respect `defaultPrivate` on **every** entry-creation path; provide `UNDO` on all list mutations (including `START` and `Save Entry`); normalize `autoStartDate` / `autoComplete` / `updatedAt` consistently; wire live `scoreFormat`, `density`, `gridSize`, `highContrastFocus`, `weekStart`, & `showSpoilers`; keep card metadata readable plain text (`TV · Ep 9 in 1d 4h`, no card rating or corner overlays); use semantic theme tokens for avatar/portrait fills (no hardcoded light hexes). |
| **Banned widgets & copy** | No `marquee` / `marquee_with_pause`, no sidebar `Alt+1..6` shortcut badges, no "jump to screen" command palette, no redundant global topbar search (`Search AniList` on entity Detail routes only), no duplicate series title in Detail TopBar, and zero raw GraphQL identifiers (`genre_in`, `tag_in`, `SaveTextActivity`) in UI labels. |
| **Full Settings & Browse scope** | All 5 Settings tabs (`Account & Sync`, `Lists & Scoring`, `Appearance`, `Notifications & Privacy`, `Schedule & API`) with Custom Lists CRUD, confirm modals, & full default reset; full AniList `Page.media` Browse filters with active removable chips. |
| **Verification matrix** | Before calling Rust UI complete, test `1280×800`, `1920×1080`, `1024×768`, `768×1024`, `360×780`, `320×700`, and short landscape (`844×390`) in both Light Paper and Warm-Stone Dark Mode (`cargo test` + visual check). |
