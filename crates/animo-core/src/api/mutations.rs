//! AniList GraphQL v2 mutation constants and `rune_json` variable encoders.

use rune_json::JsonWriter;

use crate::api::{AniListClient, ApiError, RateLimitState};
use crate::model::{CustomList, ListStatus, MediaListEntry, MediaType, SimpleDate};

/// Remote mutation payload executed off-UI after an optimistic local state update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteMutation {
    SaveEntry {
        media_id: i32,
        entry: MediaListEntry,
        rollback: Option<MediaListEntry>,
    },
    DeleteEntry {
        media_id: i32,
        entry_id: i32,
        media_type: MediaType,
        rollback: MediaListEntry,
    },
    ToggleFavouriteMedia {
        media_id: i32,
        media_type: MediaType,
        rollback_fav: bool,
        rollback_count: i32,
    },
    ToggleFavouriteCharacter {
        id: i32,
        rollback_fav: bool,
        rollback_count: i32,
    },
    ToggleFavouriteStaff {
        id: i32,
        rollback_fav: bool,
        rollback_count: i32,
    },
    ToggleFavouriteStudio {
        id: i32,
        rollback_fav: bool,
        rollback_count: i32,
    },
    PostActivity {
        local_id: u64,
        text: String,
    },
    ToggleLike {
        id: u64,
        server_id: u64,
        rollback_liked: bool,
        rollback_count: u32,
    },
    MarkNotificationsRead {
        rollback_unread_ids: Vec<u64>,
    },
    UpdateCustomLists {
        lists: Vec<CustomList>,
        rollback: Vec<CustomList>,
        anime_lists: Option<Vec<String>>,
        manga_lists: Option<Vec<String>>,
        rollback_anime: Option<Vec<String>>,
        rollback_manga: Option<Vec<String>>,
    },
}

/// Reconciled server payload returned when a [`RemoteMutation`] succeeds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MutationResult {
    EntrySaved {
        media_id: i32,
        entry_id: Option<i32>,
        rate_limit: RateLimitState,
    },
    EntryDeleted {
        media_type: MediaType,
        rate_limit: RateLimitState,
    },
    FavouriteToggled {
        rate_limit: RateLimitState,
    },
    ActivityPosted {
        local_id: u64,
        server_id: Option<u64>,
        rate_limit: RateLimitState,
    },
    LikeToggled {
        id: u64,
        like_count: Option<u32>,
        is_liked: Option<bool>,
        rate_limit: RateLimitState,
    },
    NotificationsRead {
        rate_limit: RateLimitState,
    },
    CustomListsUpdated {
        rate_limit: RateLimitState,
    },
}

pub const SAVE_MEDIA_LIST_ENTRY_MUTATION: &str = r#"
mutation SaveEntry(
  $mediaId: Int,
  $status: MediaListStatus,
  $progress: Int,
  $progressVolumes: Int,
  $scoreRaw: Int,
  $repeat: Int,
  $private: Boolean,
  $notes: String,
  $startedAt: FuzzyDateInput,
  $completedAt: FuzzyDateInput
) {
  SaveMediaListEntry(
    mediaId: $mediaId,
    status: $status,
    progress: $progress,
    progressVolumes: $progressVolumes,
    scoreRaw: $scoreRaw,
    repeat: $repeat,
    private: $private,
    notes: $notes,
    startedAt: $startedAt,
    completedAt: $completedAt
  ) {
    id status progress progressVolumes score(format: POINT_100) repeat private notes updatedAt
  }
}
"#;

pub const DELETE_MEDIA_LIST_ENTRY_MUTATION: &str = r#"
mutation DeleteEntry($id: Int) {
  DeleteMediaListEntry(id: $id) { deleted }
}
"#;

