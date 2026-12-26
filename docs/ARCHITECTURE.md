# Animo — Native Rust Architecture (100% Rune-Native)

Exact technical blueprint for scaffolding and extending **Animo** using **100% `anomalyco/rune` + `neo_brutalism_rune` native APIs, crates, and design system**.

> **Golden Rule:** Never add third-party crates (`tokio`, `reqwest`, `serde`, `serde_json`, `chrono`, `directories`, `base64`, `sha2`, `url`, `image`, `keyring`, etc.) when Rune already provides a native equivalent. Always check [RUNE_NATIVE_APIS.md](RUNE_NATIVE_APIS.md) and the downloaded pinned Rune checkout (`$RUNE_CHECKOUT_DIR/crates/`) first.

## 1. Crate Pins (`Cargo.toml`)

Match `sabisho/neobrutalist-rune` exactly (Rust edition 2024). Phase 1–2 require **only two direct dependencies** — zero external crates:

```toml
[package]
name = "animo"
version = "0.1.0"
edition = "2024"
rust-version = "1.99.1"

[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
neo_brutalism_rune = { git = "https://github.com/sabisho/neobrutalist-rune.git", tag = "v1.1.1" }
# Phase 3–4 first-party Rune sibling crates (exact same URL + rev; add only when needed):
# rune-http   = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
# rune-url    = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
# rune-time   = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
# rune-base64 = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
# rune-sha    = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
# rune-rand   = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
# rune-notify = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }
```

Already re-exported directly from `rune::*` (zero extra `Cargo.toml` entries needed):
- `rune::rune_json` (`parse`, `Tape`, `Node`, `Value`, `JsonWriter`, `to_string`) — JSON
- `rune::task::{spawn, serve}` & `rune::Latest` + `rune::Waker` — background workers & debounced requests
- `rune::machine` — explicit state machines with `Attempt` fencing
- `rune::image` — poster/avatar decoding, `ImageCache`, SVG sanitization, GPU upload
- `rune::dirs::AppDirs` & `rune::prefs::Prefs` — platform folders & atomic settings JSON
- `rune::credentials::Credentials::system()` — OS keychain / Credential Manager / Keystore / Secret Service
- `rune::network::{NetworkStatus, NetworkKind}` — native offline/reachability transitions
- `rune::time` — cross-platform clocks (`Instant`, `SystemTime`, `LocalTime`)
- `rune::open_url`, `rune::clipboard`, `rune::file_dialog`, `rune::edit::TextEdit`

> **Development tip:** While promoting widgets upstream, temporarily override `neo_brutalism_rune` with a local `path` dependency (or `[patch]`), then restore the `git` tag once merged.
> **TLS note:** `rune-http` uses pluggable `IoStream` / `TlsConnector` traits and ships zero bundled TLS. In Phase 3, wire OS-native TLS first; only add a minimal TLS crate if a target has no usable OS-native TLS binding (and document why in `RUNE_NATIVE_APIS.md`).

## 2. Module Tree (4-Crate Workspace)

See [UI_ARCHITECTURE.md](UI_ARCHITECTURE.md) for the compiler-enforced Core ↔ UI skin boundary and recipe for adding a new skin.

```text
Cargo.toml                   # Workspace (resolver = "3", pinned anomalyco/rune rev = fe9b5cf)
crates/
├── animo-core/              # Headless core (ZERO rune UI/GPU/window, ZERO neo_brutalism_rune!)
│   ├── Cargo.toml           # Deps: rune-base64, rune-core, rune-http, rune-json, rune-rand, rune-sha, rune-time, rune-url
│   └── src/
│       ├── lib.rs           # Clean public API re-exports (#![forbid(unsafe_code)])
│       ├── model.rs         # Domain types: SimpleDate, Media, MediaListEntry, Settings, Overlay, ToastItem
│       ├── router.rs        # Route, DetailTab, HistoryEntry, NavStack (scroll/tab back-stack)
│       ├── actions/         # mod, browse_fetch, list_mutations, mutation_sync, session
│       ├── state/           # mod, caches (generic LRU helper), tests
│       ├── codec.rs         # Settings & synced-list rune_json codecs (zero serde)
│       ├── cache_codec.rs   # Browse, dossier, & feed rune_json codecs
│       ├── helpers/         # mod (card meta, score fmt, date fmt, auto-entry), rich_text, tests
│       ├── api/             # mod, auth, mutations, queries, parser/{mod,detail,feed,tests}
│       └── cache.rs         # LocalStore (AppDirs, Prefs, SWR TTLs, symlink/size/0600 hardening)
│
├── animo-tls/               # Runtime-loaded OpenSSL TlsConnector adapter for rune-http
│   ├── Cargo.toml
│   └── src/                 # lib.rs, unix.rs
│
├── animo-ui-neobrutalism/   # Swappable UI skin #1 (Neo-Brutalism v3.2 via rune + neo_brutalism_rune v1.1.1)
│   ├── Cargo.toml           # Deps: animo-core, animo-tls, rune, rune-base64, rune-rand, rune-sha, neo_brutalism_rune
│   └── src/
│       ├── lib.rs           # run(), AppSpec, CJK fallback validation, off-UI cache/session restore
│       ├── oauth_server.rs  # Hardened 127.0.0.1:19876 loopback OAuth2 callback server
│       ├── theme.rs         # Skin adapters, SCORE_PRESETS, score_preset_index, render_rich_paragraphs
│       ├── shell/           # mod, bg, disk_io, images, effects (spawn_swr_fetch), nav_icons, tests
│       ├── components/      # cast_pair_card, controls, dossier, poster_card, top_bar
│       └── views/           # browse/, detail/, entities/, feed, my_list, overlays, schedule, settings/, stats
│
└── animo-app/               # Thin binary composition root (feature flags choose active UI skin)
    ├── Cargo.toml           # default = ["ui-neobrutalism"]
    └── src/
        └── main.rs          # ~11 lines: launches selected UI crate (#![forbid(unsafe_code)])
```

