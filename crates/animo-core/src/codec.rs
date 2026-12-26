//! First-party `rune_json` codecs (zero `serde` / `serde_json`).

use crate::model::{
    CustomList, DensityChoice, ListStatus, Media, MediaFormat, MediaListEntry, MediaSeason,
    MediaStatus, MediaTitle, MediaType, NextAiring, ScoreFormat, Settings, SimpleDate, ThemeChoice,
    TitleLang,
};

/// Encodes [`Settings`] to compact RFC 8259 JSON via `rune_json::JsonWriter`.
pub fn settings_to_json(settings: &Settings) -> Result<String, rune_json::JsonError> {
    let mut out = String::new();
    let mut w = rune_json::JsonWriter::compact(&mut out);
    w.begin_object()?;
    w.field_str("title_lang", settings.title_lang.as_str())?;
    w.field_str("score_format", settings.score_format.as_str())?;
    w.field_str("theme", settings.theme.as_str())?;
    w.field_bool("default_private", settings.default_private)?;
    w.field_bool("auto_start_date", settings.auto_start_date)?;
    w.field_bool("auto_complete", settings.auto_complete)?;
    w.field_str("density", settings.density.as_str())?;
    w.field_bool("reduced_motion", settings.reduced_motion)?;
    w.field_bool("week_starts_sunday", settings.week_starts_sunday)?;
    w.field_bool("offline_read_only", settings.offline_read_only)?;
    w.field_bool("notify_airing", settings.notify_airing)?;
    w.field_bool("notify_social", settings.notify_social)?;
    w.field_bool("followers_only_feed", settings.followers_only_feed)?;
    w.field_bool("hide_spoilers_default", settings.hide_spoilers_default)?;
    w.field_bool("show_adult_content", settings.show_adult_content)?;
    w.field_str("anilist_client_id", &settings.anilist_client_id)?;
    if let Some(lists) = &settings.custom_lists {
        w.key("custom_lists")?;
        w.begin_array()?;
        for item in lists {
            w.begin_object()?;
            w.field_str("name", &item.name)?;
            w.field_bool("is_public", item.is_public)?;
            w.end_object()?;
        }
        w.end_array()?;
    }
    w.end_object()?;
    w.finish()?;
    Ok(out)
}

/// Decodes [`Settings`] from RFC 8259 JSON via `rune_json::parse`, filling missing fields with
/// defaults.
pub fn settings_from_json(raw: &str) -> Result<Settings, rune_json::JsonError> {
    let doc = rune_json::parse(raw)?;
    let root = doc.root();
    let mut s = Settings::default();
    if let Some(v) = root.get("title_lang").and_then(|n| n.as_str()) {
        s.title_lang = TitleLang::from_str_lossy(v);
    }
    if let Some(v) = root.get("score_format").and_then(|n| n.as_str()) {
        s.score_format = ScoreFormat::from_str_lossy(v);
    }
    if let Some(v) = root.get("theme").and_then(|n| n.as_str()) {
        s.theme = ThemeChoice::from_str_lossy(v);
    }
    if let Some(v) = root.get("default_private").and_then(|n| n.as_bool()) {
        s.default_private = v;
    }
    if let Some(v) = root.get("auto_start_date").and_then(|n| n.as_bool()) {
        s.auto_start_date = v;
    }
    if let Some(v) = root.get("auto_complete").and_then(|n| n.as_bool()) {
        s.auto_complete = v;
    }
    if let Some(v) = root.get("density").and_then(|n| n.as_str()) {
        s.density = DensityChoice::from_str_lossy(v);
    }
    if let Some(v) = root.get("reduced_motion").and_then(|n| n.as_bool()) {
        s.reduced_motion = v;
    }
    if let Some(v) = root.get("week_starts_sunday").and_then(|n| n.as_bool()) {
        s.week_starts_sunday = v;
    }
    if let Some(v) = root.get("offline_read_only").and_then(|n| n.as_bool()) {
        s.offline_read_only = v;
    }
    if let Some(v) = root.get("notify_airing").and_then(|n| n.as_bool()) {
        s.notify_airing = v;
    }
    if let Some(v) = root.get("notify_social").and_then(|n| n.as_bool()) {
        s.notify_social = v;
    }
    if let Some(v) = root.get("followers_only_feed").and_then(|n| n.as_bool()) {
        s.followers_only_feed = v;
    }
    if let Some(v) = root.get("hide_spoilers_default").and_then(|n| n.as_bool()) {
        s.hide_spoilers_default = v;
    }
    if let Some(v) = root.get("show_adult_content").and_then(|n| n.as_bool()) {
        s.show_adult_content = v;
    }
    if let Some(v) = root.get("anilist_client_id").and_then(|n| n.as_str())
        && v.len() <= 16
        && v.bytes().all(|b| b.is_ascii_digit())
    {
        s.anilist_client_id = v.to_owned();
    }
    if let Some(arr) = root.get("custom_lists").and_then(|n| n.iter_array()) {
        let mut lists = Vec::new();
        for item in arr {
            if let Some(name) = item.get("name").and_then(|n| n.as_str())
                && !name.trim().is_empty()
            {
                let is_public = item
                    .get("is_public")
                    .and_then(|n| n.as_bool())
                    .unwrap_or(true);
                lists.push(CustomList {
                    name: name.to_owned(),
                    is_public,
                });
            }
        }
        s.custom_lists = Some(lists);
    }
    Ok(s)
}

