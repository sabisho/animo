//! Pure, design-system-agnostic domain helpers shared by every UI skin.

use crate::model::{
    ListStatus, Media, MediaFormat, MediaListEntry, MediaSeason, MediaStatus, MediaType,
    ScoreFormat, Settings, SimpleDate, TitleLang,
};

/// Returns the user's preferred title (`English` → `Romaji` fallback, `Romaji`, or `Native`).
pub fn preferred_title(media: &Media, lang: TitleLang) -> &str {
    match lang {
        TitleLang::English => media
            .title
            .english
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(&media.title.romaji),
        TitleLang::Romaji => {
            if media.title.romaji.is_empty() {
                media
                    .title
                    .english
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&media.title.native)
            } else {
                &media.title.romaji
            }
        }
        TitleLang::Native => {
            if media.title.native.is_empty() {
                &media.title.romaji
            } else {
                &media.title.native
            }
        }
    }
}

/// Returns the alternate titles to display beneath [`preferred_title`], cycling cleanly based on
/// `lang` so all three forms (`English`, `Romaji`, `Native`) trade places with zero duplicates:
/// - `English`: `[Romaji, Native]`
/// - `Romaji`: `[English, Native]`
/// - `Native`: `[English, Romaji]`
pub fn secondary_titles(media: &Media, lang: TitleLang) -> Vec<&str> {
    let primary = preferred_title(media, lang).trim();
    let en = media
        .title
        .english
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let ro = Some(media.title.romaji.trim()).filter(|s| !s.is_empty());
    let na = Some(media.title.native.trim()).filter(|s| !s.is_empty());
    let ordered: [Option<&str>; 3] = match lang {
        TitleLang::English => [ro, na, en],
        TitleLang::Romaji => [en, na, ro],
        TitleLang::Native => [en, ro, na],
    };
    let mut out: Vec<&str> = Vec::new();
    for cand in ordered.into_iter().flatten() {
        if cand.eq_ignore_ascii_case(primary) {
            continue;
        }
        if out.iter().any(|existing| existing.eq_ignore_ascii_case(cand)) {
            continue;
        }
        out.push(cand);
    }
    out
}

/// Progress unit label (`"EP"` for anime, `"CH"` for manga).
#[inline]
pub fn unit_label(media_type: MediaType) -> &'static str {
    match media_type {
        MediaType::Anime => "EP",
        MediaType::Manga => "CH",
    }
}

/// Total episode count (anime) or chapter count (manga), if known.
#[inline]
pub fn total_of(media: &Media) -> Option<i32> {
    match media.media_type {
        MediaType::Anime => media.episodes,
        MediaType::Manga => media.chapters,
    }
}

/// Human-readable media format label (never raw GraphQL enums).
pub fn format_label_readable(format: MediaFormat) -> &'static str {
    match format {
        MediaFormat::Tv => "TV",
        MediaFormat::TvShort => "Short",
        MediaFormat::Movie => "Movie",
        MediaFormat::Special => "Special",
        MediaFormat::Ova => "OVA",
        MediaFormat::Ona => "ONA",
        MediaFormat::Music => "Music",
        MediaFormat::Manga => "Manga",
        MediaFormat::Novel => "Novel",
        MediaFormat::OneShot => "One-shot",
    }
}

/// Title-cases an airing season (`SUMMER` → `"Summer"`).
pub fn title_case_season(season: MediaSeason) -> &'static str {
    match season {
        MediaSeason::Winter => "Winter",
        MediaSeason::Spring => "Spring",
        MediaSeason::Summer => "Summer",
        MediaSeason::Fall => "Fall",
    }
}

/// Zero-allocation case-insensitive substring check.
/// Expects `needle_lower` to already be lowercased (fast ASCII byte scan with Unicode fallback).
#[inline]
pub fn contains_ignore_case(haystack: &str, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    let hb = haystack.as_bytes();
    let nb = needle_lower.as_bytes();
    if haystack.is_ascii() && needle_lower.is_ascii() {
        if nb.len() > hb.len() {
            return false;
        }
        return hb
            .windows(nb.len())
            .any(|w| w.iter().zip(nb).all(|(&a, &b)| a.to_ascii_lowercase() == b));
    }
    haystack.to_lowercase().contains(needle_lower)
}

