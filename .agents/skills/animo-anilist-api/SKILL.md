---
name: animo-anilist-api
description: Implement or update AniList GraphQL API v2 queries, mutations, OAuth2 auth, rate-limit backoff, caching, and optimistic UI updates with undo in Animo. Use for any task touching src/api/, src/cache/, or AniList data models.
---

# Animo AniList API v2 Skill

Use [docs/ANILIST_GRAPHQL_REF.md](../../../docs/ANILIST_GRAPHQL_REF.md) as the exact schema & query lookup, and [docs/RUNE_NATIVE_APIS.md](../../../docs/RUNE_NATIVE_APIS.md) for all transport/JSON/async/auth primitives — do **not** re-search the web for fields already documented there or add third-party crates (`reqwest`, `tokio`, `serde`, `serde_json`, `keyring`, etc.).

## Rules & Procedure
0. **Golden Rule (100% Rune-native first):**
   - Transport: `rune-http` (same pinned `rev`, pluggable `IoStream`/`TlsConnector` — prefer OS-native TLS first).
   - JSON: `rune::rune_json` (`JsonWriter`, `parse`, `Node`, `Value`) — no `serde` / `serde_json`.
   - Off-UI execution & debouncing: `rune::task::{spawn, serve}`, `rune::Latest`, `rune::Waker` — no `tokio`.
   - Auth & PKCE: `rune::credentials::Credentials::system()` (always off-UI), `rune::open_url`, `rune-url`, `rune-base64`, `rune-sha`, `rune-rand`.
   - Cache & offline: `rune::dirs::AppDirs::cache()`, `rune::prefs::Prefs`, `rune::image::ImageCache`, `rune::network` (`NetworkStatus`).
   - Only add a third-party crate if Rune truly has no native equivalent, and document the gap in `docs/RUNE_NATIVE_APIS.md`.
1. **Single endpoint:** Always `POST https://graphql.anilist.co` with JSON `{ query, variables }`. Attach `Authorization: Bearer <token>` only when authenticated.
2. **Reuse `MediaCardFields` fragment:** Keep `My List`, `Browse`, `Schedule`, `Studio`, and `Recommendations` deserializing into the same unified `Media` struct.
3. **Anonymous vs authenticated:**
   - Public reads (`Browse`, `Media Detail`, `Character`, `Staff`, `Studio`, `Schedule`, public `MediaListCollection`/`User` stats) work with zero token.
   - All mutations (`SaveMediaListEntry`, `DeleteMediaListEntry`, `ToggleFavourite`, `SaveTextActivity`, `ToggleLike`) and `notifications` require OAuth2 Bearer auth. Prompt login cleanly rather than failing silently.
4. **Rate limits & caching:**
   - Track `X-RateLimit-Limit` / `X-RateLimit-Remaining` response headers for `Settings → Schedule & API`.
   - On HTTP `429`, read `Retry-After` (seconds), back off, and serve cached data when available.
   - Respect `settings.offline_read_only`: block network writes and serve cached reads cleanly.
5. **Optimistic mutations + Undo:**
   - Snapshot `prev = media.list_entry.clone()` before mutating local state.
   - Run `normalize_auto_entry` (honoring `auto_start_date`, `auto_complete`, and `default_private` on creation).
   - Emit a `toast` with an `UNDO` action that restores `prev` and re-syncs the inverse mutation (`SaveMediaListEntry` or `DeleteMediaListEntry`).
   - On API error, revert local state and show an actionable error toast (keep form data intact so users never lose notes).
6. **UI copy hygiene:** Never expose raw GraphQL names (`genre_in`, `tag_in`, `SaveTextActivity`, `POINT_10_DECIMAL`) in visible labels — always map through display helpers (`format_score`, `status_text`, `format_card_meta`).