fn media_type_str(t: MediaType) -> &'static str {
    match t {
        MediaType::Anime => "ANIME",
        MediaType::Manga => "MANGA",
    }
}

fn media_format_str(f: MediaFormat) -> &'static str {
    match f {
        MediaFormat::Tv => "TV",
        MediaFormat::TvShort => "TV_SHORT",
        MediaFormat::Movie => "MOVIE",
        MediaFormat::Special => "SPECIAL",
        MediaFormat::Ova => "OVA",
        MediaFormat::Ona => "ONA",
        MediaFormat::Music => "MUSIC",
        MediaFormat::Manga => "MANGA",
        MediaFormat::Novel => "NOVEL",
        MediaFormat::OneShot => "ONE_SHOT",
    }
}

fn media_status_str(s: MediaStatus) -> &'static str {
    match s {
        MediaStatus::Finished => "FINISHED",
        MediaStatus::Releasing => "RELEASING",
        MediaStatus::NotYetReleased => "NOT_YET_RELEASED",
        MediaStatus::Cancelled => "CANCELLED",
        MediaStatus::Hiatus => "HIATUS",
    }
}

fn media_season_str(s: MediaSeason) -> &'static str {
    match s {
        MediaSeason::Winter => "WINTER",
        MediaSeason::Spring => "SPRING",
        MediaSeason::Summer => "SUMMER",
        MediaSeason::Fall => "FALL",
    }
}

fn list_status_str(s: ListStatus) -> &'static str {
    match s {
        ListStatus::All => "ALL",
        ListStatus::Current => "CURRENT",
        ListStatus::Planning => "PLANNING",
        ListStatus::Completed => "COMPLETED",
        ListStatus::Paused => "PAUSED",
        ListStatus::Dropped => "DROPPED",
        ListStatus::Repeating => "REPEATING",
    }
}

/// Schema version written into every cached JSON envelope (`{ "v": 1, "fetched_at": ..., "data": ... }`).
pub const CACHE_ENVELOPE_VERSION: u32 = 1;

