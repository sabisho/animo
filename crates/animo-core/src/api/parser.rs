//! Pure `rune_json` parser mapping AniList GraphQL v2 payloads into `animo-core` models.

use rune_json::Node;

use crate::model::{
    CharacterAppearanceItem, CharacterDetailData, DetailCastItem, DetailRelationItem,
    DetailStaffItem, FeedItem, FeedKind, ListStatus, Media, MediaDetailData, MediaFormat,
    MediaListEntry, MediaSeason, MediaStatus, MediaTag, MediaTitle, MediaType, NextAiring,
    PageInfo, ReviewItem, SimpleDate, StaffDetailData, StaffMediaCreditItem, StaffVoicedItem,
    StudioDetailData, TitleLang,
};

/// Extracts the first GraphQL error message from `{ "errors": [{ "message": "..." }] }`, if any.
pub fn extract_graphql_error(raw: &str) -> Option<String> {
    let doc = rune_json::parse(raw).ok()?;
    let errors = doc.root().get("errors")?;
    let first = errors.iter_array()?.next()?;
    first.get("message")?.as_str().map(str::to_owned)
}

/// Authenticated user summary returned by [`super::queries::VIEWER_QUERY`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerInfo {
    pub id: i32,
    pub name: String,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
}

/// Parses `{ "data": { "Viewer": { "id": ..., "name": ..., "avatar": { "large": ... } } } }`.
pub fn parse_viewer_response(raw: &str) -> Result<ViewerInfo, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let v = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Viewer"))
        .ok_or_else(|| "Missing Viewer object in AniList response.".to_owned())?;
    let (Some(id), Some(name)) = (
        v.get("id").and_then(|n| n.as_i64()),
        v.get("name").and_then(|n| n.as_str()),
    ) else {
        return Err("Incomplete Viewer fields in AniList response.".to_owned());
    };
    let avatar_url = v
        .get("avatar")
        .and_then(|a| a.get("large"))
        .and_then(|n| n.as_str())
        .filter(|s| s.starts_with("https://"))
        .map(str::to_owned);
    let banner_url = v
        .get("bannerImage")
        .and_then(|n| n.as_str())
        .filter(|s| s.starts_with("https://"))
        .map(str::to_owned);
    Ok(ViewerInfo {
        id: id as i32,
        name: name.to_owned(),
        avatar_url,
        banner_url,
    })
}

/// Parses `{ "data": { "MediaListCollection": { "lists": [...] } } }` into deduplicated [`Media`]
/// items (with attached `list_entry`) plus discovered custom list names.
pub fn parse_media_list_collection(raw: &str) -> Result<(Vec<Media>, Vec<String>), String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let Some(lists) = doc
        .root()
        .get("data")
        .and_then(|d| d.get("MediaListCollection"))
        .and_then(|c| c.get("lists"))
        .and_then(|l| l.iter_array())
    else {
        return Ok((Vec::new(), Vec::new()));
    };

    let mut media_out: Vec<Media> = Vec::new();
    let mut media_index: std::collections::HashMap<i32, usize> = std::collections::HashMap::new();
    let mut custom_names: Vec<String> = Vec::new();
    for list in lists {
        let is_custom = list
            .get("isCustomList")
            .and_then(|n| n.as_bool())
            .unwrap_or(false);
        if is_custom
            && let Some(name) = list.get("name").and_then(|n| n.as_str())
            && !name.is_empty()
            && !custom_names.iter().any(|existing| existing == name)
        {
            custom_names.push(name.to_owned());
        }
        let Some(entries) = list.get("entries").and_then(|e| e.iter_array()) else {
            continue;
        };
        for entry_node in entries {
            let Some(media_node) = entry_node.get("media") else {
                continue;
            };
            let Some(mut media) = parse_media_node(media_node) else {
                continue;
            };
            if let Some(entry) = parse_list_entry_node(entry_node) {
                media.list_entry = Some(entry);
            }
            if let Some(&idx) = media_index.get(&media.id) {
                if media_out[idx].list_entry.is_none() && media.list_entry.is_some() {
                    media_out[idx].list_entry = media.list_entry;
                }
            } else {
                let idx = media_out.len();
                media_index.insert(media.id, idx);
                media_out.push(media);
            }
        }
    }
    Ok((media_out, custom_names))
}

/// Parses `{ "data": { "Page": { "pageInfo": {...}, "media": [...] } } }` into items + `PageInfo`.
pub fn parse_browse_page_response(raw: &str) -> Result<(Vec<Media>, PageInfo), String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let Some(page) = doc.root().get("data").and_then(|d| d.get("Page")) else {
        return Ok((Vec::new(), PageInfo::default()));
    };
    let mut info = PageInfo::default();
    if let Some(pi) = page.get("pageInfo") {
        info.current_page = pi
            .get("currentPage")
            .and_then(|n| n.as_i64())
            .unwrap_or(1)
            .max(1) as u32;
        info.last_page = pi
            .get("lastPage")
            .and_then(|n| n.as_i64())
            .unwrap_or(1)
            .max(1) as u32;
        info.has_next_page = pi
            .get("hasNextPage")
            .and_then(|n| n.as_bool())
            .unwrap_or(false);
        info.total = pi
            .get("total")
            .and_then(|n| n.as_i64())
            .unwrap_or(0)
            .max(0) as u32;
    }
    let mut out = Vec::new();
    if let Some(list) = page.get("media").and_then(|m| m.iter_array()) {
        for node in list {
            if let Some(media) = parse_media_node(node) {
                out.push(media);
            }
        }
    }
    Ok((out, info))
}

