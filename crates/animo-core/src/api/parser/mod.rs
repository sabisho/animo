//! Pure `rune_json` parser mapping AniList GraphQL v2 payloads into `animo-core` models.

use rune_json::Node;

use crate::api::is_safe_https_url;
use crate::helpers::sanitize_display_text;
use crate::model::{
    ListStatus, Media, MediaFormat, MediaListEntry, MediaSeason, MediaStatus, MediaTitle,
    MediaType, NextAiring, PageInfo, SimpleDate,
};

/// High-bit namespace tags for [`FeedItem::id`] so notification/activity IDs from different
/// AniList tables can never collide with each other or with real numeric IDs.
pub const FEED_NS_AIRING: u64 = 1 << 60;
pub const FEED_NS_MENTION: u64 = 2 << 60;
pub const FEED_NS_LIST_ACTIVITY: u64 = 3 << 60;
pub const FEED_NS_TEXT_ACTIVITY: u64 = 4 << 60;

#[inline]
pub(super) fn clean_str(n: Option<Node<'_>>) -> Option<String> {
    n.and_then(|v| v.as_str()).map(sanitize_display_text)
}

#[inline]
pub(super) fn safe_url_str(v: Node<'_>) -> Option<String> {
    v.as_str()
        .map(str::trim)
        .filter(|s| is_safe_https_url(s))
        .map(str::to_owned)
}

/// Extracts the first GraphQL error message from `{ "errors": [{ "message": "..." }] }`, if any.
pub fn extract_graphql_error(raw: &str) -> Option<String> {
    if !raw.contains("\"errors\"") {
        return None;
    }
    let doc = rune_json::parse(raw).ok()?;
    let errors = doc.root().get("errors")?;
    let first = errors.iter_array()?.next()?;
    first.get("message")?.as_str().map(sanitize_display_text)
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
        .and_then(safe_url_str);
    let banner_url = v.get("bannerImage").and_then(safe_url_str);
    Ok(ViewerInfo {
        id: id as i32,
        name: sanitize_display_text(name),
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
            && let Some(name) = clean_str(list.get("name"))
            && !name.is_empty()
            && !custom_names.iter().any(|existing| existing == &name)
        {
            custom_names.push(name);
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
    let romaji = clean_str(title_node.and_then(|t| t.get("romaji")))
        .unwrap_or_else(|| "Untitled".to_owned());
    let english = clean_str(title_node.and_then(|t| t.get("english"))).filter(|s| !s.is_empty());
    let native = clean_str(title_node.and_then(|t| t.get("native"))).unwrap_or_default();

    let studio = clean_str(
        n.get("studios")
            .and_then(|s| s.get("nodes"))
            .and_then(|arr| arr.iter_array())
            .and_then(|mut it| it.next())
            .and_then(|node| node.get("name")),
    )
    .unwrap_or_else(|| "Unknown".to_owned());

    let genres = n
        .get("genres")
        .and_then(|g| g.iter_array())
        .map(|it| it.filter_map(|x| clean_str(Some(x))).collect())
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

    let cover_url = n.get("coverImage").and_then(|c| {
        c.get("extraLarge")
            .and_then(safe_url_str)
            .or_else(|| c.get("large").and_then(safe_url_str))
    });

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
        synopsis: clean_str(n.get("description")).unwrap_or_default(),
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
        notes: clean_str(n.get("notes")).unwrap_or_default(),
    })
}

pub(super) fn parse_fuzzy_date(n: Node<'_>) -> Option<SimpleDate> {
    let year = n.get("year")?.as_i64()? as i32;
    let month = n.get("month")?.as_i64()?.clamp(1, 12) as u8;
    let day = n.get("day")?.as_i64()?.clamp(1, 31) as u8;
    Some(SimpleDate::new(year, month, day))
}

/// Parses a `dateOfBirth` fuzzy date where AniList frequently omits or nulls `year`.
pub(super) fn parse_birthday_date(n: Node<'_>) -> Option<SimpleDate> {
    let year = n.get("year").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let month = n.get("month")?.as_i64()?.clamp(1, 12) as u8;
    let day = n.get("day")?.as_i64()?.clamp(1, 31) as u8;
    Some(SimpleDate::new(year, month, day))
}

pub(super) fn humanize_enum(raw: &str) -> String {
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

pub(super) fn parse_image_url(n: Node<'_>) -> Option<String> {
    n.get("image")
        .and_then(|im| im.get("large"))
        .and_then(safe_url_str)
}

pub(super) fn parse_title_label(n: Node<'_>, lang: crate::model::TitleLang) -> String {
    let en = clean_str(n.get("english")).filter(|s| !s.is_empty());
    let ro = clean_str(n.get("romaji")).filter(|s| !s.is_empty());
    let na = clean_str(n.get("native")).filter(|s| !s.is_empty());
    match lang {
        crate::model::TitleLang::English => en.or(ro).or(na),
        crate::model::TitleLang::Romaji => ro.or(en).or(na),
        crate::model::TitleLang::Native => na.or(ro).or(en),
    }
    .unwrap_or_else(|| "Untitled".to_owned())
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


mod detail;
mod feed;

pub use detail::{
    parse_character_detail_response, parse_media_detail_response, parse_staff_detail_response,
};
pub use feed::{parse_feed_response, parse_studio_detail_response};

#[cfg(test)]
mod tests;
