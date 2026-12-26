# Animo — AniList GraphQL API v2 Reference

Single endpoint: `POST https://graphql.anilist.co`
Headers: `Content-Type: application/json`, `Accept: application/json`, plus `Authorization: Bearer <token>` for authenticated reads & all mutations.

> **100% Rune-Native Stack (see [RUNE_NATIVE_APIS.md](RUNE_NATIVE_APIS.md)):** Use `rune-http` (with pluggable TLS), `rune::rune_json`, `rune::task` / `rune::Latest`, `rune::network`, `rune::credentials`, `rune::open_url`, `rune-url`, `rune-base64`, `rune-sha`, and `rune-rand` — do **not** add `reqwest`, `tokio`, `serde`, `serde_json`, `url`, `keyring`, `base64`, or `sha2`.

## Rate Limits & Error Handling
- Anonymous/standard limit: **~90 req/min** (inspect `X-RateLimit-Limit` / `X-RateLimit-Remaining` headers; surface in `Settings → Schedule & API`).
- On **`429 Too Many Requests`**: read `Retry-After` header (seconds), back off gracefully, serve cached read when available, and never spam retries.
- On network failure: fall back cleanly to local cache when `Offline Read-Only` or cached payload exists; show actionable `toast(Danger/Warning)` + inline error state (no blank screens).

## Core Field Fragments (reuse in Rust string constants)

```graphql
fragment MediaCardFields on Media {
  id
  type
  format
  status
  isLicensed
  title { romaji english native }
  episodes
  chapters
  volumes
  duration
  season
  seasonYear
  countryOfOrigin
  source
  meanScore
  averageScore
  popularity
  favourites
  genres
  coverImage { large extraLarge color }
  studios(isMain: true) { nodes { id name } }
  nextAiringEpisode { episode timeUntilAiring airingAt }
  mediaListEntry {
    id
    status
    progress
    progressVolumes
    score(format: POINT_100)
    repeat
    private
    notes
    startedAt { year month day }
    completedAt { year month day }
    updatedAt
  }
}
```

## Query Map by Screen

| Screen | Root Query | Auth | Variables / Notes |
|---|---|---|---|
| **My List** (`my_list`) | `MediaListCollection(userId / userName, type)` | Optional (`Viewer.id` when signed in) | `type: ANIME \| MANGA`, `lists { name isCustomList status entries { ... } }`. Map custom lists into `Settings → Lists & Scoring`. |
| **Browse** (`browse`) | `Page(page, perPage) { pageInfo { hasNextPage total } media(...) }` | Public | Filters: `search`, `type`, `season`, `seasonYear`, `genre_in: [String]`, `tag_in: [String]`, `format_in: [MediaFormat]`, `status`, `countryOfOrigin`, `source`, `averageScore_greater`, `isLicensed`, `onList`, `isAdult`, `sort: [MediaSort]`. |
| **Media Detail** (`detail:{id}`) | `Media(id: $id)` | Optional | Adds `description(asHtml: false)`, `bannerImage`, `tags { name rank isMediaSpoiler }`, `relations { edges { relationType node { ... } } }`, `characters(sort: ROLE) { edges { role node { id name { full native } image { large } } voiceActors(language: JAPANESE) { id name { full native } languageV2 image { large } } } }`, `staff(sort: RELEVANCE) { edges { role node { id name { full native } image { large } } } }`, `recommendations(sort: RATING_DESC) { nodes { mediaRecommendation { ...MediaCardFields } } }`, `reviews(sort: RATING_DESC) { nodes { id score summary body rating user { name } } }`, `stats { scoreDistribution { score amount } statusDistribution { status amount } }`, `trends(sort: DATE_DESC) { nodes { date popularity } }`, `trailer { id site }`, `siteUrl`, `externalLinks { site url }`, `isFavourite`. |
| **Character** (`character:{id}`) | `Character(id: $id)` | Optional | `id name { full native } description(asHtml: false) image { large } age gender dateOfBirth { year month day } favourites isFavourite siteUrl media(sort: POPULARITY_DESC) { edges { characterRole node { id type format title { romaji english native } coverImage { large } } voiceActors(language: JAPANESE) { id name { full native } languageV2 image { large } } } }`. |
| **Staff / VA** (`staff:{id}`) | `Staff(id: $id)` | Optional | `id name { full native } languageV2 primaryOccupations description(asHtml: false) image { large } dateOfBirth { year month day } homeTown yearsActive favourites isFavourite siteUrl characters(sort: FAVOURITES_DESC) { nodes { id name { full } image { large } media(perPage: 1) { nodes { id type format seasonYear title { romaji english native } coverImage { large } } } } } staffMedia(sort: START_DATE_DESC) { edges { staffRole node { id type format seasonYear title { romaji english native } coverImage { large } } } }`. |
| **Studio** (`studio:{id}`) | `Studio(id: $id)` | Optional | `id name isAnimationStudio favourites isFavourite siteUrl media(sort: POPULARITY_DESC, page: $page) { pageInfo { hasNextPage } nodes { ...MediaCardFields } }`. |
| **Schedule** (`schedule`) | `Page { airingSchedules(...) }` | Public | `airingAt_greater`, `airingAt_lesser`, `mediaId_in` (when `My List Only` enabled), `sort: TIME`, `media { ...MediaCardFields }`. |
| **Stats** (`stats`) | `Viewer / User { id name avatar { large } statistics { anime { ... } manga { ... } } }` | Auth / Public | `count`, `meanScore`, `standardDeviation`, `minutesWatched`, `episodesWatched`, `chaptersRead`, `volumesRead`, `statuses { status count }`, `scores { score count }`, `formats { format count }`, `genres { genre count meanScore }`, `studios { studio { id name } count meanScore }`, `activityHistory` (48-week heatmap via `User.stats.activityHistory` or `Page.activities`). |
| **Feed** (`feed`) | `Page { notifications(...) activities(...) }` | Auth (notif) / Public (feed) | Union inline fragments: `AiringNotification`, `ActivityLikeNotification`, `ActivityReplyNotification`, `FollowingNotification`, `RelatedMediaAdditionNotification`, `TextActivity`, `ListActivity`, `MessageActivity`. |