pub const TOGGLE_FAVOURITE_MUTATION: &str = r#"
mutation ToggleFav($animeId: Int, $mangaId: Int, $characterId: Int, $staffId: Int, $studioId: Int) {
  ToggleFavourite(
    animeId: $animeId,
    mangaId: $mangaId,
    characterId: $characterId,
    staffId: $staffId,
    studioId: $studioId
  ) { anime { nodes { id } } }
}
"#;

pub const SAVE_TEXT_ACTIVITY_MUTATION: &str = r#"
mutation PostActivity($text: String) {
  SaveTextActivity(text: $text) { id text createdAt likeCount isLiked }
}
"#;

pub const TOGGLE_LIKE_MUTATION: &str = r#"
mutation ToggleLike($id: Int, $type: LikeableType) {
  ToggleLike(id: $id, type: $type) {
    ... on TextActivity { id likeCount isLiked }
    ... on ListActivity { id likeCount isLiked }
  }
}
"#;

pub const MARK_NOTIFICATIONS_READ_QUERY: &str = r#"
query ResetUnread {
  Page(page: 1, perPage: 1) {
    notifications(resetNotificationCount: true) {
      ... on AiringNotification { id }
    }
  }
}
"#;

pub const UPDATE_USER_CUSTOM_LISTS_MUTATION: &str = r#"
mutation UpdateCustomLists(
  $animeOptions: MediaListOptionsInput,
  $mangaOptions: MediaListOptionsInput
) {
  UpdateUser(
    animeListOptions: $animeOptions,
    mangaListOptions: $mangaOptions
  ) {
    id
    mediaListOptions {
      animeList { customLists }
      mangaList { customLists }
    }
  }
}
"#;

fn graphql_status(status: ListStatus) -> &'static str {
    match status {
        ListStatus::Current | ListStatus::All => "CURRENT",
        ListStatus::Planning => "PLANNING",
        ListStatus::Completed => "COMPLETED",
        ListStatus::Paused => "PAUSED",
        ListStatus::Dropped => "DROPPED",
        ListStatus::Repeating => "REPEATING",
    }
}