/// Zero-allocation case-insensitive ordering comparison for sorting titles.
#[inline]
pub fn cmp_ignore_case(a: &str, b: &str) -> std::cmp::Ordering {
    if a.is_ascii() && b.is_ascii() {
        let mut ia = a.bytes().map(|c| c.to_ascii_lowercase());
        let mut ib = b.bytes().map(|c| c.to_ascii_lowercase());
        loop {
            match (ia.next(), ib.next()) {
                (Some(x), Some(y)) => match x.cmp(&y) {
                    std::cmp::Ordering::Equal => continue,
                    ord => return ord,
                },
                (None, Some(_)) => return std::cmp::Ordering::Less,
                (Some(_), None) => return std::cmp::Ordering::Greater,
                (None, None) => return std::cmp::Ordering::Equal,
            }
        }
    }
    let mut ia = a.chars().flat_map(char::to_lowercase);
    let mut ib = b.chars().flat_map(char::to_lowercase);
    loop {
        match (ia.next(), ib.next()) {
            (Some(x), Some(y)) => match x.cmp(&y) {
                std::cmp::Ordering::Equal => continue,
                ord => return ord,
            },
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (None, None) => return std::cmp::Ordering::Equal,
        }
    }
}

/// Normalizes airing countdown text to `"Ep 9 in 1d 4h"` (lowercase units, no leading zeros).
pub fn format_airing_readable(episode: i32, raw_label: &str) -> String {
    let trimmed = raw_label.trim();
    let without_in = if trimmed
        .get(..3)
        .is_some_and(|p| p.eq_ignore_ascii_case("in "))
    {
        &trimmed[3..]
    } else {
        trimmed
    };
    let mut out = String::with_capacity(without_in.len() + 16);
    use std::fmt::Write;
    let _ = write!(&mut out, "Ep {episode} in ");
    let bytes = without_in.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let num_bytes = &bytes[start..i];
            let is_unit_token = i < bytes.len()
                && matches!(bytes[i].to_ascii_lowercase(), b'd' | b'h' | b'm' | b's');
            if is_unit_token {
                let first_nz = num_bytes.iter().position(|&b| b != b'0');
                match first_nz {
                    Some(pos) => out.push_str(std::str::from_utf8(&num_bytes[pos..]).unwrap_or("0")),
                    None => out.push('0'),
                }
            } else {
                out.push_str(std::str::from_utf8(num_bytes).unwrap_or(""));
            }
        } else {
            let Some(ch) = without_in[i..].chars().next() else {
                break;
            };
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            i += ch.len_utf8();
        }
    }
    out
}

