# Animo — Build Roadmap & Verification Matrix

## Phased Build Plan

1. **Phase 0 — Upstream Library Prep (optional first PR to `neobrutalist-rune`)**
   - Promote items from [UPSTREAM_LIBRARY_PROMOTIONS.md](UPSTREAM_LIBRARY_PROMOTIONS.md) (`Tier 1` sidebar `NavItem`, `poster_card`, `numeric_stepper`, `search_input`, `cast_pair_card`, verify closed-border `tabs`).
   - Run `cargo test` in `neobrutalist-rune`.
2. **Phase 1 — App Scaffold & Shell (100% Rune-Native)**
   - Initialize `Cargo.toml` with **only** `rune` + `neo_brutalism_rune` (zero third-party crates; see [RUNE_NATIVE_APIS.md](RUNE_NATIVE_APIS.md) and [ARCHITECTURE.md](ARCHITECTURE.md)).
   - Wire `configure_app_fonts`, `NeoBrutalismTheme::preset_for_mode(ctx.mode)`, `NavChoreography::sync_for_view`, unified `topbar_h` (`60dp`/`56dp`/`52dp`), `NavStack`, `overlay_host`, and `Escape` handler.
   - Implement `helpers.rs` (plus `rune::rune_json` / `rune::prefs` readiness) with unit tests (`format_card_meta`, `format_score`, `matches_media_query`, `normalize_auto_entry`, `status_text`).
3. **Phase 2 — All Screens on Synthetic Fixture Data**
   - Build `My List`, `Browse`, `Media Detail`, `Character`, `Staff`, `Studio`, `Schedule`, `Stats`, `Feed`, `Settings` + `Overlays` (`catalog_search`, `edit` + `date_picker`, `confirm`, capped `toasts`) strictly matching [DESIGN_BLUEPRINT.md](../DESIGN_BLUEPRINT.md) and composing `#2–#5` in `src/components/`.
   - Verify full responsiveness & Light/Dark parity before adding network complexity.
4. **Phase 3 — Live AniList GraphQL v2 Client & Cache (Rune-Native Crates)**
   - Implement `api/` using [ANILIST_GRAPHQL_REF.md](ANILIST_GRAPHQL_REF.md) and [RUNE_NATIVE_APIS.md](RUNE_NATIVE_APIS.md): `rune-http` (with pluggable TLS — prefer OS-native TLS first) + `rune::rune_json` + `rune::task` / `rune::Latest` (`POST https://graphql.anilist.co`, `429 Retry-After` backoff, rate-limit header tracking).
   - Add local cache (`cache/`) in `rune::dirs::AppDirs::cache()` with atomic writes + `rune::image::ImageCache` poster cache + `rune::network` reachability / `Offline Read-Only` mode + JSON export via `rune::file_dialog`.
5. **Phase 4 — OAuth2 Auth & Mutations (Rune-Native Crates)**
   - Wire OAuth2 Bearer/PKCE flow using `rune::open_url`, `rune-url`, `rune-base64`, `rune-sha`, `rune-rand`, and `rune::credentials::Credentials::system()` (`Viewer`, `MediaListCollection`, notifications).
   - Wire optimistic mutations with `UNDO` toasts (`SaveMediaListEntry`, `DeleteMediaListEntry`, `ToggleFavourite`, `SaveTextActivity`, `ToggleLike`).
6. **Phase 5 — Final Hardening & Packaging**
   - Desktop + mobile packaging targets, safe-area validation on real devices, keyboard focus audit, `cargo tree --depth 1` zero-unapproved-crate check, `cargo test`, `cargo clippy --all-targets -- -D warnings`, and full 7-viewport visual matrix check.

## Mandatory Verification Matrix (Every UI PR)

Check **Light Paper** and **Warm-Stone Dark Mode** across all 7 viewport sizes:

| Viewport | Size | Key Checks |
|---|---|---|
| Ultra-wide | `1920×1080` | Scroll content centered at `1360dp` max width; sparklines/bars crisp |
| Desktop | `1280×800` | Continuous `60dp` header seam; 12-col seams; tactile sidebar buttons |
| Mid-desktop | `1024×768` | Stacked tracker split & 3-col Browse filters; rail mode |
| Medium | `768×1024` | `64dp` Icon Rail; 2-up Stats KPIs; stacked Detail rail buttons |
| Compact | `360×780` | `BottomBar` + safe area; 2-col poster grid; readable meta line; bottom sheets |
| Compact narrow | `320×700` | 1-col poster & facts grids; zero horizontal overflow; `44dp` touch targets |
| Short landscape | `844×390` | `52dp` header; poster height capped; single-scroll modals (`94%` max height) |

Also confirm:
- `0` banned patterns (`marquee`, sidebar `Alt+1..6`, jump-to-screen palette, hover-lift pop-outs, `opacity: 0.5` disabled states, corner poster overlays, redundant `OPEN` buttons).
- `Escape` unwinds dropdown → calendar → overlay (`focus_return`) → dossier `nav_stack`.
- `reduced_motion` snaps all transitions to `0ms`.
