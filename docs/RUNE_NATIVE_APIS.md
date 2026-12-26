# Animo — Verified Rune-Native API Reference (`anomalyco/rune` @ `fe9b5cf`)

> **GOLDEN RULE:** Always implement features with `anomalyco/rune` and `neo_brutalism_rune` native crates, APIs, and methods first. **Never** add a third-party crate (`tokio`, `reqwest`, `serde`, `serde_json`, `chrono`, `directories`, `base64`, `sha2`, `url`, `image`, etc.) when Rune already ships an equivalent.

## Mandatory Agent Lookup Procedure (Before Adding Any Crate)

1. Check the **downloaded** pinned `anomalyco/rune` checkout first (zero web search needed):
   ```sh
   RUNE=$(ls -d ~/.cargo/git/checkouts/rune-*/fe9b5cf 2>/dev/null | head -n1)
   ls "$RUNE/crates"
   ```
   (Inside `devenv shell`, use `$RUNE_CHECKOUT_DIR` or run `rune-apis`.)
2. Check re-exports already available directly under `rune::*` (`$RUNE/crates/rune/src/lib.rs`) and components in `neo_brutalism_rune` (`COMPONENT_CATALOG.md`).
3. Check sibling first-party crates in `$RUNE/crates/` (pinned to the **exact same** `git` URL and `rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75"` — never mix revs).
4. **Only** add a third-party crate if Rune truly has **no** native crate/API/OS-bridge for that capability. Record the exact reason and gap in `docs/ARCHITECTURE.md` and `Cargo.toml`.

## Verified Animo Capability → Rune-Native Mapping

All entries below were verified directly against `anomalyco/rune` rev `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`.