/// Single plain-text context-aware metadata line rendered for a media card.
pub fn format_card_meta(media: &Media, has_entry: bool) -> String {
    let fmt = format_label_readable(media.format);
    if let Some(airing) = &media.next_airing {
        return format!(
            "{fmt} · {}",
            format_airing_readable(airing.episode, &airing.label)
        );
    }

    match media.media_type {
        MediaType::Anime => {
            if media.format == MediaFormat::Movie {
                if media.status == MediaStatus::NotYetReleased {
                    return match (media.season, media.season_year) {
                        (Some(season), Some(year)) => {
                            format!("{fmt} · {} {year}", title_case_season(season))
                        }
                        _ => format!("{fmt} · Upcoming"),
                    };
                }
                return match (has_entry, media.duration, media.season_year) {
                    (true, Some(dur), Some(year)) => format!("{fmt} · {dur} min · {year}"),
                    (_, _, Some(year)) => format!("{fmt} · Released {year}"),
                    _ => format!("{fmt} · Released"),
                };
            }
            match media.status {
                MediaStatus::Releasing => match media.season_year {
                    Some(year) => format!("{fmt} · Airing · {year}"),
                    None => format!("{fmt} · Airing"),
                },
                MediaStatus::NotYetReleased => match (media.season, media.season_year) {
                    (Some(season), Some(year)) => {
                        format!("{fmt} · {} {year}", title_case_season(season))
                    }
                    _ => format!("{fmt} · Upcoming"),
                },
                MediaStatus::Cancelled => match media.season_year {
                    Some(year) => format!("{fmt} · Cancelled {year}"),
                    None => format!("{fmt} · Cancelled"),
                },
                MediaStatus::Hiatus => format!("{fmt} · On hiatus"),
                MediaStatus::Finished => match media.season_year {
                    Some(year) => format!("{fmt} · Finished {year}"),
                    None => format!("{fmt} · Finished"),
                },
            }
        }
        MediaType::Manga => {
            if media.format == MediaFormat::OneShot {
                return match media.season_year {
                    Some(year) => format!("{fmt} · {year}"),
                    None => fmt.to_owned(),
                };
            }
            match media.status {
                MediaStatus::NotYetReleased => match media.season_year {
                    Some(year) => format!("{fmt} · Upcoming {year}"),
                    None => format!("{fmt} · Upcoming"),
                },
                MediaStatus::Hiatus => match media.volumes {
                    Some(vols) => format!("{fmt} · On hiatus · {vols} vol"),
                    None => format!("{fmt} · On hiatus"),
                },
                MediaStatus::Cancelled => match media.season_year {
                    Some(year) => format!("{fmt} · Cancelled {year}"),
                    None => format!("{fmt} · Cancelled"),
                },
                MediaStatus::Releasing => match media.season_year {
                    Some(year) => format!("{fmt} · Ongoing {year}"),
                    None => format!("{fmt} · Ongoing"),
                },
                MediaStatus::Finished => match (media.volumes, media.season_year) {
                    (Some(vols), Some(year)) => format!("{fmt} · {vols} vol · {year}"),
                    (Some(vols), None) => format!("{fmt} · {vols} vol"),
                    (None, Some(year)) => format!("{fmt} · Finished {year}"),
                    (None, None) => format!("{fmt} · Finished"),
                },
            }
        }
    }
}

/// Formats an AniList count (e.g., `Media.popularity`, which is a user count — never a rank)
/// compactly (`842`, `41.2k`, `1.3M`).
pub fn format_compact_count(count: i32) -> String {
    let n = count.max(0);
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        let k = n as f64 / 1_000.0;
        if k >= 100.0 {
            format!("{:.0}k", k)
        } else {
            format!("{:.1}k", k)
        }
    } else {
        n.to_string()
    }
}

/// Formats a normalized `0..=100` score according to the user's configured [`ScoreFormat`].
pub fn format_score(score_0_100: i32, format: ScoreFormat) -> String {
    if score_0_100 <= 0 {
        return "—".to_owned();
    }
    let clamped = score_0_100.clamp(1, 100);
    match format {
        ScoreFormat::Point100 => clamped.to_string(),
        ScoreFormat::Point10Decimal => format!("{:.1}", clamped as f32 / 10.0),
        ScoreFormat::Point10 => ((clamped as f32 / 10.0).round() as i32).max(1).to_string(),
        ScoreFormat::Point5 => {
            let stars = ((clamped as f32 / 20.0).round() as usize).clamp(1, 5);
            "★".repeat(stars)
        }
        ScoreFormat::Point3 => {
            if clamped >= 75 {
                "GOOD".to_owned()
            } else if clamped >= 50 {
                "AVG".to_owned()
            } else {
                "POOR".to_owned()
            }
        }
    }
}

/// Unified client-side search predicate matching preferred title, Romaji, Native, studio, genres,
/// and tags.
#[inline]
pub fn matches_media_query(media: &Media, raw_query: &str, lang: TitleLang) -> bool {
    let trimmed = raw_query.trim();
    if trimmed.is_empty() {
        return true;
    }
    if trimmed.is_ascii() {
        let q = trimmed.to_ascii_lowercase();
        matches_media_query_prelower(media, trimmed, &q, lang)
    } else {
        let q = trimmed.to_lowercase();
        matches_media_query_prelower(media, trimmed, &q, lang)
    }
}