## Mutations (ALL require OAuth2 Bearer token)

| Action | Mutation | Variables | Local UX Rule |
|---|---|---|---|
| Plan to Watch/Read, Start, `+1 EP/CH/VOL`, Status, Score, Full Edit | `SaveMediaListEntry` | `mediaId`, `status`, `progress`, `progressVolumes`, `scoreRaw`, `repeat`, `private`, `notes`, `startedAt`, `completedAt`, `customLists` | Optimistic update + `UNDO` toast (re-sends previous entry snapshot) + `normalize_auto_entry`. Respect `settings.default_private` on creation. |
| Remove Entry | `DeleteMediaListEntry` | `id` (entry id, not mediaId!) | Optimistic remove + `UNDO` toast (re-saves via `SaveMediaListEntry`). |
| Toggle Favorite (Media / Char / Staff / Studio) | `ToggleFavourite` | `animeId` / `mangaId` / `characterId` / `staffId` / `studioId` | Toggle `isFavourite` + adjust local count immediately; revert on API error. |
| Post Status Update | `SaveTextActivity` | `text` | Validate non-empty inline before request; prepend returned activity. |
| Like Activity | `ToggleLike` | `id`, `type: ACTIVITY` | Toggle `isLiked` & `likeCount`. |
| Mark Notifications Read | `Page { notifications(resetNotificationCount: true) { id } }` | — | AniList resets unread count server-side via `resetNotificationCount: true`. |

## Supported Enums Quick List
- **MediaType:** `ANIME`, `MANGA`
- **MediaListStatus:** `CURRENT`, `PLANNING`, `COMPLETED`, `PAUSED`, `DROPPED`, `REPEATING`
- **MediaFormat:** Anime: `TV`, `TV_SHORT`, `MOVIE`, `SPECIAL`, `OVA`, `ONA`, `MUSIC` · Manga: `MANGA`, `NOVEL`, `ONE_SHOT`
- **MediaStatus:** `RELEASING`, `FINISHED`, `NOT_YET_RELEASED`, `CANCELLED`, `HIATUS`
- **MediaSeason:** `WINTER`, `SPRING`, `SUMMER`, `FALL`
- **MediaSource:** `ORIGINAL`, `MANGA`, `LIGHT_NOVEL`, `VISUAL_NOVEL`, `VIDEO_GAME`
- **MediaSort:** `TRENDING_DESC`, `POPULARITY_DESC`, `SCORE_DESC`, `FAVOURITES_DESC`, `START_DATE_DESC`, `TITLE_ROMAJI`
- **ScoreFormat:** `POINT_100`, `POINT_10_DECIMAL`, `POINT_10`, `POINT_5`, `POINT_3`