fn write_fuzzy_date(
    w: &mut JsonWriter<'_, String>,
    key: &str,
    date: SimpleDate,
) -> Result<(), ApiError> {
    w.key(key).map_err(|e| ApiError::Json(e.to_string()))?;
    w.begin_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("year", date.year as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("month", date.month as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("day", date.day as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.end_object().map_err(|e| ApiError::Json(e.to_string()))?;
    Ok(())
}

/// Encodes variables for [`SAVE_MEDIA_LIST_ENTRY_MUTATION`] via `rune_json::JsonWriter`.
pub fn encode_save_entry_vars(media_id: i32, entry: &MediaListEntry) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    w.begin_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("mediaId", media_id as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_str("status", graphql_status(entry.status))
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("progress", entry.progress as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("progressVolumes", entry.progress_volumes as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("scoreRaw", entry.score.clamp(0, 100) as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("repeat", entry.repeat as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_bool("private", entry.private)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_str("notes", &entry.notes)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    if let Some(d) = entry.started_at {
        write_fuzzy_date(&mut w, "startedAt", d)?;
    }
    if let Some(d) = entry.completed_at {
        write_fuzzy_date(&mut w, "completedAt", d)?;
    }
    w.end_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.finish().map_err(|e| ApiError::Json(e.to_string()))?;
    Ok(out)
}

/// Encodes variables for [`DELETE_MEDIA_LIST_ENTRY_MUTATION`].
pub fn encode_delete_entry_vars(entry_id: i32) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    w.begin_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("id", entry_id as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.end_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.finish().map_err(|e| ApiError::Json(e.to_string()))?;
    Ok(out)
}

/// Encodes variables for [`TOGGLE_FAVOURITE_MUTATION`] for a media item.
pub fn encode_toggle_favourite_media_vars(
    media_type: MediaType,
    media_id: i32,
) -> Result<String, ApiError> {
    let key = if media_type == MediaType::Manga {
        "mangaId"
    } else {
        "animeId"
    };
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    w.begin_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64(key, media_id as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.end_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.finish().map_err(|e| ApiError::Json(e.to_string()))?;
    Ok(out)
}

/// Encodes variables for [`TOGGLE_FAVOURITE_MUTATION`] for a character, staff, or studio id.
pub fn encode_toggle_favourite_entity_vars(key: &str, id: i32) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    w.begin_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64(key, id as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.end_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.finish().map_err(|e| ApiError::Json(e.to_string()))?;
    Ok(out)
}

/// Executes any [`RemoteMutation`] against AniList GraphQL v2 via `rune-http`.
pub fn execute_remote_mutation(
    client: &mut AniListClient,
    mutation: &RemoteMutation,
    offline_read_only: bool,
) -> Result<MutationResult, ApiError> {
    match mutation {
        RemoteMutation::SaveEntry { media_id, entry, .. } => {
            let vars = encode_save_entry_vars(*media_id, entry)?;
            let resp = client.execute(SAVE_MEDIA_LIST_ENTRY_MUTATION, Some(&vars), offline_read_only)?;
            let entry_id = rune_json::parse(&resp.body)
                .ok()
                .and_then(|doc| {
                    doc.root()
                        .get("data")
                        .and_then(|d| d.get("SaveMediaListEntry"))
                        .and_then(|e| e.get("id"))
                        .and_then(|v| v.as_i64())
                        .map(|v| v as i32)
                });
            Ok(MutationResult::EntrySaved {
                media_id: *media_id,
                entry_id,
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::DeleteEntry {
            entry_id,
            media_type,
            ..
        } => {
            let vars = encode_delete_entry_vars(*entry_id)?;
            let resp = client.execute(DELETE_MEDIA_LIST_ENTRY_MUTATION, Some(&vars), offline_read_only)?;
            Ok(MutationResult::EntryDeleted {
                media_type: *media_type,
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::ToggleFavouriteMedia {
            media_id,
            media_type,
            ..
        } => {
            let vars = encode_toggle_favourite_media_vars(*media_type, *media_id)?;
            let resp = client.execute(TOGGLE_FAVOURITE_MUTATION, Some(&vars), offline_read_only)?;
            Ok(MutationResult::FavouriteToggled {
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::ToggleFavouriteCharacter { id, .. } => {
            let vars = encode_toggle_favourite_entity_vars("characterId", *id)?;
            let resp = client.execute(TOGGLE_FAVOURITE_MUTATION, Some(&vars), offline_read_only)?;
            Ok(MutationResult::FavouriteToggled {
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::ToggleFavouriteStaff { id, .. } => {
            let vars = encode_toggle_favourite_entity_vars("staffId", *id)?;
            let resp = client.execute(TOGGLE_FAVOURITE_MUTATION, Some(&vars), offline_read_only)?;
            Ok(MutationResult::FavouriteToggled {
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::ToggleFavouriteStudio { id, .. } => {
            let vars = encode_toggle_favourite_entity_vars("studioId", *id)?;
            let resp = client.execute(TOGGLE_FAVOURITE_MUTATION, Some(&vars), offline_read_only)?;
            Ok(MutationResult::FavouriteToggled {
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::PostActivity { local_id, text } => {
            let vars = encode_save_activity_vars(text)?;
            let resp = client.execute(SAVE_TEXT_ACTIVITY_MUTATION, Some(&vars), offline_read_only)?;
            let server_id = rune_json::parse(&resp.body).ok().and_then(|doc| {
                doc.root()
                    .get("data")
                    .and_then(|d| d.get("SaveTextActivity"))
                    .and_then(|a| a.get("id"))
                    .and_then(|v| v.as_i64())
                    .filter(|&v| v > 0)
                    .map(|v| v as u64)
            });
            Ok(MutationResult::ActivityPosted {
                local_id: *local_id,
                server_id,
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::ToggleLike { id, server_id, .. } => {
            let vars = encode_toggle_like_vars(*server_id)?;
            let resp = client.execute(TOGGLE_LIKE_MUTATION, Some(&vars), offline_read_only)?;
            let (like_count, is_liked) = rune_json::parse(&resp.body)
                .ok()
                .and_then(|doc| {
                    let node = doc
                        .root()
                        .get("data")
                        .and_then(|d| d.get("ToggleLike"))?;
                    Some((
                        node.get("likeCount")
                            .and_then(|v| v.as_i64())
                            .map(|v| v.max(0) as u32),
                        node.get("isLiked").and_then(|v| v.as_bool()),
                    ))
                })
                .unwrap_or((None, None));
            Ok(MutationResult::LikeToggled {
                id: *id,
                like_count,
                is_liked,
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::MarkNotificationsRead { .. } => {
            let resp = client.execute(MARK_NOTIFICATIONS_READ_QUERY, None, offline_read_only)?;
            Ok(MutationResult::NotificationsRead {
                rate_limit: resp.rate_limit,
            })
        }
        RemoteMutation::UpdateCustomLists {
            lists,
            anime_lists,
            manga_lists,
            ..
        } => {
            let vars = encode_update_custom_lists_vars_split(
                lists,
                anime_lists.as_deref(),
                manga_lists.as_deref(),
            )?;
            let resp =
                client.execute(UPDATE_USER_CUSTOM_LISTS_MUTATION, Some(&vars), offline_read_only)?;
            Ok(MutationResult::CustomListsUpdated {
                rate_limit: resp.rate_limit,
            })
        }
    }
}

/// Encodes variables for [`UPDATE_USER_CUSTOM_LISTS_MUTATION`], preserving distinct Anime vs
/// Manga custom lists when supplied (omitting options that have no explicit change/override).
pub fn encode_update_custom_lists_vars_split(
    fallback_lists: &[CustomList],
    anime_lists: Option<&[String]>,
    manga_lists: Option<&[String]>,
) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    let map_err = |e: rune_json::JsonError| ApiError::Json(e.to_string());
    w.begin_object().map_err(map_err)?;
    let write_opt = |w: &mut JsonWriter<'_, String>, key: &str, names: &[String]| {
        w.key(key).map_err(map_err)?;
        w.begin_object().map_err(map_err)?;
        w.key("customLists").map_err(map_err)?;
        w.begin_array().map_err(map_err)?;
        for name in names {
            w.str(name).map_err(map_err)?;
        }
        w.end_array().map_err(map_err)?;
        w.end_object().map_err(map_err)?;
        Ok::<(), ApiError>(())
    };
    let fallback_names: Vec<String> = fallback_lists.iter().map(|l| l.name.clone()).collect();
    if let Some(a) = anime_lists {
        write_opt(&mut w, "animeOptions", a)?;
    } else if manga_lists.is_none() {
        write_opt(&mut w, "animeOptions", &fallback_names)?;
    }
    if let Some(m) = manga_lists {
        write_opt(&mut w, "mangaOptions", m)?;
    } else if anime_lists.is_none() {
        write_opt(&mut w, "mangaOptions", &fallback_names)?;
    }
    w.end_object().map_err(map_err)?;
    w.finish().map_err(map_err)?;
    Ok(out)
}

/// Encodes variables for [`UPDATE_USER_CUSTOM_LISTS_MUTATION`], updating `customLists` on both
/// `animeListOptions` and `mangaListOptions`.
pub fn encode_update_custom_lists_vars(lists: &[CustomList]) -> Result<String, ApiError> {
    encode_update_custom_lists_vars_split(lists, None, None)
}

/// Encodes variables for [`SAVE_TEXT_ACTIVITY_MUTATION`].
pub fn encode_save_activity_vars(text: &str) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    w.begin_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_str("text", text)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.end_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.finish().map_err(|e| ApiError::Json(e.to_string()))?;
    Ok(out)
}

/// Encodes variables for [`TOGGLE_LIKE_MUTATION`].
pub fn encode_toggle_like_vars(activity_id: u64) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    w.begin_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_i64("id", activity_id as i64)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_str("type", "ACTIVITY")
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.end_object().map_err(|e| ApiError::Json(e.to_string()))?;
    w.finish().map_err(|e| ApiError::Json(e.to_string()))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_mutation_variables_with_native_rune_json() {
        let entry = MediaListEntry {
            id: None,
            status: ListStatus::Completed,
            progress: 12,
            progress_volumes: 0,
            score: 90,
            repeat: 1,
            private: true,
            started_at: Some(SimpleDate::new(2026, 10, 1)),
            completed_at: Some(SimpleDate::new(2026, 12, 20)),
            updated_at: 100,
            notes: "Great finale".to_owned(),
        };
        let raw = encode_save_entry_vars(101, &entry).expect("save vars");
        let doc = rune_json::parse(&raw).expect("valid json");
        let root = doc.root();
        assert_eq!(root.get("mediaId").and_then(|v| v.as_i64()), Some(101));
        assert_eq!(root.get("status").and_then(|v| v.as_str()), Some("COMPLETED"));
        assert_eq!(root.get("private").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            root.get("startedAt")
                .and_then(|d| d.get("year"))
                .and_then(|v| v.as_i64()),
            Some(2026)
        );

        let fav = encode_toggle_favourite_media_vars(MediaType::Manga, 201).expect("fav vars");
        assert!(fav.contains("\"mangaId\":201"));

        let del = encode_delete_entry_vars(55).expect("del vars");
        assert!(del.contains("\"id\":55"));

        let like = encode_toggle_like_vars(9).expect("like vars");
        assert!(like.contains("\"type\":\"ACTIVITY\""));

        let cl_raw = encode_update_custom_lists_vars(&[
            CustomList {
                name: "Cozy".to_owned(),
                is_public: true,
            },
            CustomList {
                name: "Rewatch".to_owned(),
                is_public: false,
            },
        ])
        .expect("custom lists vars");
        let cl_doc = rune_json::parse(&cl_raw).expect("valid custom lists json");
        let cl_root = cl_doc.root();
        assert_eq!(
            cl_root
                .get("animeOptions")
                .and_then(|o| o.get("customLists"))
                .and_then(|a| a.iter_array())
                .map(|it| it.filter_map(|x| x.as_str()).collect::<Vec<_>>()),
            Some(vec!["Cozy", "Rewatch"])
        );
        assert_eq!(
            cl_root
                .get("mangaOptions")
                .and_then(|o| o.get("customLists"))
                .and_then(|a| a.iter_array())
                .map(|it| it.filter_map(|x| x.as_str()).collect::<Vec<_>>()),
            Some(vec!["Cozy", "Rewatch"])
        );

        let split_raw = encode_update_custom_lists_vars_split(
            &[],
            Some(&["AnimeOnly".to_owned()]),
            Some(&["MangaOnly".to_owned()]),
        )
        .expect("split custom lists vars");
        let split_doc = rune_json::parse(&split_raw).expect("valid split json");
        assert_eq!(
            split_doc
                .root()
                .get("animeOptions")
                .and_then(|o| o.get("customLists"))
                .and_then(|a| a.iter_array())
                .map(|it| it.filter_map(|x| x.as_str()).collect::<Vec<_>>()),
            Some(vec!["AnimeOnly"])
        );
        assert_eq!(
            split_doc
                .root()
                .get("mangaOptions")
                .and_then(|o| o.get("customLists"))
                .and_then(|a| a.iter_array())
                .map(|it| it.filter_map(|x| x.as_str()).collect::<Vec<_>>()),
            Some(vec!["MangaOnly"])
        );
    }
}