| Capability | Use This (1st-Party Rune) | Access Path / Crate | Replaces (Do NOT Add) | Notes / Caveats |
|---|---|---|---|---|
| **UI, Layout, Motion, Input, Windows, Headless Testing** | `rune` + `neo_brutalism_rune` | `rune`, `neo_brutalism_rune` | `egui`, `iced`, `tauri`, `winit`, etc. | `El`, `AppSpec`, `Runtime`, `rune-layout`, `rune-motion`, `neo_brutalism_rune` v3.2 design system. |
| **Background Tasks & Async Offload** | `rune::task::{spawn, serve}` | Built into `rune` (`rune-core/src/task.rs`) | `tokio`, `async-std`, `rayon` | Runs on shared worker pool natively and JSPI fibers on `wasm32`. |
| **Debounced Latest-Wins Requests (Search, Fetch)** | `rune::Latest` + `rune::Waker` | Built into `rune` (`rune-core/src/latest.rs`) | `tokio::sync`, manual debounce crates | Drops stale replies automatically and wakes UI thread so `poll` applies latest result. |
| **Explicit State Machines (Async / Timed / Modal)** | `rune::machine` | Built into `rune` (`rune-core/src/machine.rs`) | `statig`, `smlang` | Pure `step(state, event) -> Effects` with `Attempt` fencing tokens. |
| **JSON Parsing & Serialization** | `rune::rune_json` (`parse`, `Tape`, `Node`, `Value`, `JsonWriter`, `to_string`) | Built into `rune` (`json` default feature) / `rune-json` | `serde`, `serde_json` | Zero-dependency, `#![no_std]`, `#![forbid(unsafe_code)]`, RFC 8259 flat-tape JSON. |
| **HTTP/1.1 Transport** | `rune-http` (`Client`, `ClientConfig`, `Request`, `Response`, `Headers`, `ChunkedReader`, `ProxyConfig`) | Sibling crate `rune-http` (same `rev`) | `reqwest`, `ureq`, `hyper` | Zero-dependency, `#![forbid(unsafe_code)]`, strict RFC 9112, deadlines, `CONNECT` proxy. **TLS caveat:** `rune-http` uses pluggable `IoStream` + `TlsConnector` (does not bundle TLS). Prefer OS-native TLS bindings (Schannel / `Security.framework` / runtime OpenSSL) first; only add a minimal TLS crate if a target lacks a usable OS-native path. |
| **URL & Query / Form Encoding** | `rune-url` (`Url`, `percent_encode`, `form::Serializer`, `query_pairs`) | Sibling crate `rune-url` (same `rev`) | `url`, `percent-encoding`, `serde_urlencoded` | Zero-dependency WHATWG URL parser + `application/x-www-form-urlencoded`. |
| **Images, Posters, Avatars, SVG, Encoding** | `rune::image` (`Image`, `ImageCache`, `decode_rgba_scaled`, `probe_raster`, `encode_png_rgba8`, `encode_jpeg_rgb8`, `encode_webp_lossless`, `sanitize_svg`) | Built into `rune` (`rune-image`) | `image`, `resvg`, `webp` | Decodes off-UI via `rune_core::task::spawn`; includes GPU mipmaps & shelf atlas. |
| **Platform Directories (`config`, `data`, `cache`, `state`, `logs`)** | `rune::dirs::AppDirs` | Built into `rune` (`rune-core/src/dirs.rs`) | `directories`, `dirs` | Honours `XDG_*`, macOS/iOS Library, Windows `%APPDATA%`/`%LOCALAPPDATA%`, Android `filesDir`/`cacheDir`, and `RUNE_DIRS_ROOT` test isolation. |
| **App Settings Persistence (`prefs.json` / `localStorage`)** | `rune::prefs::Prefs` | Built into `rune` (`rune-core/src/prefs.rs`) | `confy`, custom JSON config crates | Atomic temp+rename + sibling lock on native, `localStorage` on web, backed by `rune-json`. |
| **Atomic File Writes (Cache / Exports)** | `rune_core::fs::{write_atomic, write_atomic_nosync, write_atomic_with}` | `rune-core` (same `rev` if used directly) | `tempfile`, `atomic-write-file` | Temp file (`create_new(true)`) + `sync_all` + rename; safe across platforms. |
| **OAuth2 Token & Secret Storage** | `rune::credentials::Credentials::system()` | Built into `rune` (`rune-shell/src/credentials.rs`) | `keyring`, `secret-service` | Keychain (macOS/iOS), Credential Manager (Windows), Keystore AES-256-GCM (Android), Secret Service (Linux). Always call off-UI (`task::spawn` / `Latest`). |
| **OAuth2 PKCE / Hashing / Randomness** | `rune-base64`, `rune-sha` (`Sha256`, `HmacSha256`, `Hkdf`), `rune-rand`, `rune_core::blake3` | Sibling Rune crates (same `rev`) | `base64`, `sha2`, `hmac`, `rand`, `blake3` | Zero-dependency, `#![forbid(unsafe_code)]` / `#![deny(unsafe_code)]`, RFC 4648 URL-safe base64 + FIPS 180-4 SHA-256. |
| **Network Reachability / Offline Detection** | `rune::network::{NetworkStatus, NetworkKind}`, `Cx::network_status`, `App::on_network_change` | Built into `rune` (`rune-core/src/network.rs`) | `netinfo`, OS reachability crates | Native offline/Wi-Fi/cellular/expensive/constrained state transitions. |
| **Clocks & Civil Date/Time** | `rune::time::{Instant, SystemTime, UNIX_EPOCH, LocalTime, now, system_now}` + `rune-time` (`CivilDateTime`, `days_from_civil`, `civil_from_days`, `parse_rfc3339`, `format_rfc3339`) | Built into `rune` + sibling `rune-time` | `chrono`, `time`, `web-time` | Works identically on native and `wasm32` (browser clocks). Pair with `neo_brutalism_rune::CalendarDate` for `DatePicker`. |
| **External Browser Launch & URL Scheme Callbacks** | `rune::open_url` (`url_schemes`, `single_instance`, `LaunchArgs`) | Built into `rune` | `open`, `webbrowser` | Opens OAuth2 authorize URL and receives custom-scheme redirect callback. |
| **Text Editing, IME, Clipboard, File Dialogs** | `rune::edit::TextEdit`, `rune::clipboard`, `rune::file_dialog` | Built into `rune` | `arboard`, `rfd` | Native IME, undo history, clipboard, and save/open dialogs (e.g. JSON export). |
| **OS Notifications (Optional Airing Alerts)** | `rune-notify` | Sibling crate `rune-notify` (same `rev`) | `notify-rust`, `winrt-notification` | Android `NotificationManager`, macOS/iOS `UNUserNotificationCenter`, Windows Toast, Linux XDG portal / D-Bus. |
| **Rich Content / Localization / Watching / Config** | `rune-markdown`, `rune-i18n`, `rune-fs-watch`, `rune-toml` | Sibling Rune crates (same `rev`) | `pulldown-cmark`, `fluent`, `notify`, `toml` | Add only when a screen needs them. |

## Known Framework Gaps (Re-Verify on Every Rune Rev Bump)

| Gap | Current Status in `fe9b5cf` | Allowed Fallback Policy |
|---|---|---|
| **TLS transport for `rune-http`** | `rune-http` defines `IoStream` + `TlsConnector` traits and does not bundle a TLS library or root certificate store. *Discovery:* `rune-update/src/transport/tls/mod.rs` already implements a `pub(crate)` `NativeTlsConnector` (Windows Schannel, macOS `Security.framework`, Linux runtime-`dlopen` OpenSSL). | Wire a `TlsConnector` backed by OS-native TLS (following `rune-update`'s `NativeTlsConnector` pattern) or wait for upstream promotion into `rune-http`. Only introduce a minimal TLS crate if a target lacks a workable OS-native TLS path. |
| **Structured SQLite cache** | Rune has `rune::prefs` (small settings JSON), `rune::dirs`, and `rune_core::fs::write_atomic` (atomic JSON/blob files), not an embedded SQL engine. | Store caches as atomic `rune_json` files under `AppDirs::cache()` and posters as files under `AppDirs::cache()/posters/`. Only add SQLite if profiling proves flat atomic JSON files are too slow. |