/// Fast path of [`matches_media_query`] taking a pre-lowercased query so callers filtering a
/// whole collection allocate the lowercase query string only once.
#[inline]
pub fn matches_media_query_prelower(
    media: &Media,
    trimmed_query: &str,
    query_lower: &str,
    lang: TitleLang,
) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    contains_ignore_case(preferred_title(media, lang), query_lower)
        || contains_ignore_case(&media.title.romaji, query_lower)
        || media.title.native.contains(trimmed_query)
        || contains_ignore_case(&media.studio, query_lower)
        || media
            .genres
            .iter()
            .any(|g| contains_ignore_case(g, query_lower))
        || media
            .tags
            .iter()
            .any(|t| contains_ignore_case(&t.name, query_lower))
}

/// Applies `auto_start_date`, `auto_complete`, completion-date backfill, progress clamping, and
/// `updated_at` stamping. Returns `true` if the entry auto-transitioned to `Completed`.
pub fn normalize_auto_entry(
    entry: &mut MediaListEntry,
    max: Option<i32>,
    settings: &Settings,
    today: SimpleDate,
    now_unix: i64,
) -> bool {
    let mut auto_completed = false;
    if settings.auto_start_date && entry.progress > 0 && entry.started_at.is_none() {
        entry.started_at = Some(today);
    }
    if settings.auto_complete
        && let Some(limit) = max
        && limit > 0
        && entry.progress >= limit
        && entry.status != ListStatus::Completed
    {
        entry.status = ListStatus::Completed;
        if entry.completed_at.is_none() {
            entry.completed_at = Some(today);
        }
        auto_completed = true;
    }
    if entry.status == ListStatus::Completed {
        if entry.completed_at.is_none() {
            entry.completed_at = Some(today);
        }
        if let Some(limit) = max
            && limit > 0
            && entry.progress < limit
        {
            entry.progress = limit;
        }
    }
    entry.updated_at = now_unix;
    auto_completed
}

/// Creates a new list entry honoring `settings.default_private` on every entry-creation path.
pub fn create_entry_with_defaults(
    status: ListStatus,
    progress: i32,
    settings: &Settings,
    today: SimpleDate,
    now_unix: i64,
) -> MediaListEntry {
    let started_at = if settings.auto_start_date && progress > 0 {
        Some(today)
    } else {
        None
    };
    MediaListEntry {
        id: None,
        status,
        progress: progress.max(0),
        progress_volumes: 0,
        score: 0,
        repeat: 0,
        private: settings.default_private,
        started_at,
        completed_at: None,
        updated_at: now_unix,
        notes: String::new(),
    }
}

/// Readable status label for UI controls and empty states (never leaks raw GraphQL enums).
pub fn status_text(status: ListStatus, media_type: MediaType) -> &'static str {
    let is_anime = media_type == MediaType::Anime;
    match status {
        ListStatus::All => "All Entries",
        ListStatus::Current => {
            if is_anime {
                "Watching"
            } else {
                "Reading"
            }
        }
        ListStatus::Planning => {
            if is_anime {
                "Plan to Watch"
            } else {
                "Plan to Read"
            }
        }
        ListStatus::Completed => "Completed",
        ListStatus::Paused => "Paused",
        ListStatus::Dropped => "Dropped",
        ListStatus::Repeating => {
            if is_anime {
                "Rewatching"
            } else {
                "Rereading"
            }
        }
    }
}


mod rich_text;
pub use rich_text::{
    SynopsisParagraph, SynopsisSpan, is_forbidden_display_char, parse_rich_review,
    parse_rich_synopsis, sanitize_display_text,
};

/// Formats an optional [`SimpleDate`] as `YYYY-MM-DD`, or `"—"` when absent.
pub fn format_simple_date_opt(d: Option<SimpleDate>) -> String {
    match d {
        Some(dt) => format!("{:04}-{:02}-{:02}", dt.year, dt.month, dt.day),
        None => "—".to_owned(),
    }
}

/// Formats an optional birthday [`SimpleDate`], omitting the year when AniList returns `0`.
pub fn format_birthday_opt(b: Option<SimpleDate>) -> String {
    match b {
        Some(d) if d.year > 0 => format!("{:04}-{:02}-{:02}", d.year, d.month, d.day),
        Some(d) => format!("{:02}-{:02}", d.month, d.day),
        None => "—".to_owned(),
    }
}

#[cfg(test)]
mod tests;
