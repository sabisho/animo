# Agent Instructions — Animo (100% Rune-Native Neo-Brutalism v3.2 App)

Animo is a cross-platform (desktop + mobile) native Rust AniList client built **100% on `anomalyco/rune` + `neo_brutalism_rune` (`Neo-Brutalism v3.2`)** — both the application architecture and the entire design system use Rune itself.

## Golden Rule (Rule #0 — Mandatory Before Writing Any Code or Adding Any Crate)
**Always use native framework (`anomalyco/rune` + `neo_brutalism_rune` / RuneKit) crates, APIs, features, and methods for everything.**
- Before implementing *any* capability (JSON, HTTP, URL parsing, async/background tasks, debounced requests, state machines, images, SVG, file paths, settings persistence, atomic writes, credentials, hashing, base64, clocks/dates, offline status, notifications, dialogs, clipboard), inspect the **downloaded** pinned `anomalyco/rune` checkout (`$RUNE_CHECKOUT_DIR` inside `devenv shell`, or `~/.cargo/git/checkouts/rune-*/fe9b5cf/crates/`) and [docs/RUNE_NATIVE_APIS.md](docs/RUNE_NATIVE_APIS.md) first.
- **Never** add a third-party crate (`tokio`, `reqwest`, `serde`, `serde_json`, `chrono`, `directories`, `base64`, `sha2`, `url`, `image`, `keyring`, etc.) when Rune provides a first-party equivalent (`rune::task`, `rune::Latest`, `rune::rune_json`, `rune-http`, `rune-url`, `rune-time`, `rune::dirs`, `rune::prefs`, `rune::image`, `rune::credentials`, `rune-base64`, `rune-sha`, `rune::network`, `rune::machine`, etc.).
- **Only** opt into a third-party crate when Rune genuinely has **no** native crate, API, or OS bridge for that capability — and document the exact gap and reason in `docs/RUNE_NATIVE_APIS.md` and `Cargo.toml`.

## Start Here (Token-Saving Routing)
Read only what your task needs — do **not** scan the whole repo or re-research APIs already documented in `docs/`:
- **Docs index:** [docs/README.md](docs/README.md)
- **Modular Core ↔ UI skin architecture:** [docs/UI_ARCHITECTURE.md](docs/UI_ARCHITECTURE.md)
- **Verified Rune-native crates & APIs:** [docs/RUNE_NATIVE_APIS.md](docs/RUNE_NATIVE_APIS.md)
- **Tokens, breakpoints, & locked card/screen rules:** [docs/DESIGN_TOKENS_QUICKREF.md](docs/DESIGN_TOKENS_QUICKREF.md)
- **Rust crate structure, routing, & helpers:** [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- **AniList GraphQL v2 queries, mutations, & limits:** [docs/ANILIST_GRAPHQL_REF.md](docs/ANILIST_GRAPHQL_REF.md)
- **Upstream `neo_brutalism_rune` backlog:** [docs/UPSTREAM_LIBRARY_PROMOTIONS.md](docs/UPSTREAM_LIBRARY_PROMOTIONS.md)
- **Build phases & 7-viewport test matrix:** [docs/BUILD_ROADMAP.md](docs/BUILD_ROADMAP.md)
- **Finalized full spec:** [DESIGN_BLUEPRINT.md](DESIGN_BLUEPRINT.md) · **Visual prototype:** [design/animo-mockup.html](design/animo-mockup.html)

## Workspace Skills (Load on Demand)
- `animo-design-system` — any UI, layout, card, header, overlay, or styling work
- `animo-new-screen` — adding, modifying, or removing routes, screens, dossiers, or overlays
- `animo-anilist-api` — AniList GraphQL v2 queries, mutations, auth, caching, or rate limits

## Non-Negotiable Rules
1. **100% Rune-native first:** Zero unnecessary third-party crates. Reuse `rune` + sibling `anomalyco/rune` crates (same pinned `rev`) and `neo_brutalism_rune` widgets/tokens.
2. **Strict Core / UI separation:** `crates/animo-core` MUST remain headless (no `rune` UI/GPU/window, no `neo_brutalism_rune`, no colors/breakpoints/scroll/animation fields). Every UI skin crate (`crates/animo-ui-*`) reads `animo_core::AppState`, sends `AppAction` through `animo_core::dispatch`, executes returned `AppEffect`s, and keeps chrome state in its own `UiState`. See [docs/UI_ARCHITECTURE.md](docs/UI_ARCHITECTURE.md).
3. **Zero hardcoded styling:** Use `neo_brutalism_rune` widgets and `skin` tokens exclusively. Promote reusable missing widgets to `crates/neo_brutalism_rune/` instead of hacking custom chrome inside Animo.
3. **No soft effects or hover-lift:** `0dp` radius, `2.5dp` snapped borders, hard `0dp`-blur shadows, diagonal WGSL `Hatch` for disabled controls (never `opacity: 0.5`), `.wrap()` / `.single_line().clip_x()` (never `truncate_fade()`), tonal hover only + inward `40ms` slam (`0ms` reduced motion).
4. **Shell defaults:** Wrap `AppSpec` with `configure_app_fonts(...)`, borrow `NeoBrutalismTheme::preset_for_mode(ctx.mode)`, call `chor.sync_for_view(bp, ctx.reduced_motion)`, mount overlays inside `overlay_host(...)` using `*_with_return`, and unify `Brand` + `TopBar` height (`60dp` / `56dp` / `52dp`).
5. **Locked UX bans:** No `marquee` / `marquee_with_pause`, no sidebar `Alt+1..6` badges, no "jump to screen" command palette, no global topbar search (`Search AniList` on dossier routes only), no corner badges or ratings on poster cards, no redundant `OPEN` buttons where card/title already opens the dossier, no raw GraphQL names in UI labels.
6. **Title-First & zero redundancy:** Primary title first on all dossiers and poster cards (no kicker badges above titles). Readable card meta (`TV · Ep 9 in 1d 4h`, `Movie · Released 2025`, `Manga · 6 vol · 2022`). Never repeat the same datum across zones on the same screen.
7. **80 / 15 / 5 restraint:** At most **1** `StatCardVariant::AccentHero` per screen; reserve `accent.primary` for the single primary CTA or active state.
8. **Verify:** Run `cargo test`, `cargo clippy --all-targets -- -D warnings`, check `cargo tree --depth 1` for zero unapproved third-party crates, and verify Light Paper + Warm-Stone Dark Mode across `1920×1080`, `1280×800`, `1024×768`, `768×1024`, `360×780`, `320×700`, and `844×390` (`DESIGN_BLUEPRINT.md` Section 7).
