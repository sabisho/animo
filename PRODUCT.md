# Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

## Stack

Rust desktop + mobile native app built on `anomalyco/rune` (pinned to `rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75"`) and `neo_brutalism_rune` (`git = "https://github.com/sabisho/neobrutalist-rune.git"`, `tag = "v1.1.1"`), using a 4-crate workspace (`animo-core`, `animo-tls`, `animo-ui-neobrutalism`, `animo-app`) backed by the AniList GraphQL API v2 (`https://graphql.anilist.co`).

## Users

Anime and manga fans who actively track watching/reading progress across desktop and mobile devices. They want fast episode/chapter logging, uncluttered poster-first browsing, rich media detail pages with full readable synopses, and a single keyboard- and touch-friendly client synced to AniList.

## Product Purpose

**Animo** is a cross-platform (desktop + mobile) native AniList client written in Rust. It lets users manage their Anime and Manga lists, browse seasonal and trending catalogs, track weekly airing countdowns, inspect full series details, log progress (`+1 EP` / `+1 CH` / `Plan to Watch` / `Plan to Read`), view watch/read statistics, and follow notifications and social activity — all through a strict, zero-deviation Neo-Brutalism v3.2 interface powered by `neo_brutalism_rune`.

## Positioning

A GPU-rendered native Rust AniList client with zero web-wrapper overhead, deterministic Neo-Brutalism v3.2 chrome from `neo_brutalism_rune`, and seamless responsive reflow from wide desktop sidebars (`> 1024dp`) through tablet icon rails (`600–1024dp`) down to phone bottom bars (`< 600dp` / `320dp`).

## Operating Context

- **Quick logging:** Mid-session episode or chapter increment from `My List` cards, `Schedule`, or `Media Detail`.
- **Deep inspection:** Reading full synopses, checking episode totals/airing countdowns, exploring relations/characters/staff, scoring, and updating dates or notes on `Media Detail`.
- **Discovery:** Searching and filtering seasonal anime and manga on `Browse` and planning future watches/reads.
- **Review & social:** Checking weekly `Schedule`, personal `Stats`, and `Feed` (airing notifications + activity timeline).
- **Offline / anonymous browsing:** Public AniList queries (search, browse, schedule, detail) work without authentication; mutations (`SaveMediaListEntry`, likes, status posts) require OAuth 2.0 Bearer auth.

## Capabilities and Constraints

- **API backend:** AniList GraphQL API v2 (`https://graphql.anilist.co`) — single POST endpoint.
  - Rate limit awareness: ~90 req/min anonymous; handle `429 Too Many Requests` with `Retry-After` backoff and cached reads.
  - Authentication: OAuth 2.0 access token stored securely for user-scoped queries (`Viewer`, `MediaListCollection`, notifications) and mutations (`SaveMediaListEntry`, `DeleteMediaListEntry`, `SaveTextActivity`, `ToggleLike`, `ToggleFavourite`).
  - Supported media types: `ANIME` and `MANGA` (separate list contexts, distinct copy: `Plan to Watch` / `EP` vs `Plan to Read` / `CH` + `VOL`).
  - Supported list statuses: `CURRENT`, `PLANNING`, `COMPLETED`, `PAUSED`, `DROPPED`, `REPEATING`.
  - Title languages: Romaji, English, Native (configurable in Settings).
  - Score formats: `POINT_100`, `POINT_10_DECIMAL`, `POINT_10`, `POINT_5`, `POINT_3`.
- **Design system constraint (binding):** Strictly consume `neo_brutalism_rune` (`sabisho/neobrutalist-rune` v1.1.1 / Neo-Brutalism v3.2) widgets, layout primitives, tokens, shaders, typography, and motion physics. Zero custom styling deviations; any genuinely reusable new widget belongs in `crates/neo_brutalism_rune/`.
- **Undecided facts:** Exact crate/binary packaging targets for iOS/Android distribution, local SQLite vs JSON cache layer, and exact OAuth redirect URI scheme for desktop vs mobile.

## Brand Commitments

- **App name:** Animo (matching workspace `/home/sabisho/Projects/animo`).
- **Binding visual authority:** `sabisho/neobrutalist-rune` (Neo-Brutalism v3.2, `neo_brutalism_rune` crate) — Light Mode (`#F4F4F0` paper canvas, `#000000` ink, `#FFE600` acid yellow) and Warm-Stone Dark Mode (`#16161A` charcoal canvas, `#827F77` warm-stone border/shadow ink, `#E5C947` yellow).

## Evidence on Hand

- Design system repo: `https://github.com/sabisho/neobrutalist-rune` (local copy inspected at `/home/sabisho/Projects/UI-Styles/NeoBrutalism/Rust-Library(RuneKit)`).
- Workspace `/home/sabisho/Projects/animo` is currently greenfield (no Rust source yet).
- Interactive mockup uses clearly labeled synthetic AniList-shaped sample data until live API wiring is implemented.

## Product Principles

1. **Poster-first, clutter-free lists:** List cards surface only essential scan targets (poster, format, title, progress, score, quick `+1`) and keep metadata noise on the Detail page.
2. **One-tap / one-key progress logging:** Incrementing an episode or chapter, switching status, or adding to Plan to Watch/Read should never bury the user in nested forms.
3. **Full synopsis, comfortable reading:** The Detail page gives the synopsis dedicated, un-truncated, comfortably measured room rather than cramping it inside a hero overlay.
4. **Desktop speed meets mobile thumb reach:** Full sidebar + `Escape` back/close + dedicated `Search AniList` on Detail pages; bottom bar + swipeable bottom sheets + generous touch targets on narrow screens (`320dp+`). No sidebar shortcut badges (`Alt+1..6`) and no "jump to screen" command palette.
5. **Strict design-system purity:** Never bypass `neo_brutalism_rune` tokens or widgets; promote reusable needs upstream.

## Accessibility & Inclusion

- Light and Warm-Stone Dark Mode parity respecting system preference or explicit override.
- `reduced_motion` support (`0ms` instant transitions, paused marquees and striped progress overlays).
- Keyboard focus trapping in overlays with `focus_return` on `Escape`, plus double-stroke/inset focus rings.
- Disabled controls use procedural diagonal WGSL hatch (never `opacity: 0.5`).
- Colorblind-safe status/trend badges (`▲`/`▼` glyphs) and crisp `tabular_nums` on all episode/chapter counts, scores, and countdown timers.
