//! Reusable AniList GraphQL v2 fragments and query constants (matching `docs/ANILIST_GRAPHQL_REF.md`).

/// Authenticated viewer profile check used to verify OAuth2 tokens over TLS and populate Account.
pub const VIEWER_QUERY: &str = r#"
query ViewerProfile {
  Viewer {
    id
    name
    avatar { large }
    bannerImage
  }
}
"#;

/// Shared media card fragment reused across `My List`, `Browse`, `Schedule`, and `Studio`.
pub const MEDIA_CARD_FIELDS: &str = r#"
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
  trending
  genres
  description(asHtml: false)
  isFavourite
  coverImage { large extraLarge }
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
"#;

/// Public `Browse` / seasonal catalog query (strictly paged with `perPage` & `pageInfo`).
pub const BROWSE_MEDIA_QUERY: &str = r#"
query BrowseMedia(
  $page: Int,
  $perPage: Int,
  $type: MediaType,
  $search: String,
  $season: MediaSeason,
  $seasonYear: Int,
  $format: MediaFormat,
  $status: MediaStatus,
  $countryOfOrigin: CountryCode,
  $source: MediaSource,
  $averageScore_greater: Int,
  $onList: Boolean,
  $isLicensed: Boolean,
  $genreIn: [String],
  $sort: [MediaSort],
  $isAdult: Boolean
) {
  Page(page: $page, perPage: $perPage) {
    pageInfo { currentPage lastPage hasNextPage total }
    media(
      type: $type,
      search: $search,
      season: $season,
      seasonYear: $seasonYear,
      format: $format,
      status: $status,
      countryOfOrigin: $countryOfOrigin,
      source: $source,
      averageScore_greater: $averageScore_greater,
      onList: $onList,
      isLicensed: $isLicensed,
      genre_in: $genreIn,
      sort: $sort,
      isAdult: $isAdult
    ) {
      id type format status isLicensed
      title { romaji english native }
      episodes chapters volumes duration season seasonYear countryOfOrigin source
      averageScore popularity favourites trending genres description(asHtml: false) isFavourite
      coverImage { large extraLarge }
      studios(isMain: true) { nodes { id name } }
      nextAiringEpisode { episode timeUntilAiring airingAt }
      mediaListEntry {
        id status progress progressVolumes score(format: POINT_100) repeat private notes
        startedAt { year month day } completedAt { year month day } updatedAt
      }
    }
  }
}
"#;

/// Personal list query (`My List`).
pub const MEDIA_LIST_COLLECTION_QUERY: &str = r#"
query MediaList($userId: Int, $type: MediaType) {
  MediaListCollection(userId: $userId, type: $type) {
    lists {
      name
      isCustomList
      status
      entries {
        media {
          id type format status isLicensed
          title { romaji english native }
          episodes chapters volumes duration season seasonYear countryOfOrigin source
          averageScore popularity favourites trending genres description(asHtml: false) isFavourite
          coverImage { large extraLarge }
          studios(isMain: true) { nodes { id name } }
          nextAiringEpisode { episode timeUntilAiring airingAt }
        }
        id status progress progressVolumes score(format: POINT_100) repeat private notes
        startedAt { year month day } completedAt { year month day } updatedAt
      }
    }
  }
}
"#;

/// Rich single-title dossier query populating `Overview`, `Cast & Staff`, `Relations`,
/// `Recommendations`, and `Reviews & Stats` from live AniList GraphQL v2 data.
pub const MEDIA_DETAIL_QUERY: &str = r#"
query MediaDetail($id: Int) {
  Media(id: $id) {
    id
    startDate { year month day }
    endDate { year month day }
    hashtag
    synonyms
    meanScore
    averageScore
    popularity
    favourites
    tags { name isMediaSpoiler }
    studios {
      edges {
        isMain
        node { id name }
      }
    }
    characters(sort: [ROLE, RELEVANCE, ID], perPage: 12) {
      edges {
        role
        node { id name { full native } image { large } }
        voiceActors(language: JAPANESE, sort: [RELEVANCE, ID]) {
          id
          name { full native }
          languageV2
          image { large }
        }
      }
    }
    staff(sort: [RELEVANCE, ID], perPage: 12) {
      edges {
        role
        node { id name { full native } image { large } }
      }
    }
    relations {
      edges {
        relationType
        node {
          id type format status isLicensed
          title { romaji english native }
          episodes chapters volumes duration season seasonYear countryOfOrigin source
          averageScore popularity favourites trending genres description(asHtml: false) isFavourite
          coverImage { large extraLarge }
          studios(isMain: true) { nodes { id name } }
          nextAiringEpisode { episode timeUntilAiring airingAt }
        }
      }
    }
    recommendations(sort: [RATING_DESC], perPage: 12) {
      nodes {
        mediaRecommendation {
          id type format status isLicensed
          title { romaji english native }
          episodes chapters volumes duration season seasonYear countryOfOrigin source
          averageScore popularity favourites trending genres description(asHtml: false) isFavourite
          coverImage { large extraLarge }
          studios(isMain: true) { nodes { id name } }
          nextAiringEpisode { episode timeUntilAiring airingAt }
        }
      }
    }
    reviews(sort: [RATING_DESC], perPage: 6) {
      nodes {
        id
        summary
        body(asHtml: true)
        rating
        score
        user { name }
      }
    }
    stats {
      statusDistribution { status amount }
      scoreDistribution { score amount }
    }
  }
}
"#;