/// Parses `{ "data": { "Page": { "media": [...] } } }` into `Vec<Media>`.
pub fn parse_browse_media_page(raw: &str) -> Result<Vec<Media>, rune_json::JsonError> {
    let doc = rune_json::parse(raw)?;
    let Some(list) = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Page"))
        .and_then(|p| p.get("media"))
        .and_then(|m| m.iter_array())
    else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for node in list {
        if let Some(media) = parse_media_node(node) {
            out.push(media);
        }
    }
    Ok(out)
}

/// Parses a single AniList `Media` JSON object into [`Media`].
pub fn parse_media_node(n: Node<'_>) -> Option<Media> {
    let id = n.get("id")?.as_i64()? as i32;
    let media_type = match n.get("type").and_then(|v| v.as_str()).unwrap_or("ANIME") {
        "MANGA" => MediaType::Manga,
        _ => MediaType::Anime,
    };
    let format = match n.get("format").and_then(|v| v.as_str()).unwrap_or("TV") {
        "TV_SHORT" => MediaFormat::TvShort,
        "MOVIE" => MediaFormat::Movie,
        "SPECIAL" => MediaFormat::Special,
        "OVA" => MediaFormat::Ova,
        "ONA" => MediaFormat::Ona,
        "MUSIC" => MediaFormat::Music,
        "MANGA" => MediaFormat::Manga,
        "NOVEL" => MediaFormat::Novel,
        "ONE_SHOT" => MediaFormat::OneShot,
        _ => MediaFormat::Tv,
    };
    let status = match n.get("status").and_then(|v| v.as_str()).unwrap_or("FINISHED") {
        "RELEASING" => MediaStatus::Releasing,
        "NOT_YET_RELEASED" => MediaStatus::NotYetReleased,
        "CANCELLED" => MediaStatus::Cancelled,
        "HIATUS" => MediaStatus::Hiatus,
        _ => MediaStatus::Finished,
    };
    let season = n
        .get("season")
        .and_then(|v| v.as_str())
        .and_then(|s| match s {
            "WINTER" => Some(MediaSeason::Winter),
            "SPRING" => Some(MediaSeason::Spring),
            "SUMMER" => Some(MediaSeason::Summer),
            "FALL" => Some(MediaSeason::Fall),
            _ => None,
        });

    let title_node = n.get("title");
    let romaji = title_node
        .and_then(|t| t.get("romaji"))
        .and_then(|v| v.as_str())
        .unwrap_or("Untitled")
        .to_owned();
    let english = title_node
        .and_then(|t| t.get("english"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let native = title_node
        .and_then(|t| t.get("native"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();

    let studio = n
        .get("studios")
        .and_then(|s| s.get("nodes"))
        .and_then(|arr| arr.iter_array())
        .and_then(|mut it| it.next())
        .and_then(|node| node.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_owned();

    let genres = n
        .get("genres")
        .and_then(|g| g.iter_array())
        .map(|it| it.filter_map(|x| x.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();

    let next_airing = n.get("nextAiringEpisode").and_then(|a| {
        let ep = a.get("episode")?.as_i64()? as i32;
        let secs = a.get("timeUntilAiring")?.as_i64()?.max(0);
        Some(NextAiring {
            episode: ep,
            label: format_countdown(secs),
        })
    });

    let list_entry = n.get("mediaListEntry").and_then(parse_list_entry_node);
    let code_prefix = if media_type == MediaType::Manga {
        "MG"
    } else {
        "AN"
    };

    let cover_url = n
        .get("coverImage")
        .and_then(|c| {
            c.get("extraLarge")
                .and_then(|v| v.as_str())
                .filter(|s| s.starts_with("https://"))
                .or_else(|| {
                    c.get("large")
                        .and_then(|v| v.as_str())
                        .filter(|s| s.starts_with("https://"))
                })
        })
        .map(str::to_owned);

    Some(Media {
        id,
        media_type,
        format,
        status,
        season,
        season_year: n.get("seasonYear").and_then(|v| v.as_i64()).map(|v| v as i32),
        episodes: n.get("episodes").and_then(|v| v.as_i64()).map(|v| v as i32),
        chapters: n.get("chapters").and_then(|v| v.as_i64()).map(|v| v as i32),
        volumes: n.get("volumes").and_then(|v| v.as_i64()).map(|v| v as i32),
        duration: n.get("duration").and_then(|v| v.as_i64()).map(|v| v as i32),
        average_score: n.get("averageScore").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        popularity: n.get("popularity").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        favourites: n.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        trending: n.get("trending").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        country: n
            .get("countryOfOrigin")
            .and_then(|v| v.as_str())
            .unwrap_or("JP")
            .to_owned(),
        source: n
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or("ORIGINAL")
            .to_owned(),
        is_licensed: n.get("isLicensed").and_then(|v| v.as_bool()).unwrap_or(true),
        is_favourite: n
            .get("isFavourite")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        synopsis: n
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
        title: MediaTitle {
            english,
            romaji,
            native,
        },
        studio,
        poster_code: format!("{code_prefix}-{}", id.unsigned_abs() % 100),
        poster_accent_idx: (id.unsigned_abs() % 4) as u8,
        cover_url,
        genres,
        tags: Vec::new(),
        next_airing,
        list_entry,
    })
}

fn parse_list_entry_node(n: Node<'_>) -> Option<MediaListEntry> {
    let status = match n.get("status")?.as_str()? {
        "CURRENT" => ListStatus::Current,
        "PLANNING" => ListStatus::Planning,
        "COMPLETED" => ListStatus::Completed,
        "PAUSED" => ListStatus::Paused,
        "DROPPED" => ListStatus::Dropped,
        "REPEATING" => ListStatus::Repeating,
        _ => return None,
    };
    Some(MediaListEntry {
        id: n.get("id").and_then(|v| v.as_i64()).map(|v| v as i32),
        status,
        progress: n.get("progress").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        progress_volumes: n
            .get("progressVolumes")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32,
        score: n.get("score").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        repeat: n.get("repeat").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        private: n.get("private").and_then(|v| v.as_bool()).unwrap_or(false),
        started_at: n.get("startedAt").and_then(parse_fuzzy_date),
        completed_at: n.get("completedAt").and_then(parse_fuzzy_date),
        updated_at: n.get("updatedAt").and_then(|v| v.as_i64()).unwrap_or(0),
        notes: n
            .get("notes")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
    })
}

fn parse_fuzzy_date(n: Node<'_>) -> Option<SimpleDate> {
    let year = n.get("year")?.as_i64()? as i32;
    let month = n.get("month")?.as_i64()?.clamp(1, 12) as u8;
    let day = n.get("day")?.as_i64()?.clamp(1, 31) as u8;
    Some(SimpleDate::new(year, month, day))
}

fn humanize_enum(raw: &str) -> String {
    let mut out = String::new();
    for (i, part) in raw.split('_').filter(|p| !p.is_empty()).enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            for ch in chars {
                out.extend(ch.to_lowercase());
            }
        }
    }
    out
}

/// Parses `{ "data": { "Media": { ... } } }` returned by [`super::queries::MEDIA_DETAIL_QUERY`].
pub fn parse_media_detail_response(raw: &str) -> Result<MediaDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let m = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Media"))
        .ok_or_else(|| "Missing Media object in AniList detail response.".to_owned())?;
    let media_id = m
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Media.id in AniList detail response.".to_owned())? as i32;

    let start_date = m.get("startDate").and_then(parse_fuzzy_date);
    let end_date = m.get("endDate").and_then(parse_fuzzy_date);
    let hashtag = m
        .get("hashtag")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let mean_score = m
        .get("meanScore")
        .and_then(|v| v.as_i64())
        .or_else(|| m.get("averageScore").and_then(|v| v.as_i64()))
        .unwrap_or(0) as i32;

    let synonyms = m
        .get("synonyms")
        .and_then(|v| v.iter_array())
        .map(|it| {
            it.filter_map(|x| x.as_str().map(str::trim))
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();

    let studio_edges = m.get("studios").and_then(|s| s.get("edges"));
    let (main_studio_id, main_studio_name) = studio_edges
        .and_then(|e| e.iter_array())
        .and_then(|it| {
            let mut first = None;
            for edge in it {
                let node = edge.get("node");
                let pair = node.and_then(|n| {
                    let id = n.get("id").and_then(|v| v.as_i64()).map(|v| v as i32)?;
                    let name = n.get("name").and_then(|v| v.as_str()).map(str::to_owned);
                    Some((Some(id), name))
                });
                if edge.get("isMain").and_then(|v| v.as_bool()).unwrap_or(false)
                    && let Some(p) = pair
                {
                    return Some(p);
                }
                if first.is_none() {
                    first = pair;
                }
            }
            first
        })
        .unwrap_or((None, None));

    let producers = studio_edges
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter(|edge| !edge.get("isMain").and_then(|v| v.as_bool()).unwrap_or(false))
                .filter_map(|edge| {
                    edge.get("node")
                        .and_then(|n| n.get("name"))
                        .and_then(|v| v.as_str())
                        .map(str::to_owned)
                })
                .take(4)
                .collect()
        })
        .unwrap_or_default();

    let tags = m
        .get("tags")
        .and_then(|v| v.iter_array())
        .map(|it| {
            it.filter_map(|tg| {
                let name = tg.get("name")?.as_str()?.trim();
                if name.is_empty() {
                    return None;
                }
                let is_spoiler = tg
                    .get("isMediaSpoiler")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                Some(MediaTag {
                    name: name.to_owned(),
                    is_spoiler,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let cast = m
        .get("characters")
        .and_then(|c| c.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let node = edge.get("node")?;
                let character_id = node.get("id")?.as_i64()? as i32;
                let name_obj = node.get("name");
                let character_name = name_obj
                    .and_then(|n| n.get("full"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown")
                    .to_owned();
                let character_native = name_obj
                    .and_then(|n| n.get("native"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_owned();
                let character_image_url = node
                    .get("image")
                    .and_then(|im| im.get("large"))
                    .and_then(|v| v.as_str())
                    .filter(|s| s.starts_with("https://"))
                    .map(str::to_owned);
                let role = edge
                    .get("role")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Role".to_owned());
                let va = edge
                    .get("voiceActors")
                    .and_then(|v| v.iter_array())
                    .and_then(|mut arr| arr.next());
                let (va_staff_id, va_name, va_native, va_language, va_image_url) = match va {
                    Some(v) => (
                        v.get("id").and_then(|x| x.as_i64()).map(|x| x as i32),
                        v.get("name")
                            .and_then(|n| n.get("full"))
                            .and_then(|x| x.as_str())
                            .map(str::to_owned),
                        v.get("name")
                            .and_then(|n| n.get("native"))
                            .and_then(|x| x.as_str())
                            .map(str::to_owned),
                        v.get("languageV2")
                            .and_then(|x| x.as_str())
                            .map(str::to_owned),
                        v.get("image")
                            .and_then(|im| im.get("large"))
                            .and_then(|x| x.as_str())
                            .filter(|s| s.starts_with("https://"))
                            .map(str::to_owned),
                    ),
                    None => (None, None, None, None, None),
                };
                Some(DetailCastItem {
                    character_id,
                    character_name,
                    character_native,
                    character_image_url,
                    role,
                    va_staff_id,
                    va_name,
                    va_native,
                    va_language,
                    va_image_url,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let staff = m
        .get("staff")
        .and_then(|s| s.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let node = edge.get("node")?;
                let staff_id = node.get("id")?.as_i64()? as i32;
                let name = node
                    .get("name")
                    .and_then(|n| n.get("full"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown")
                    .to_owned();
                let native_name = node
                    .get("name")
                    .and_then(|n| n.get("native"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_owned();
                let role = edge
                    .get("role")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Staff")
                    .to_owned();
                let image_url = node
                    .get("image")
                    .and_then(|im| im.get("large"))
                    .and_then(|v| v.as_str())
                    .filter(|s| s.starts_with("https://"))
                    .map(str::to_owned);
                Some(DetailStaffItem {
                    staff_id,
                    name,
                    native_name,
                    role,
                    image_url,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let relations = m
        .get("relations")
        .and_then(|r| r.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let rel_type = edge
                    .get("relationType")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Related".to_owned());
                let node = edge.get("node")?;
                let media = parse_media_node(node)?;
                Some(DetailRelationItem {
                    media_id: media.id,
                    relation_label: rel_type,
                    media,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let recommendations = m
        .get("recommendations")
        .and_then(|r| r.get("nodes"))
        .and_then(|n| n.iter_array())
        .map(|it| {
            it.filter_map(|node| {
                let rec = node.get("mediaRecommendation")?;
                parse_media_node(rec)
            })
            .collect()
        })
        .unwrap_or_default();

    let reviews = m
        .get("reviews")
        .and_then(|r| r.get("nodes"))
        .and_then(|n| n.iter_array())
        .map(|it| {
            it.filter_map(|rev| {
                let id = rev.get("id")?.as_i64()? as i32;
                let summary = rev
                    .get("summary")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Review")
                    .to_owned();
                let body = rev
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_owned();
                let helpful_count = rev.get("rating").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let score = rev.get("score").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let author = rev
                    .get("user")
                    .and_then(|u| u.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("AniList user")
                    .to_owned();
                let has_spoiler = body.contains("~!");
                Some(ReviewItem {
                    id,
                    author,
                    score,
                    helpful_count,
                    summary,
                    body,
                    has_spoiler,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let mut status_counts = [0u32; 5];
    if let Some(arr) = m
        .get("stats")
        .and_then(|s| s.get("statusDistribution"))
        .and_then(|v| v.iter_array())
    {
        for item in arr {
            let amt = item.get("amount").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32;
            match item.get("status").and_then(|v| v.as_str()).unwrap_or("") {
                "CURRENT" => status_counts[0] = amt,
                "PLANNING" => status_counts[1] = amt,
                "COMPLETED" => status_counts[2] = amt,
                "PAUSED" => status_counts[3] = amt,
                "DROPPED" => status_counts[4] = amt,
                _ => {}
            }
        }
    }

    let mut score_buckets: Vec<(i32, u32)> = Vec::new();
    if let Some(arr) = m
        .get("stats")
        .and_then(|s| s.get("scoreDistribution"))
        .and_then(|v| v.iter_array())
    {
        for item in arr {
            if let (Some(sc), Some(amt)) = (
                item.get("score").and_then(|v| v.as_i64()),
                item.get("amount").and_then(|v| v.as_i64()),
            ) {
                score_buckets.push((sc as i32, amt.max(0) as u32));
            }
        }
    }
    score_buckets.sort_by_key(|(sc, _)| *sc);
    let score_buckets = score_buckets
        .into_iter()
        .map(|(sc, amt)| (sc.to_string(), amt))
        .collect();

    Ok(MediaDetailData {
        media_id,
        start_date,
        end_date,
        hashtag,
        synonyms,
        main_studio_id,
        main_studio_name,
        producers,
        tags,
        cast,
        staff,
        relations,
        reviews,
        recommendations,
        status_counts,
        score_buckets,
        mean_score,
    })
}

fn parse_image_url(n: Node<'_>) -> Option<String> {
    n.get("image")
        .and_then(|im| im.get("large"))
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("https://"))
        .map(str::to_owned)
}

fn parse_title_label(n: Node<'_>, lang: TitleLang) -> String {
    let en = n.get("english").and_then(|v| v.as_str()).filter(|s| !s.is_empty());
    let ro = n.get("romaji").and_then(|v| v.as_str()).filter(|s| !s.is_empty());
    let na = n.get("native").and_then(|v| v.as_str()).filter(|s| !s.is_empty());
    match lang {
        TitleLang::English => en.or(ro).or(na),
        TitleLang::Romaji => ro.or(en).or(na),
        TitleLang::Native => na.or(ro).or(en),
    }
    .unwrap_or("Untitled")
    .to_owned()
}

/// Parses `{ "data": { "Character": { ... } } }` returned by `CHARACTER_DETAIL_QUERY`.
pub fn parse_character_detail_response(raw: &str) -> Result<CharacterDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let c = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Character"))
        .ok_or_else(|| "Missing Character object in AniList response.".to_owned())?;
    let id = c
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Character.id.".to_owned())? as i32;
    let name_obj = c.get("name");
    let name = name_obj
        .and_then(|n| n.get("full"))
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_owned();
    let native_name = name_obj
        .and_then(|n| n.get("native"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();
    let appearances = c
        .get("media")
        .and_then(|m| m.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let media = parse_media_node(edge.get("node")?)?;
                let role = edge
                    .get("characterRole")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Role".to_owned());
                let va = edge
                    .get("voiceActors")
                    .and_then(|v| v.iter_array())
                    .and_then(|mut a| a.next());
                let (va_staff_id, va_name, va_language) = match va {
                    Some(v) => (
                        v.get("id").and_then(|x| x.as_i64()).map(|x| x as i32),
                        v.get("name")
                            .and_then(|n| n.get("full"))
                            .and_then(|x| x.as_str())
                            .map(str::to_owned),
                        v.get("languageV2")
                            .and_then(|x| x.as_str())
                            .map(str::to_owned),
                    ),
                    None => (None, None, None),
                };
                Some(CharacterAppearanceItem {
                    media,
                    role,
                    va_staff_id,
                    va_name,
                    va_language,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    Ok(CharacterDetailData {
        id,
        name,
        native_name,
        image_url: parse_image_url(c),
        description: c
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
        gender: c.get("gender").and_then(|v| v.as_str()).map(str::to_owned),
        age: c.get("age").and_then(|v| v.as_str()).map(str::to_owned),
        birthday: c.get("dateOfBirth").and_then(parse_fuzzy_date),
        favourites: c.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        is_favourite: c
            .get("isFavourite")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        appearances,
    })
}

/// Parses `{ "data": { "Staff": { ... } } }` returned by `STAFF_DETAIL_QUERY`.
pub fn parse_staff_detail_response(raw: &str) -> Result<StaffDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let s = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Staff"))
        .ok_or_else(|| "Missing Staff object in AniList response.".to_owned())?;
    let id = s
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Staff.id.".to_owned())? as i32;
    let name_obj = s.get("name");
    let name = name_obj
        .and_then(|n| n.get("full"))
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_owned();
    let native_name = name_obj
        .and_then(|n| n.get("native"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();
    let occupations = s
        .get("primaryOccupations")
        .and_then(|v| v.iter_array())
        .map(|it| {
            it.filter_map(|x| x.as_str().map(str::trim))
                .filter(|x| !x.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let years_active = s
        .get("yearsActive")
        .and_then(|v| v.iter_array())
        .map(|it| it.filter_map(|x| x.as_i64().map(|y| y as i32)).collect())
        .unwrap_or_default();
    let voiced_characters = s
        .get("characterMedia")
        .and_then(|m| m.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let media = parse_media_node(edge.get("node")?)?;
                let role = edge
                    .get("characterRole")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Role".to_owned());
                let ch = edge
                    .get("characters")
                    .and_then(|v| v.iter_array())
                    .and_then(|mut a| a.next())?;
                let character_id = ch.get("id")?.as_i64()? as i32;
                let character_name = ch
                    .get("name")
                    .and_then(|n| n.get("full"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Character")
                    .to_owned();
                Some(StaffVoicedItem {
                    character_id,
                    character_name,
                    role,
                    media,
                })
            })
            .collect()
        })
        .unwrap_or_default();
    let production_credits = s
        .get("staffMedia")
        .and_then(|m| m.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let media = parse_media_node(edge.get("node")?)?;
                let role = edge
                    .get("staffRole")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Staff")
                    .to_owned();
                Some(StaffMediaCreditItem { role, media })
            })
            .collect()
        })
        .unwrap_or_default();

    Ok(StaffDetailData {
        id,
        name,
        native_name,
        image_url: parse_image_url(s),
        language: s
            .get("languageV2")
            .and_then(|v| v.as_str())
            .map(str::to_owned),
        occupations,
        hometown: s
            .get("homeTown")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .map(str::to_owned),
        birthday: s.get("dateOfBirth").and_then(parse_fuzzy_date),
        years_active,
        description: s
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
        favourites: s.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        is_favourite: s
            .get("isFavourite")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        voiced_characters,
        production_credits,
    })
}

fn format_relative_unix(created_at: i64) -> String {
    if created_at <= 0 {
        return "Recently".to_owned();
    }
    let now = rune_time::SystemTime::now()
        .duration_since(rune_time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(created_at);
    let diff = (now - created_at).max(0);
    if diff < 3600 {
        format!("{}m ago", (diff / 60).max(1))
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86_400)
    }
}

/// Parses `{ "data": { "Studio": { ... } } }` returned by `STUDIO_DETAIL_QUERY`.
pub fn parse_studio_detail_response(raw: &str) -> Result<StudioDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let s = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Studio"))
        .ok_or_else(|| "Missing Studio object in AniList response.".to_owned())?;
    let id = s
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Studio.id.".to_owned())? as i32;
    let name = s
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown Studio")
        .to_owned();
    let is_animation_studio = s
        .get("isAnimationStudio")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let site_url = s
        .get("siteUrl")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|u| u.starts_with("https://"))
        .map(str::to_owned);
    let favourites = s.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let is_favourite = s
        .get("isFavourite")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let media_obj = s.get("media");
    let page_info = media_obj
        .and_then(|m| m.get("pageInfo"))
        .map(|pi| PageInfo {
            current_page: pi
                .get("currentPage")
                .and_then(|v| v.as_i64())
                .unwrap_or(1)
                .max(1) as u32,
            last_page: pi
                .get("lastPage")
                .and_then(|v| v.as_i64())
                .unwrap_or(1)
                .max(1) as u32,
            has_next_page: pi
                .get("hasNextPage")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            total: pi
                .get("total")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                .max(0) as u32,
        })
        .unwrap_or_default();
    let media = media_obj
        .and_then(|m| m.get("nodes"))
        .and_then(|n| n.iter_array())
        .map(|it| it.filter_map(parse_media_node).collect())
        .unwrap_or_default();
    Ok(StudioDetailData {
        id,
        name,
        is_animation_studio,
        site_url,
        favourites,
        is_favourite,
        media,
        page_info,
    })
}

/// Parses authenticated `FEED_QUERY` notifications and account activities into [`FeedItem`]s.
pub fn parse_feed_response(raw: &str, title_lang: TitleLang) -> Result<Vec<FeedItem>, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let data = doc
        .root()
        .get("data")
        .ok_or_else(|| "Missing data object in AniList feed response.".to_owned())?;
    let mut items: Vec<(i64, FeedItem)> = Vec::new();

    if let Some(arr) = data
        .get("notifPage")
        .and_then(|p| p.get("notifications"))
        .and_then(|v| v.iter_array())
    {
        for n in arr {
            let kind_name = n.get("__typename").and_then(|v| v.as_str()).unwrap_or("");
            let id = n.get("id").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u64;
            let created_at = n.get("createdAt").and_then(|v| v.as_i64()).unwrap_or(0);
            let time_label = format_relative_unix(created_at);
            match kind_name {
                "AiringNotification" => {
                    let ep = n.get("episode").and_then(|v| v.as_i64()).unwrap_or(0);
                    let media_node = n.get("media");
                    let media_id = media_node
                        .and_then(|m| m.get("id"))
                        .and_then(|v| v.as_i64())
                        .map(|x| x as i32);
                    let title = media_node
                        .and_then(|m| m.get("title"))
                        .map(|t| parse_title_label(t, title_lang))
                        .unwrap_or_else(|| "Series".to_owned());
                    items.push((
                        created_at,
                        FeedItem {
                            id: 1_000_000 + id,
                            kind: FeedKind::Airing,
                            author: "AniList".to_owned(),
                            message: format!("Episode {ep} of {title} aired."),
                            time_label,
                            media_id,
                            unread: false,
                            like_count: 0,
                            is_liked: false,
                        },
                    ));
                }
                "ActivityMentionNotification"
                | "ActivityLikeNotification"
                | "ActivityReplyNotification" => {
                    let author = n
                        .get("user")
                        .and_then(|u| u.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("AniList user")
                        .to_owned();
                    let ctx_txt = n
                        .get("context")
                        .and_then(|v| v.as_str())
                        .unwrap_or("interacted with your activity.");
                    items.push((
                        created_at,
                        FeedItem {
                            id: 2_000_000 + id,
                            kind: FeedKind::Mention,
                            author,
                            message: ctx_txt.trim().to_owned(),
                            time_label,
                            media_id: None,
                            unread: false,
                            like_count: 0,
                            is_liked: false,
                        },
                    ));
                }
                _ => {}
            }
        }
    }

    if let Some(arr) = data
        .get("actPage")
        .and_then(|p| p.get("activities"))
        .and_then(|v| v.iter_array())
    {
        for a in arr {
            let kind_name = a.get("__typename").and_then(|v| v.as_str()).unwrap_or("");
            let id = a.get("id").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u64;
            let created_at = a.get("createdAt").and_then(|v| v.as_i64()).unwrap_or(0);
            let time_label = format_relative_unix(created_at);
            let like_count = a.get("likeCount").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32;
            let is_liked = a.get("isLiked").and_then(|v| v.as_bool()).unwrap_or(false);
            let author = a
                .get("user")
                .and_then(|u| u.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("You")
                .to_owned();
            match kind_name {
                "ListActivity" => {
                    let status = a
                        .get("status")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Updated");
                    let progress = a
                        .get("progress")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let media_node = a.get("media");
                    let media_id = media_node
                        .and_then(|m| m.get("id"))
                        .and_then(|v| v.as_i64())
                        .map(|x| x as i32);
                    let title = media_node
                        .and_then(|m| m.get("title"))
                        .map(|t| parse_title_label(t, title_lang))
                        .unwrap_or_else(|| "a title".to_owned());
                    let msg = if progress.is_empty() {
                        format!("{} {title}", humanize_enum(status))
                    } else {
                        format!("{} {progress} of {title}", humanize_enum(status))
                    };
                    items.push((
                        created_at,
                        FeedItem {
                            id: 3_000_000 + id,
                            kind: FeedKind::Activity,
                            author,
                            message: msg,
                            time_label,
                            media_id,
                            unread: false,
                            like_count,
                            is_liked,
                        },
                    ));
                }
                "TextActivity" => {
                    let raw_text = a.get("text").and_then(|v| v.as_str()).unwrap_or("");
                    let clean_text = crate::helpers::parse_rich_review(raw_text)
                        .into_iter()
                        .map(|p| p.text)
                        .collect::<Vec<_>>()
                        .join("\n\n");
                    items.push((
                        created_at,
                        FeedItem {
                            id: 4_000_000 + id,
                            kind: FeedKind::Activity,
                            author,
                            message: clean_text,
                            time_label,
                            media_id: None,
                            unread: false,
                            like_count,
                            is_liked,
                        },
                    ));
                }
                _ => {}
            }
        }
    }

    items.sort_by(|(a_ts, _), (b_ts, _)| b_ts.cmp(a_ts));
    Ok(items.into_iter().map(|(_, item)| item).collect())
}

fn format_countdown(secs: i64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_media_detail_response_with_cast_staff_relations_reviews_and_stats() {
        let sample = r##"{
            "data": {
                "Media": {
                    "id": 21,
                    "startDate": { "year": 1999, "month": 10, "day": 20 },
                    "endDate": { "year": null, "month": null, "day": null },
                    "hashtag": "#ONEPIECE",
                    "synonyms": ["OP"],
                    "meanScore": 87,
                    "tags": [{ "name": "Pirates", "isMediaSpoiler": false }],
                    "studios": { "edges": [{ "isMain": false, "node": { "id": 9, "name": "Fuji TV" } }] },
                    "characters": {
                        "edges": [{
                            "role": "MAIN",
                            "node": { "id": 40, "name": { "full": "Monkey D. Luffy", "native": "モンキー・D・ルフィ" } },
                            "voiceActors": [{ "id": 95, "name": { "full": "Mayumi Tanaka", "native": "田中真弓" }, "languageV2": "Japanese" }]
                        }]
                    },
                    "staff": {
                        "edges": [{ "role": "Original Creator", "node": { "id": 1881, "name": { "full": "Eiichiro Oda", "native": "尾田栄一郎" } } }]
                    },
                    "relations": {
                        "edges": [{
                            "relationType": "ADAPTATION",
                            "node": {
                                "id": 30013,
                                "type": "MANGA",
                                "format": "MANGA",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" },
                                "coverImage": { "large": "https://s4.anilist.co/file/op.jpg" }
                            }
                        }]
                    },
                    "recommendations": { "nodes": [] },
                    "reviews": {
                        "nodes": [{
                            "id": 77,
                            "summary": "Timeless adventure",
                            "body": "Great worldbuilding.",
                            "rating": 120,
                            "score": 95,
                            "user": { "name": "nakama" }
                        }]
                    },
                    "stats": {
                        "statusDistribution": [
                            { "status": "CURRENT", "amount": 1000 },
                            { "status": "COMPLETED", "amount": 200 }
                        ],
                        "scoreDistribution": [
                            { "score": 90, "amount": 500 },
                            { "score": 80, "amount": 300 }
                        ]
                    }
                }
            }
        }"##;
        let d = parse_media_detail_response(sample).expect("parse detail");
        assert_eq!(d.media_id, 21);
        assert_eq!(d.start_date, Some(SimpleDate::new(1999, 10, 20)));
        assert_eq!(d.end_date, None);
        assert_eq!(d.hashtag.as_deref(), Some("#ONEPIECE"));
        assert_eq!(d.main_studio_id, Some(9));
        assert_eq!(d.main_studio_name.as_deref(), Some("Fuji TV"));
        assert_eq!(d.producers, vec!["Fuji TV"]);
        assert_eq!(d.cast.len(), 1);
        assert_eq!(d.cast[0].role, "Main");
        assert_eq!(d.cast[0].va_name.as_deref(), Some("Mayumi Tanaka"));
        assert_eq!(d.staff.len(), 1);
        assert_eq!(d.staff[0].name, "Eiichiro Oda");
        assert_eq!(d.relations.len(), 1);
        assert_eq!(d.relations[0].relation_label, "Adaptation");
        assert_eq!(d.reviews.len(), 1);
        assert_eq!(d.reviews[0].author, "nakama");
        assert_eq!(d.status_counts, [1000, 0, 200, 0, 0]);
        assert_eq!(d.score_buckets, vec![("80".to_owned(), 300), ("90".to_owned(), 500)]);
    }

    #[test]
    fn parses_anilist_browse_response_with_rune_json() {
        let sample = r##"{
            "data": {
                "Page": {
                    "media": [{
                        "id": 999,
                        "type": "ANIME",
                        "format": "TV",
                        "status": "RELEASING",
                        "isLicensed": true,
                        "title": { "romaji": "Hoshi no Kiroku", "english": "Star Log", "native": "星の記録" },
                        "episodes": 12,
                        "season": "FALL",
                        "seasonYear": 2026,
                        "averageScore": 86,
                        "popularity": 12000,
                        "genres": ["Sci-Fi", "Drama"],
                        "studios": { "nodes": [{ "id": 1, "name": "Studio Kumo" }] },
                        "nextAiringEpisode": { "episode": 4, "timeUntilAiring": 97200 },
                        "mediaListEntry": {
                            "status": "CURRENT",
                            "progress": 3,
                            "score": 85,
                            "private": false,
                            "startedAt": { "year": 2026, "month": 10, "day": 2 },
                            "updatedAt": 1766700000
                        }
                    }]
                }
            }
        }"##;

        let items = parse_browse_media_page(sample).expect("parse browse");
        assert_eq!(items.len(), 1);
        let m = &items[0];
        assert_eq!(m.id, 999);
        assert_eq!(m.title.english.as_deref(), Some("Star Log"));
        assert_eq!(m.studio, "Studio Kumo");
        assert_eq!(m.next_airing.as_ref().unwrap().label, "1d 3h");
        assert_eq!(m.list_entry.as_ref().unwrap().progress, 3);
        assert_eq!(
            m.list_entry.as_ref().unwrap().started_at,
            Some(SimpleDate::new(2026, 10, 2))
        );
    }

    #[test]
    fn parses_viewer_and_media_list_collection() {
        let viewer_json = r#"{"data":{"Viewer":{"id":42,"name":"sabisho"}}}"#;
        let v = parse_viewer_response(viewer_json).expect("viewer");
        assert_eq!(v.id, 42);
        assert_eq!(v.name, "sabisho");

        let list_json = r#"{
            "data": {
                "MediaListCollection": {
                    "lists": [{
                        "name": "Favorites",
                        "isCustomList": true,
                        "status": null,
                        "entries": [{
                            "status": "CURRENT",
                            "progress": 5,
                            "score": 90,
                            "private": true,
                            "notes": "Great",
                            "updatedAt": 1766700001,
                            "media": {
                                "id": 777,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "Test", "english": "Test Show", "native": "テスト" },
                                "episodes": 12,
                                "genres": ["Sci-Fi"],
                                "studios": { "nodes": [{ "id": 1, "name": "Studio X" }] }
                            }
                        }]
                    }]
                }
            }
        }"#;
        let (items, customs) = parse_media_list_collection(list_json).expect("list collection");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, 777);
        assert_eq!(items[0].list_entry.as_ref().unwrap().progress, 5);
        assert!(items[0].list_entry.as_ref().unwrap().private);
        assert_eq!(customs, vec!["Favorites".to_owned()]);
    }

    #[test]
    fn parses_character_staff_and_feed_responses() {
        let char_json = r#"{
            "data": {
                "Character": {
                    "id": 40,
                    "name": { "full": "Monkey D. Luffy", "native": "モンキー・D・ルフィ" },
                    "image": { "large": "https://s4.anilist.co/file/luffy.jpg" },
                    "description": "Captain of the Straw Hat Pirates.",
                    "gender": "Male",
                    "age": "19",
                    "dateOfBirth": { "year": null, "month": 5, "day": 5 },
                    "favourites": 140000,
                    "isFavourite": true,
                    "media": {
                        "edges": [{
                            "characterRole": "MAIN",
                            "node": {
                                "id": 21,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" },
                                "coverImage": { "large": "https://s4.anilist.co/file/op.jpg" }
                            },
                            "voiceActors": [{
                                "id": 95,
                                "name": { "full": "Mayumi Tanaka" },
                                "languageV2": "Japanese"
                            }]
                        }]
                    }
                }
            }
        }"#;
        let ch = parse_character_detail_response(char_json).expect("character parse");
        assert_eq!(ch.id, 40);
        assert_eq!(ch.name, "Monkey D. Luffy");
        assert_eq!(ch.image_url.as_deref(), Some("https://s4.anilist.co/file/luffy.jpg"));
        assert_eq!(ch.appearances.len(), 1);
        assert_eq!(ch.appearances[0].va_staff_id, Some(95));

        let staff_json = r#"{
            "data": {
                "Staff": {
                    "id": 95,
                    "name": { "full": "Mayumi Tanaka", "native": "田中真弓" },
                    "image": { "large": "https://s4.anilist.co/file/tanaka.jpg" },
                    "languageV2": "Japanese",
                    "primaryOccupations": ["Voice Actor"],
                    "homeTown": "Tokyo, Japan",
                    "dateOfBirth": { "year": 1955, "month": 1, "day": 15 },
                    "yearsActive": [1978],
                    "description": "Veteran voice actress.",
                    "favourites": 8200,
                    "isFavourite": false,
                    "characterMedia": {
                        "edges": [{
                            "characterRole": "MAIN",
                            "node": {
                                "id": 21,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" }
                            },
                            "characters": [{
                                "id": 40,
                                "name": { "full": "Monkey D. Luffy" }
                            }]
                        }]
                    },
                    "staffMedia": {
                        "edges": [{
                            "staffRole": "Theme Song Performance",
                            "node": {
                                "id": 21,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" }
                            }
                        }]
                    }
                }
            }
        }"#;
        let st = parse_staff_detail_response(staff_json).expect("staff parse");
        assert_eq!(st.id, 95);
        assert_eq!(st.language.as_deref(), Some("Japanese"));
        assert_eq!(st.voiced_characters.len(), 1);
        assert_eq!(st.voiced_characters[0].character_id, 40);
        assert_eq!(st.production_credits.len(), 1);

        let feed_json = r#"{
            "data": {
                "notifPage": {
                    "notifications": [{
                        "__typename": "AiringNotification",
                        "id": 12,
                        "episode": 5,
                        "createdAt": 1766700000,
                        "media": {
                            "id": 21,
                            "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" }
                        }
                    }]
                },
                "actPage": {
                    "activities": [{
                        "__typename": "TextActivity",
                        "id": 77,
                        "text": "<b>Great</b> episode!<br>img420(https://example.com/a.gif)",
                        "likeCount": 4,
                        "isLiked": true,
                        "createdAt": 1766700010,
                        "user": { "name": "sabisho" }
                    }]
                }
            }
        }"#;
        let feed = parse_feed_response(feed_json, TitleLang::English).expect("feed parse");
        assert_eq!(feed.len(), 2);
        assert_eq!(feed[0].kind, FeedKind::Activity);
        assert_eq!(feed[0].author, "sabisho");
        assert!(!feed[0].message.contains("<b>"));
        assert!(!feed[0].message.contains("img420("));
        assert_eq!(feed[1].kind, FeedKind::Airing);
        assert_eq!(feed[1].media_id, Some(21));

        let studio_json = r#"{
            "data": {
                "Studio": {
                    "id": 21,
                    "name": "MAPPA",
                    "isAnimationStudio": true,
                    "siteUrl": "https://anilist.co/studio/21",
                    "favourites": 42000,
                    "isFavourite": true,
                    "media": {
                        "pageInfo": { "currentPage": 1, "lastPage": 4, "hasNextPage": true, "total": 90 },
                        "nodes": [{
                            "id": 113415,
                            "type": "ANIME",
                            "format": "TV",
                            "status": "FINISHED",
                            "title": { "romaji": "Jujutsu Kaisen", "english": "JUJUTSU KAISEN", "native": "呪術廻戦" },
                            "episodes": 24,
                            "season": "FALL",
                            "seasonYear": 2020,
                            "averageScore": 86,
                            "popularity": 700000,
                            "coverImage": { "large": "https://s4.anilist.co/file/jjk.jpg" }
                        }]
                    }
                }
            }
        }"#;
        let studio = parse_studio_detail_response(studio_json).expect("studio parse");
        assert_eq!(studio.id, 21);
        assert_eq!(studio.name, "MAPPA");
        assert!(studio.is_animation_studio);
        assert_eq!(studio.site_url.as_deref(), Some("https://anilist.co/studio/21"));
        assert_eq!(studio.page_info.last_page, 4);
        assert_eq!(studio.page_info.total, 90);
        assert_eq!(studio.media.len(), 1);
        assert_eq!(studio.media[0].id, 113415);
    }
}
