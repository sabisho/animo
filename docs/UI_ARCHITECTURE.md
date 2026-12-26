# Animo — Modular Core / UI Skin Architecture

Animo is structured as a **4-crate Cargo workspace** so the entire visual language — layout, navigation chrome, animations, button placements, typography, overlays, and design library — can be swapped or redesigned without touching core logic, domain state, persistence, or the AniList API client.

## 1. Compiler-Enforced Boundaries

```text
animo-app (thin binary composition root; feature-selects active UI crate)
   ├── animo-core            (headless, zero UI/GPU/window/design-system dependencies!)
   ├── animo-tls             (runtime-loaded OpenSSL TlsConnector adapter for rune-http)
   └── animo-ui-neobrutalism (swappable skin #1: Neo-Brutalism v3.2 on rune + neo_brutalism_rune)
```

| Crate | Allowed Dependencies | Owns | Forbidden |
|---|---|---|---|
| `crates/animo-core` | First-party non-UI Rune crates (`rune-json`, `rune-time`, `rune-http`, `rune-url`, `rune-base64`, `rune-sha`, `rune-rand`, `rune-core`) | Domain models (`model.rs`), `Route`/`NavStack` (`router.rs`), `AppState` (`state/`), `AppAction`/`AppEffect`/`dispatch` (`actions/`), pure helpers (`helpers/`), JSON codecs (`codec.rs`, `cache_codec.rs`), API & cache (`api/`, `cache.rs`) | `rune` (UI/GPU/window), `neo_brutalism_rune`, colors, spacing, breakpoints, scroll handles, sidebar state, dropdown/calendar UI flags, animations |
| `crates/animo-tls` | OS TLS runtime loader (`libssl` `dlopen` on Unix) | `NativeTlsConnector` implementing `rune_http::TlsConnector` so `animo-core`, `animo-ui-neobrutalism`, and `animo-app` remain `#![forbid(unsafe_code)]` | UI widgets, domain logic |
| `crates/animo-ui-<skin>` | `animo-core`, `rune`, and that skin's design library (e.g. `neo_brutalism_rune`) | `UiState` (ephemeral chrome/animation/breakpoint/scroll state), theme adapters, shell layout, button placements, animations, components, screens, overlays | Business rules, score/meta formatting logic, auto-start/auto-complete rules, JSON/API/cache implementation, direct mutation bypassing `dispatch` |
| `crates/animo-app` | `animo-core`, optional feature-gated `animo-ui-*` crates | `main.rs` choosing which UI skin to launch | Any UI widgets, domain logic, or API code |

## 2. The Core ↔ UI Contract

Every UI skin crate talks to `animo-core` through **one narrow boundary**:

1. **Read model:** `animo_core::AppState` (domain data, `nav: NavStack`, `settings: Settings`, `overlay: Option<Overlay>`, `toasts: Vec<ToastItem>`, `today: SimpleDate`, `media: Vec<Media>`).
2. **Command input:** `animo_core::AppAction` passed into `animo_core::dispatch(&mut state, action) -> Vec<AppEffect>`.
3. **Host instructions:** `animo_core::AppEffect` (`ScrollToY(f32)`, `RestoreFocus(FocusSlot)`, `PersistSettings`, plus future `SyncRemote` / `Fetch*` effects) executed by the UI crate's shell/host in whatever way fits that design language.
4. **Pure helpers:** `animo_core::helpers::*` (`preferred_title`, `unit_label`, `total_of`, `format_card_meta`, `format_score`, `matches_media_query`, `normalize_auto_entry`, `create_entry_with_defaults`, `status_text`).
5. **UI-local state:** Kept inside the skin crate's own `UiState` (for example, `animo-ui-neobrutalism` owns `bp_state`, `choreography`, `sidebar_collapsed`, `sidebar_width_dp`, `scroll`, `open_dropdown_id`, `edit_date_picker_open`). Another skin is free to have completely different navigation (e.g., floating dock, command-first layout, 3D carousel) with zero changes to `animo-core`.

## 3. Recipe: Adding a Brand-New Skin / Design Language

1. Create `crates/animo-ui-<name>/Cargo.toml` depending on `animo-core`, `rune`, and your chosen design library.
2. Add `animo-ui-<name>` to workspace `members` and `[workspace.dependencies]` in root `Cargo.toml`.
3. Define your own `UiState` + `AppHostState { core: AppState, ui: UiState }` inside `crates/animo-ui-<name>/src/`.
4. Map domain types (`ThemeChoice`, `DensityChoice`, `NoticeTone`, `SimpleDate`, `FocusSlot`) to your skin's tokens, animations, and widget keys.
5. Render all `Route` variants from `state.core.nav.current`, dispatch every user intent via `animo_core::dispatch`, and execute returned `AppEffect`s.
6. Register `ui-<name> = ["dep:animo-ui-<name>"]` in `crates/animo-app/Cargo.toml` and call `animo_ui_<name>::run()` behind `#[cfg(feature = "ui-<name>")]` in `crates/animo-app/src/main.rs`.
7. **Verify zero regressions:**
   - `cargo test --workspace` (proves `animo-core` behavior is 100% intact)
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo tree -p animo-core` (proves `animo-core` still has zero UI/GPU/skin dependencies)
   - Build both skins independently: `cargo check -p animo-app --no-default-features --features ui-<name>`

## 4. Guardrails Against Drift

- When adding a new feature, **always** add the domain model + `AppAction` + `AppEffect` + unit test in `animo-core` FIRST, then wire it in `animo-ui-neobrutalism`.
- Never import `neo_brutalism_rune` (or `rune` UI types) in `animo-core` — Cargo prevents this automatically.
- Never duplicate pure logic (`format_card_meta`, `format_score`, `normalize_auto_entry`, toast cap, `NavStack` history) inside a UI crate.