/// Live AniList character dossier query (`Route::Character`).
pub const CHARACTER_DETAIL_QUERY: &str = r#"
query CharacterDetail($id: Int) {
  Character(id: $id) {
    id
    name { full native }
    image { large }
    description(asHtml: true)
    gender
    age
    dateOfBirth { year month day }
    favourites
    isFavourite
    media(sort: [POPULARITY_DESC], perPage: 12) {
      edges {
        characterRole
        voiceActors(language: JAPANESE, sort: [RELEVANCE, ID]) {
          id
          name { full native }
          languageV2
        }
        node {
          id type format status isLicensed
          title { romaji english native }
          episodes chapters volumes duration season seasonYear countryOfOrigin source
          averageScore popularity favourites trending genres description(asHtml: false) isFavourite
          coverImage { large extraLarge }
          studios(isMain: true) { nodes { id name } }
          nextAiringEpisode { episode timeUntilAiring airingAt }
        }
      }
    }
  }
}
"#;

/// Live AniList staff / voice actor dossier query (`Route::Staff`).
pub const STAFF_DETAIL_QUERY: &str = r#"
query StaffDetail($id: Int) {
  Staff(id: $id) {
    id
    name { full native }
    image { large }
    languageV2
    primaryOccupations
    homeTown
    yearsActive
    dateOfBirth { year month day }
    description(asHtml: true)
    favourites
    isFavourite
    characterMedia(sort: [POPULARITY_DESC], perPage: 12) {
      edges {
        characterRole
        characters { id name { full native } }
        node {
          id type format status isLicensed
          title { romaji english native }
          episodes chapters volumes duration season seasonYear countryOfOrigin source
          averageScore popularity favourites trending genres description(asHtml: false) isFavourite
          coverImage { large extraLarge }
          studios(isMain: true) { nodes { id name } }
          nextAiringEpisode { episode timeUntilAiring airingAt }
        }
      }
    }
    staffMedia(sort: [POPULARITY_DESC], perPage: 12) {
      edges {
        staffRole
        node {
          id type format status isLicensed
          title { romaji english native }
          episodes chapters volumes duration season seasonYear countryOfOrigin source
          averageScore popularity favourites trending genres description(asHtml: false) isFavourite
          coverImage { large extraLarge }
          studios(isMain: true) { nodes { id name } }
          nextAiringEpisode { episode timeUntilAiring airingAt }
        }
      }
    }
  }
}
"#;

/// Live AniList studio dossier & paginated media catalog query (`Route::Studio`).
pub const STUDIO_DETAIL_QUERY: &str = r#"
query StudioDetail($id: Int, $page: Int, $perPage: Int, $sort: [MediaSort], $isMain: Boolean) {
  Studio(id: $id) {
    id
    name
    isAnimationStudio
    siteUrl
    favourites
    isFavourite
    media(page: $page, perPage: $perPage, sort: $sort, isMain: $isMain) {
      pageInfo {
        currentPage
        lastPage
        hasNextPage
        total
      }
      nodes {
        id type format status isLicensed
        title { romaji english native }
        episodes chapters volumes duration season seasonYear countryOfOrigin source
        averageScore popularity favourites trending genres description(asHtml: false) isFavourite
        coverImage { large extraLarge }
        studios(isMain: true) { nodes { id name } }
        nextAiringEpisode { episode timeUntilAiring airingAt }
        mediaListEntry {
          id status progress progressVolumes score(format: POINT_100) repeat private notes updatedAt
          startedAt { year month day }
          completedAt { year month day }
        }
      }
    }
  }
}
"#;

/// Authenticated AniList Feed & Notifications query (`Route::Feed`).
pub const FEED_QUERY: &str = r#"
query AccountFeed($userId: Int) {
  notifPage: Page(page: 1, perPage: 20) {
    notifications(resetNotificationCount: false) {
      __typename
      ... on AiringNotification {
        id
        episode
        contexts
        createdAt
        media { id title { romaji english native } }
      }
      ... on ActivityMentionNotification {
        id
        context
        createdAt
        user { name }
      }
      ... on ActivityLikeNotification {
        id
        context
        createdAt
        user { name }
      }
      ... on ActivityReplyNotification {
        id
        context
        createdAt
        user { name }
      }
    }
  }
  actPage: Page(page: 1, perPage: 20) {
    activities(userId: $userId, sort: [ID_DESC]) {
      __typename
      ... on ListActivity {
        id
        status
        progress
        createdAt
        likeCount
        isLiked
        user { name }
        media { id title { romaji english native } }
      }
      ... on TextActivity {
        id
        text(asHtml: true)
        createdAt
        likeCount
        isLiked
        user { name }
      }
    }
  }
}
"#;