## 3. Core Routing & Navigation State (`router.rs`)

```rust
pub enum Route {
    MyList,
    Browse,
    Schedule,
    Stats,
    Feed,
    Settings,
    Detail { media_id: i32 },
    Character { id: i32 },
    Staff { id: i32 },
    Studio { id: i32 },
}

pub struct HistoryEntry {
    pub route: Route,
    pub scroll_offset: f32,
    pub detail_tab: DetailTab,
}
```

- **Top-level `route_key`s:** `"my_list"`, `"browse"`, `"schedule"`, `"stats"`, `"feed"`, `"settings"`.
- **Dossier `route_key`s:** `"detail:{media_id}"`, `"character:{id}"`, `"staff:{id}"`, `"studio:{id}"`.
- Navigating between top-level routes clears `nav_stack` and preserves `scroll_by_route`.
- Pushing a dossier pushes `HistoryEntry` onto `nav_stack`. `[← Back]` and `Escape` pop it and restore exact `scroll_offset` and `detail_tab`.
- Active sidebar/rail highlight stays on `origin_top_level_route` while inside any nested dossier.
- **No `Alt+1..6` keycap badges** inside sidebar/rail, and **no "jump to screen" command palette**.
- **`Escape` precedence:** Open dropdown → open calendar picker → active modal/sheet overlay (restoring `focus_return`) → pop dossier `nav_stack`.

## 4. Pure Shared Helpers (`helpers/`)

Implement these exact pure functions with unit tests (mirroring finalized `design/animo-mockup.html`):

1. `format_card_meta(media, has_entry) -> String`
   - Airing w/ countdown: `"TV · Ep 9 in 1d 4h"` (lowercase `d/h/m`, strip leading zeros like `04h → 4h`)
   - Airing w/o countdown: `"TV · Airing · 2026"`
   - Movie: `"Movie · 112 min · 2025"` (tracked) / `"Movie · Released 2025"` (unowned Browse, where bar shows `"112 min · Studio"`)
   - Finished Anime: `"OVA · Finished 2026"`, `"TV · Finished 2025"`
   - Upcoming Anime: `"ONA · Summer 2026"` (fallback `"ONA · Upcoming"`)
   - Hiatus / Cancelled: `"TV · On hiatus"` / `"TV · Cancelled 2025"`
   - Manga Ongoing: `"Manga · Ongoing 2021"`
   - Manga Finished: `"Manga · 6 vol · 2022"` (fallback `"Manga · Finished 2022"`)
   - Manga Hiatus: `"Novel · On hiatus · 4 vol"` (fallback `"Novel · On hiatus"`)
   - Manga One-shot: `"One-shot · 2025"` (Browse bar shows imprint only — never repeats `"One-shot"`)
2. `format_score(score_0_100: i32, format: ScoreFormat) -> String`
   - Supports `POINT_100`, `POINT_10_DECIMAL`, `POINT_10`, `POINT_5`, `POINT_3`.
3. `matches_media_query(media, query: &str) -> bool`
   - Unified across `My List`, `Browse`, and Detail catalog search: matches preferred title, Romaji, Native, studio, genres, and tags.
4. `normalize_auto_entry(entry: &mut MediaListEntry, max: Option<i32>, settings: &Settings, today: NaiveDate) -> bool`
   - Shared across `+1`, `detail-status`, and `Save Entry`: applies `auto_start_date`, `auto_complete`, sets `completed_at` & clamps `progress = max` when `COMPLETED`, updates `updated_at`.
5. `status_text(status, media_type) -> &'static str`
   - Includes `ALL => "All Entries"` so empty states never leak raw enums.
6. `short_toast_cap`
   - Keep max `3` visible toasts; always attach `undo` closure to `progress`, `start`, `plan`, `status`, `score`, `save_entry`, `remove_entry`, and custom-list removal.
7. `default_private`
   - Respect `settings.default_private` on **every** entry creation path (`add_to_planning`, `update_progress` on unowned media, and Edit Entry draft for unowned media).

## 5. Shell, Motion & Performance Checklist

- Wrap `AppSpec` with `configure_app_fonts(...)`.
- Borrow `NeoBrutalismTheme::preset_for_mode(ctx.mode)` inside `view()` (zero per-frame allocation).
- Call `chor.sync_for_view(bp, ctx.reduced_motion)` inside `view()` so cold launches at `320dp` snap cleanly to `BottomBar`.
- Mount every overlay inside `overlay_host(shell, overlays)` using `*_with_return`.
- Drive both sidebar/rail brand header and main `TopBar` from a single `topbar_h_dp` constant (`60.0` desktop/medium, `56.0` compact, `52.0` short landscape `<= 620.0`).
- **Do NOT mount `marquee` or `marquee_with_pause`** anywhere in Animo.
- Cap scroll viewport inner content at `1360.0dp` centered for ultra-wide monitors (`1920px+`).
- Use retained-mode `pressable_surface_native` for cards and tactile sidebar buttons (tonal hover only, inward `40ms` slam flush into shadow bed, `0ms` under `reduced_motion`).
- Keep live clear `×` buttons mounted (show/hide without unmounting text inputs) so IME/cursor focus never breaks during typing.
