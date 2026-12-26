# ANIMO

**A native Rust AniList client draped in Neo-Brutalism v3.2.**

Zero web wrappers. Hard `0dp` corners, `2.5dp` ink borders, flat offset shadows, and responsive GPU rendering — powered entirely by [`anomalyco/rune`](https://github.com/anomalyco/rune) and [`neo_brutalism_rune`](https://github.com/sabisho/neobrutalist-rune).

---

## Features

- **My List** — Separate Anime and Manga libraries with paginated poster grids, status tabs, instant `+1 EP` / `+1 CH` logging, quick score/status edits, and undo toasts.
- **Browse** — Seasonal airing anime default, live AniList GraphQL v2 search, format/status/genre/year filters, active filter chips, and paginated results.
- **Schedule** — Weekly airing calendar and episode countdowns across desktop and compact mobile layouts.
- **Stats** — Watch/read KPIs, score distribution charts, status breakdowns, and favourite counts derived from your library.
- **Feed** — Live AniList notifications and activity timeline with refresh and read-state controls.
- **Dossiers** — Dedicated **Media Detail** (Overview, Cast & Staff, Relations, rich Reviews & Stats), **Character**, **Staff**, and live year-grouped, paginated **Studio** catalog pages.
- **Offline-Resilient Sync** — Optimistic mutations with rollback, retry, offline guards, bounded LRU caches, atomic local persistence, and OAuth 2.0 Implicit Grant sign-in.
- **Adaptive Chrome** — Smooth reflow across wide sidebar (`> 1024dp`), tablet icon rail (`600–1024dp`), bottom nav (`< 600dp`), and short landscape (`844×390`).
- **Light & Warm-Stone Dark Mode** — Full CJK font fallback (`Title Language: Romaji / English / Native`), five score formats, `reduced_motion` support, and keyboard focus management.

## Architecture

Animo strictly separates headless domain logic from its swappable GPU UI skin:

| Crate | Responsibility |
| :--- | :--- |
| [`crates/animo-core`](crates/animo-core) | Headless state, router, `dispatch` reducer/effects, AniList GraphQL v2 client, caches, and persistence. Zero UI or windowing dependencies. |
| [`crates/animo-tls`](crates/animo-tls) | Native TLS bridge for HTTPS AniList requests. |
| [`crates/animo-ui-neobrutalism`](crates/animo-ui-neobrutalism) | Neo-Brutalism v3.2 skin built on `neo_brutalism_rune` (`v1.1.1`) — layout shell, views, components, async image cache, disk-IO worker, and OAuth loopback server. |
| [`crates/animo-app`](crates/animo-app) | Thin binary composition root selecting the active UI skin. |

### Pinned Stack

- **Rust** `1.99.1` (edition `2024`)
- **`anomalyco/rune`** @ `fe9b5cf` (plus sibling `rune-base64`, `rune-core`, `rune-http`, `rune-json`, `rune-rand`, `rune-sha`, `rune-time`, `rune-url`)
- **`neo_brutalism_rune`** @ `v1.1.1`

## Getting Started

Enter the reproducible development shell (requires [devenv](https://devenv.sh)):

```bash
devenv shell
```

Build and run:

```bash
cargo run
```

Verify tests, lints, and dependency isolation:

```bash
cargo test --workspace --no-fail-fast
cargo clippy --workspace --all-targets -- -D warnings
animo-check-deps
```

### Headless Snapshots

Render any scene directly on the GPU without an interactive window:

```bash
cargo build -p animo-app
./target/debug/animo --snap out.png --scene detail --size 1280x800
```

Available environment variable:
- `ANIMO_CJK_FONT` — optional path to a CJK `.ttc`/`.otf` font file to override system Noto Sans CJK / Unifont discovery.

## Documentation

- [docs/README.md](docs/README.md) — Documentation index
- [DESIGN_BLUEPRINT.md](DESIGN_BLUEPRINT.md) — Full finalized design specification
- [docs/UI_ARCHITECTURE.md](docs/UI_ARCHITECTURE.md) — Core ↔ UI skin boundary rules
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Crate layout, routing, and state flow
- [docs/ANILIST_GRAPHQL_REF.md](docs/ANILIST_GRAPHQL_REF.md) — AniList GraphQL v2 reference
- [docs/RUNE_NATIVE_APIS.md](docs/RUNE_NATIVE_APIS.md) — Verified Rune-native crates and APIs
- [docs/DESIGN_TOKENS_QUICKREF.md](docs/DESIGN_TOKENS_QUICKREF.md) — Tokens, breakpoints, and locked UX rules

---

Built with 100% native Rust and Rune. Zero third-party runtime bloat.