/// Single-pass envelope writer: writes `{"v":1,"fetched_at":...,"data":...}` directly through
/// `JsonWriter` with zero intermediate `String` and zero re-parsing.
pub fn write_cache_envelope(
    fetched_at: u64,
    write_data: impl FnOnce(&mut rune_json::JsonWriter<'_, String>) -> Result<(), rune_json::JsonError>,
) -> Result<String, rune_json::JsonError> {
    let mut out = String::with_capacity(256);
    let mut w = rune_json::JsonWriter::compact(&mut out);
    w.begin_object()?;
    w.field_i64("v", CACHE_ENVELOPE_VERSION as i64)?;
    w.field_i64("fetched_at", fetched_at as i64)?;
    w.key("data")?;
    write_data(&mut w)?;
    w.end_object()?;
    w.finish()?;
    Ok(out)
}

/// Single-pass envelope reader: parses `raw` once, validates schema version, and passes the
/// borrowed `data` [`rune_json::Node`] directly to `decode` (zero re-serialization / zero copy).
pub fn read_cache_envelope<T>(
    raw: &str,
    expected_v: u32,
    decode: impl FnOnce(rune_json::Node<'_>) -> Option<T>,
) -> Option<(u64, T)> {
    let doc = rune_json::parse(raw).ok()?;
    let root = doc.root();
    let v = root.get("v")?.as_i64()?;
    if v != expected_v as i64 {
        return None;
    }
    let fetched_at = root.get("fetched_at")?.as_i64()?.max(0) as u64;
    let data_node = root.get("data")?;
    let val = decode(data_node)?;
    Some((fetched_at, val))
}

/// Encodes synced [`Media`] items and custom list names directly into a [`rune_json::JsonWriter`].
pub fn write_synced_list(
    w: &mut rune_json::JsonWriter<'_, String>,
    items: &[Media],
    custom_lists: &[String],
) -> Result<(), rune_json::JsonError> {
    w.begin_object()?;
    w.key("custom_lists")?;
    w.begin_array()?;
    for name in custom_lists {
        w.str(name)?;
    }
    w.end_array()?;
    w.key("items")?;
    w.begin_array()?;
    for m in items {
        write_media_obj(w, m)?;
    }
    w.end_array()?;
    w.end_object()
}

/// Parses synced [`Media`] items and custom list names directly from a borrowed `Node`.
pub fn parse_synced_list_node(root: rune_json::Node<'_>) -> (Vec<Media>, Vec<String>) {
    let custom_lists = root
        .get("custom_lists")
        .and_then(|n| n.iter_array())
        .map(|it| it.filter_map(|x| x.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();

    let mut items = Vec::new();
    if let Some(arr) = root.get("items").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(m) = parse_media_obj(n) {
                items.push(m);
            }
        }
    }
    (items, custom_lists)
}

/// Wraps an already-encoded JSON `data` payload inside a versioned cache envelope.
pub fn wrap_cache_envelope(fetched_at: u64, data_json: &str) -> Result<String, rune_json::JsonError> {
    let data_doc = rune_json::parse(data_json)?;
    let mut out = String::new();
    let mut w = rune_json::JsonWriter::compact(&mut out);
    w.begin_object()?;
    w.field_i64("v", CACHE_ENVELOPE_VERSION as i64)?;
    w.field_i64("fetched_at", fetched_at as i64)?;
    w.key("data")?;
    w.node(data_doc.root())?;
    w.end_object()?;
    w.finish()?;
    Ok(out)
}

/// Validates envelope schema version and extracts `(fetched_at, data_json)` if matching.
pub fn unwrap_cache_envelope(raw: &str, expected_v: u32) -> Option<(u64, String)> {
    let doc = rune_json::parse(raw).ok()?;
    let root = doc.root();
    let v = root.get("v")?.as_i64()?;
    if v != expected_v as i64 {
        return None;
    }
    let fetched_at = root.get("fetched_at")?.as_i64()?.max(0) as u64;
    let data_node = root.get("data")?;
    let mut out = String::new();
    let mut w = rune_json::JsonWriter::compact(&mut out);
    w.node(data_node).ok()?;
    w.finish().ok()?;
    Some((fetched_at, out))
}

pub(crate) fn write_simple_date_obj(
    w: &mut rune_json::JsonWriter<'_, String>,
    d: SimpleDate,
) -> Result<(), rune_json::JsonError> {
    w.begin_object()?;
    w.field_i64("year", d.year as i64)?;
    w.field_i64("month", d.month as i64)?;
    w.field_i64("day", d.day as i64)?;
    w.end_object()
}

pub(crate) fn write_media_obj(
    w: &mut rune_json::JsonWriter<'_, String>,
    m: &Media,
) -> Result<(), rune_json::JsonError> {
    w.begin_object()?;
    w.field_i64("id", m.id as i64)?;
    w.field_str("type", media_type_str(m.media_type))?;
    w.field_str("format", media_format_str(m.format))?;
    w.field_str("status", media_status_str(m.status))?;
    if let Some(sn) = m.season {
        w.field_str("season", media_season_str(sn))?;
    }
    if let Some(y) = m.season_year {
        w.field_i64("season_year", y as i64)?;
    }
    if let Some(v) = m.episodes {
        w.field_i64("episodes", v as i64)?;
    }
    if let Some(v) = m.chapters {
        w.field_i64("chapters", v as i64)?;
    }
    if let Some(v) = m.volumes {
        w.field_i64("volumes", v as i64)?;
    }
    if let Some(v) = m.duration {
        w.field_i64("duration", v as i64)?;
    }
    w.field_i64("average_score", m.average_score as i64)?;
    w.field_i64("popularity", m.popularity as i64)?;
    w.field_i64("favourites", m.favourites as i64)?;
    w.field_i64("trending", m.trending as i64)?;
    w.field_str("country", &m.country)?;
    w.field_str("source", &m.source)?;
    w.field_bool("is_licensed", m.is_licensed)?;
    w.field_bool("is_favourite", m.is_favourite)?;
    w.field_str("synopsis", &m.synopsis)?;
    w.key("title")?;
    w.begin_object()?;
    if let Some(eng) = &m.title.english {
        w.field_str("english", eng)?;
    }
    w.field_str("romaji", &m.title.romaji)?;
    w.field_str("native", &m.title.native)?;
    w.end_object()?;
    w.field_str("studio", &m.studio)?;
    w.field_str("poster_code", &m.poster_code)?;
    w.field_i64("poster_accent_idx", m.poster_accent_idx as i64)?;
    if let Some(url) = &m.cover_url {
        w.field_str("cover_url", url)?;
    }
    w.key("genres")?;
    w.begin_array()?;
    for g in &m.genres {
        w.str(g)?;
    }
    w.end_array()?;
    if let Some(na) = &m.next_airing {
        w.key("next_airing")?;
        w.begin_object()?;
        w.field_i64("episode", na.episode as i64)?;
        w.field_str("label", &na.label)?;
        w.end_object()?;
    }
    if let Some(e) = &m.list_entry {
        w.key("list_entry")?;
        w.begin_object()?;
        if let Some(eid) = e.id {
            w.field_i64("id", eid as i64)?;
        }
        w.field_str("status", list_status_str(e.status))?;
        w.field_i64("progress", e.progress as i64)?;
        w.field_i64("progress_volumes", e.progress_volumes as i64)?;
        w.field_i64("score", e.score as i64)?;
        w.field_i64("repeat", e.repeat as i64)?;
        w.field_bool("private", e.private)?;
        if let Some(d) = e.started_at {
            w.key("started_at")?;
            write_simple_date_obj(w, d)?;
        }
        if let Some(d) = e.completed_at {
            w.key("completed_at")?;
            write_simple_date_obj(w, d)?;
        }
        w.field_i64("updated_at", e.updated_at)?;
        w.field_str("notes", &e.notes)?;
        w.end_object()?;
    }
    w.end_object()
}

/// Encodes synced [`Media`] items and custom list names as compact RFC 8259 JSON via `rune_json`.
pub fn synced_list_to_json(
    items: &[Media],
    custom_lists: &[String],
) -> Result<String, rune_json::JsonError> {
    let mut out = String::with_capacity(items.len() * 256 + 64);
    let mut w = rune_json::JsonWriter::compact(&mut out);
    write_synced_list(&mut w, items, custom_lists)?;
    w.finish()?;
    Ok(out)
}

pub(crate) fn parse_simple_date(n: rune_json::Node<'_>) -> Option<SimpleDate> {
    let year = n.get("year")?.as_i64()? as i32;
    let month = n.get("month")?.as_i64()?.clamp(1, 12) as u8;
    let day = n.get("day")?.as_i64()?.clamp(1, 31) as u8;
    Some(SimpleDate::new(year, month, day))
}

pub(crate) fn parse_media_obj(n: rune_json::Node<'_>) -> Option<Media> {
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
    let title = MediaTitle {
        english: title_node
            .and_then(|t| t.get("english"))
            .and_then(|v| v.as_str())
            .map(str::to_owned),
        romaji: title_node
            .and_then(|t| t.get("romaji"))
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled")
            .to_owned(),
        native: title_node
            .and_then(|t| t.get("native"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
    };
    let genres = n
        .get("genres")
        .and_then(|g| g.iter_array())
        .map(|it| it.filter_map(|x| x.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    let next_airing = n.get("next_airing").and_then(|na| {
        Some(NextAiring {
            episode: na.get("episode")?.as_i64()? as i32,
            label: na.get("label")?.as_str()?.to_owned(),
        })
    });
    let list_entry = n.get("list_entry").and_then(|e| {
        let st = match e.get("status")?.as_str()? {
            "CURRENT" => ListStatus::Current,
            "PLANNING" => ListStatus::Planning,
            "COMPLETED" => ListStatus::Completed,
            "PAUSED" => ListStatus::Paused,
            "DROPPED" => ListStatus::Dropped,
            "REPEATING" => ListStatus::Repeating,
            _ => return None,
        };
        Some(MediaListEntry {
            id: e.get("id").and_then(|v| v.as_i64()).map(|v| v as i32),
            status: st,
            progress: e.get("progress").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            progress_volumes: e
                .get("progress_volumes")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32,
            score: e.get("score").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            repeat: e.get("repeat").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
            private: e.get("private").and_then(|v| v.as_bool()).unwrap_or(false),
            started_at: e.get("started_at").and_then(parse_simple_date),
            completed_at: e.get("completed_at").and_then(parse_simple_date),
            updated_at: e.get("updated_at").and_then(|v| v.as_i64()).unwrap_or(0),
            notes: e
                .get("notes")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_owned(),
        })
    });
    Some(Media {
        id,
        media_type,
        format,
        status,
        season,
        season_year: n.get("season_year").and_then(|v| v.as_i64()).map(|v| v as i32),
        episodes: n.get("episodes").and_then(|v| v.as_i64()).map(|v| v as i32),
        chapters: n.get("chapters").and_then(|v| v.as_i64()).map(|v| v as i32),
        volumes: n.get("volumes").and_then(|v| v.as_i64()).map(|v| v as i32),
        duration: n.get("duration").and_then(|v| v.as_i64()).map(|v| v as i32),
        average_score: n.get("average_score").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        popularity: n.get("popularity").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        favourites: n.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        trending: n.get("trending").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        country: n
            .get("country")
            .and_then(|v| v.as_str())
            .unwrap_or("JP")
            .to_owned(),
        source: n
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or("ORIGINAL")
            .to_owned(),
        is_licensed: n.get("is_licensed").and_then(|v| v.as_bool()).unwrap_or(true),
        is_favourite: n.get("is_favourite").and_then(|v| v.as_bool()).unwrap_or(false),
        synopsis: n
            .get("synopsis")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
        title,
        studio: n
            .get("studio")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_owned(),
        poster_code: n
            .get("poster_code")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
        poster_accent_idx: n
            .get("poster_accent_idx")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as u8,
        cover_url: n
            .get("cover_url")
            .and_then(|v| v.as_str())
            .filter(|s| s.starts_with("https://"))
            .map(str::to_owned),
        genres,
        tags: Vec::new(),
        next_airing,
        list_entry,
    })
}

/// Decodes synced [`Media`] items and custom list names written by [`synced_list_to_json`].
pub fn synced_list_from_json(raw: &str) -> Result<(Vec<Media>, Vec<String>), rune_json::JsonError> {
    let doc = rune_json::parse(raw)?;
    Ok(parse_synced_list_node(doc.root()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trips_via_native_rune_json() {
        let original = Settings {
            title_lang: TitleLang::Romaji,
            score_format: ScoreFormat::Point10Decimal,
            theme: ThemeChoice::Dark,
            default_private: true,
            auto_start_date: false,
            auto_complete: true,
            density: DensityChoice::Compact,
            reduced_motion: true,
            week_starts_sunday: true,
            offline_read_only: true,
            notify_airing: false,
            notify_social: false,
            followers_only_feed: true,
            hide_spoilers_default: false,
            show_adult_content: true,
            anilist_client_id: "12345".to_owned(),
            custom_lists: Some(vec![
                CustomList {
                    name: "Weekend".to_owned(),
                    is_public: true,
                },
                CustomList {
                    name: "Private Vault".to_owned(),
                    is_public: false,
                },
            ]),
        };
        let encoded = settings_to_json(&original).expect("encode rune_json settings");
        let decoded = settings_from_json(&encoded).expect("decode rune_json settings");
        assert_eq!(decoded, original);
    }
}
