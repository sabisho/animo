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
    let without_in = if trimmed.len() >= 3 && trimmed[..3].eq_ignore_ascii_case("in ") {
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
            let ch = without_in[i..].chars().next().unwrap();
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

/// Inline style range inside a parsed [`SynopsisParagraph`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SynopsisSpan {
    pub start: usize,
    pub end: usize,
    pub bold: bool,
    pub italic: bool,
}

/// Single paragraph produced by [`parse_rich_synopsis`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SynopsisParagraph {
    pub text: String,
    pub spans: Vec<SynopsisSpan>,
}

fn decode_html_entity(entity: &str) -> Option<String> {
    match entity {
        "amp" => Some("&".to_owned()),
        "lt" => Some("<".to_owned()),
        "gt" => Some(">".to_owned()),
        "quot" => Some("\"".to_owned()),
        "apos" | "#39" | "#039" => Some("'".to_owned()),
        "nbsp" => Some(" ".to_owned()),
        "ndash" => Some("–".to_owned()),
        "mdash" => Some("—".to_owned()),
        "hellip" => Some("…".to_owned()),
        _ if let Some(hex) = entity.strip_prefix("#x").or_else(|| entity.strip_prefix("#X")) => {
            u32::from_str_radix(hex, 16)
                .ok()
                .and_then(char::from_u32)
                .map(|c| c.to_string())
        }
        _ if let Some(dec) = entity.strip_prefix('#') => dec
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string()),
        _ => None,
    }
}

/// Preprocesses AniList-flavored Markdown & layout HTML (`img420(...)`, `webm(...)`,
/// `youtube(...)`, `~!...!~`, `**bold**`, `__bold__`, headings, and rule lines) so
/// [`parse_rich_synopsis`] renders clean readable paragraphs with bold/italic spans.
pub fn parse_rich_review(raw: &str) -> Vec<SynopsisParagraph> {
    let mut cleaned = String::with_capacity(raw.len());
    for line in raw.lines() {
        let mut s = line.trim().to_owned();
        if s.is_empty() {
            cleaned.push('\n');
            cleaned.push('\n');
            continue;
        }
        if s.chars().count() >= 3
            && s.chars().all(|ch| {
                ch.is_whitespace()
                    || matches!(
                        ch,
                        '-' | '='
                            | '_'
                            | '~'
                            | '*'
                            | '·'
                            | '•'
                            | '★'
                            | '☆'
                            | '✦'
                            | '✧'
                            | '❖'
                            | '◆'
                            | '◇'
                            | '●'
                            | '○'
                            | '▪'
                            | '▫'
                            | '═'
                            | '─'
                            | '━'
                            | '┄'
                            | '┅'
                            | '┈'
                            | '┉'
                            | '–'
                            | '—'
                            | '―'
                    )
            })
        {
            continue;
        }
        // Also strip standalone HTML-wrapped divider lines like `<center>═══★═══</center>`.
        let stripped_tags = strip_inline_html_tags(&s);
        if stripped_tags.chars().count() >= 3
            && stripped_tags.chars().all(|ch| {
                ch.is_whitespace()
                    || matches!(
                        ch,
                        '-' | '='
                            | '_'
                            | '~'
                            | '*'
                            | '·'
                            | '•'
                            | '★'
                            | '☆'
                            | '✦'
                            | '✧'
                            | '❖'
                            | '◆'
                            | '◇'
                            | '●'
                            | '○'
                            | '▪'
                            | '▫'
                            | '═'
                            | '─'
                            | '━'
                            | '┄'
                            | '┅'
                            | '┈'
                            | '┉'
                            | '–'
                            | '—'
                            | '―'
                    )
            })
        {
            continue;
        }
        s = strip_anilist_embed_tokens(&s);
        s = s.replace("~!", "").replace("!~", "");
        let trimmed_start = s.trim_start_matches('#');
        if trimmed_start.len() < s.len() && trimmed_start.starts_with(' ') {
            s = format!("<b>{}</b>", trimmed_start.trim());
        }
        s = replace_delimited_pair(&s, "**", "<b>", "</b>");
        s = replace_delimited_pair(&s, "__", "<b>", "</b>");
        if s.trim().is_empty() {
            continue;
        }
        cleaned.push_str(&s);
        cleaned.push('\n');
    }
    parse_rich_synopsis(&cleaned)
}

fn strip_inline_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn strip_anilist_embed_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while !rest.is_empty() {
        let mut matched_len = None;
        for prefix in ["img", "webm", "youtube"] {
            if rest.len() >= prefix.len()
                && rest.is_char_boundary(prefix.len())
                && rest[..prefix.len()].eq_ignore_ascii_case(prefix)
            {
                let after_prefix = &rest[prefix.len()..];
                let after_digits =
                    after_prefix.trim_start_matches(|c: char| c.is_ascii_digit() || c == '%');
                if after_digits.starts_with('(')
                    && let Some(close) = after_digits.find(')')
                {
                    matched_len = Some(rest.len() - after_digits.len() + close + 1);
                    break;
                }
            }
        }
        if let Some(len) = matched_len {
            rest = &rest[len..];
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        } else {
            break;
        }
    }
    out
}

fn replace_delimited_pair(input: &str, delim: &str, open_tag: &str, close_tag: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    let mut open = false;
    while let Some(pos) = rest.find(delim) {
        out.push_str(&rest[..pos]);
        out.push_str(if open { close_tag } else { open_tag });
        open = !open;
        rest = &rest[pos + delim.len()..];
    }
    out.push_str(rest);
    if open {
        out.push_str(close_tag);
    }
    out
}

/// Parses AniList HTML/entity-formatted synopses (`<br>`, `<p>`, `<b>`, `<strong>`, `<i>`,
/// `<em>`, `&amp;`, `&#39;`, etc.) into clean paragraphs with bold/italic byte ranges.
/// Strips any unknown tags safely so raw HTML never leaks into the UI.
pub fn parse_rich_synopsis(raw: &str) -> Vec<SynopsisParagraph> {
    let mut paragraphs: Vec<SynopsisParagraph> = Vec::new();
    let mut cur_text = String::new();
    let mut cur_spans: Vec<SynopsisSpan> = Vec::new();
    let mut bold_depth: usize = 0;
    let mut italic_depth: usize = 0;
    let mut pending_break = false;

    let flush_para = |text: &mut String, spans: &mut Vec<SynopsisSpan>, out: &mut Vec<SynopsisParagraph>| {
        let trimmed_end = text.trim_end().len();
        text.truncate(trimmed_end);
        let leading = text.len() - text.trim_start().len();
        if leading > 0 {
            text.drain(..leading);
            for s in spans.iter_mut() {
                s.start = s.start.saturating_sub(leading);
                s.end = s.end.saturating_sub(leading);
            }
        }
        spans.retain(|s| {
            let max = text.len();
            s.start < max && s.end > s.start
        });
        for s in spans.iter_mut() {
            s.end = s.end.min(text.len());
        }
        if !text.is_empty() {
            out.push(SynopsisParagraph {
                text: std::mem::take(text),
                spans: std::mem::take(spans),
            });
        } else {
            text.clear();
            spans.clear();
        }
    };

    let push_str = |chunk: &str,
                    bold: bool,
                    italic: bool,
                    text: &mut String,
                    spans: &mut Vec<SynopsisSpan>| {
        if chunk.is_empty() {
            return;
        }
        let start = text.len();
        text.push_str(chunk);
        let end = text.len();
        if bold || italic {
            if let Some(last) = spans.last_mut()
                && last.end == start
                && last.bold == bold
                && last.italic == italic
            {
                last.end = end;
            } else {
                spans.push(SynopsisSpan {
                    start,
                    end,
                    bold,
                    italic,
                });
            }
        }
    };

    let bytes = raw.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch_slice = &raw[i..];
        if ch_slice.starts_with('<')
            && let Some(rel_end) = ch_slice.find('>')
        {
            let tag_inner = ch_slice[1..rel_end].trim();
            let lower = tag_inner
                .trim_end_matches('/')
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            match lower.as_str() {
                "br" => {
                    if pending_break {
                        flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
                        pending_break = false;
                    } else if !cur_text.trim().is_empty() {
                        pending_break = true;
                    }
                }
                "p" | "/p" | "div" | "/div" | "hr" | "h1" | "/h1" | "h2" | "/h2" | "h3" | "/h3"
                | "h4" | "/h4" | "h5" | "/h5" | "h6" | "/h6" | "center" | "/center" | "li"
                | "/li" => {
                    if lower == "li" {
                        push_str(
                            "• ",
                            bold_depth > 0,
                            italic_depth > 0,
                            &mut cur_text,
                            &mut cur_spans,
                        );
                    } else {
                        flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
                        pending_break = false;
                    }
                }
                "b" | "strong" => bold_depth += 1,
                "/b" | "/strong" => bold_depth = bold_depth.saturating_sub(1),
                "i" | "em" => italic_depth += 1,
                "/i" | "/em" => italic_depth = italic_depth.saturating_sub(1),
                _ => {}
            }
            i += rel_end + 1;
            continue;
        }
        if ch_slice.starts_with('&')
            && let Some(rel_semi) = ch_slice.find(';')
            && rel_semi <= 12
        {
            let entity = &ch_slice[1..rel_semi];
            if let Some(decoded) = decode_html_entity(entity) {
                if pending_break && !decoded.trim().is_empty() {
                    cur_text.push('\n');
                    pending_break = false;
                }
                push_str(
                    &decoded,
                    bold_depth > 0,
                    italic_depth > 0,
                    &mut cur_text,
                    &mut cur_spans,
                );
                i += rel_semi + 1;
                continue;
            }
        }
        let ch = ch_slice.chars().next().unwrap();
        if ch == '\r' {
            i += ch.len_utf8();
            continue;
        }
        if ch == '\n' {
            if pending_break {
                flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
                pending_break = false;
            } else if !cur_text.trim().is_empty() {
                pending_break = true;
            }
            i += ch.len_utf8();
            continue;
        }
        if pending_break && !ch.is_whitespace() {
            cur_text.push('\n');
            pending_break = false;
        }
        // Batch contiguous plain-text runs instead of pushing one char at a time.
        let run_start = i;
        i += ch.len_utf8();
        while i < bytes.len() {
            let b = bytes[i];
            if b == b'<' || b == b'&' || b == b'\r' || b == b'\n' {
                break;
            }
            if b < 0x80 {
                i += 1;
            } else {
                let next_ch = raw[i..].chars().next().unwrap();
                i += next_ch.len_utf8();
            }
        }
        push_str(
            &raw[run_start..i],
            bold_depth > 0,
            italic_depth > 0,
            &mut cur_text,
            &mut cur_spans,
        );
    }
    flush_para(&mut cur_text, &mut cur_spans, &mut paragraphs);
    paragraphs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_anime() -> Media {
        crate::fixtures::synthetic_media()
            .into_iter()
            .find(|m| m.id == 101)
            .expect("sample anime fixture")
    }

    fn sample_manga() -> Media {
        crate::fixtures::synthetic_media()
            .into_iter()
            .find(|m| m.id == 202)
            .expect("sample manga fixture")
    }

    #[test]
    fn format_card_meta_matches_finalized_rules() {
        let anime = sample_anime();
        assert_eq!(format_card_meta(&anime, true), "TV · Ep 9 in 1d 4h");

        let mut airing_no_cd = sample_anime();
        airing_no_cd.next_airing = None;
        assert_eq!(format_card_meta(&airing_no_cd, true), "TV · Airing · 2026");

        let mut movie = sample_anime();
        movie.format = MediaFormat::Movie;
        movie.status = MediaStatus::Finished;
        movie.next_airing = None;
        movie.duration = Some(112);
        movie.season_year = Some(2025);
        assert_eq!(format_card_meta(&movie, true), "Movie · 112 min · 2025");
        assert_eq!(format_card_meta(&movie, false), "Movie · Released 2025");

        let mut ova = movie.clone();
        ova.format = MediaFormat::Ova;
        ova.season_year = Some(2026);
        assert_eq!(format_card_meta(&ova, true), "OVA · Finished 2026");

        let mut upcoming = airing_no_cd.clone();
        upcoming.format = MediaFormat::Ona;
        upcoming.status = MediaStatus::NotYetReleased;
        upcoming.season = Some(MediaSeason::Summer);
        assert_eq!(format_card_meta(&upcoming, false), "ONA · Summer 2026");
        upcoming.season = None;
        assert_eq!(format_card_meta(&upcoming, false), "ONA · Upcoming");

        let mut hiatus = airing_no_cd.clone();
        hiatus.status = MediaStatus::Hiatus;
        assert_eq!(format_card_meta(&hiatus, true), "TV · On hiatus");

        let mut cancelled = airing_no_cd;
        cancelled.status = MediaStatus::Cancelled;
        cancelled.season_year = Some(2025);
        assert_eq!(format_card_meta(&cancelled, true), "TV · Cancelled 2025");

        let manga = sample_manga();
        assert_eq!(format_card_meta(&manga, true), "Manga · 6 vol · 2022");

        let mut ongoing_manga = manga.clone();
        ongoing_manga.status = MediaStatus::Releasing;
        ongoing_manga.season_year = Some(2021);
        assert_eq!(
            format_card_meta(&ongoing_manga, true),
            "Manga · Ongoing 2021"
        );

        let mut hiatus_novel = manga.clone();
        hiatus_novel.format = MediaFormat::Novel;
        hiatus_novel.status = MediaStatus::Hiatus;
        hiatus_novel.volumes = Some(4);
        assert_eq!(
            format_card_meta(&hiatus_novel, true),
            "Novel · On hiatus · 4 vol"
        );
        hiatus_novel.volumes = None;
        assert_eq!(format_card_meta(&hiatus_novel, true), "Novel · On hiatus");

        let mut one_shot = manga;
        one_shot.format = MediaFormat::OneShot;
        one_shot.season_year = Some(2025);
        assert_eq!(format_card_meta(&one_shot, false), "One-shot · 2025");
    }

    #[test]
    fn format_score_supports_all_five_formats() {
        assert_eq!(format_score(0, ScoreFormat::Point100), "—");
        assert_eq!(format_score(84, ScoreFormat::Point100), "84");
        assert_eq!(format_score(84, ScoreFormat::Point10Decimal), "8.4");
        assert_eq!(format_score(84, ScoreFormat::Point10), "8");
        assert_eq!(format_score(84, ScoreFormat::Point5), "★★★★");
        assert_eq!(format_score(80, ScoreFormat::Point3), "GOOD");
        assert_eq!(format_score(60, ScoreFormat::Point3), "AVG");
        assert_eq!(format_score(30, ScoreFormat::Point3), "POOR");
    }

    #[test]
    fn matches_media_query_checks_all_fields() {
        let anime = sample_anime();
        assert!(matches_media_query(&anime, "", TitleLang::English));
        assert!(matches_media_query(&anime, "orbital", TitleLang::English));
        assert!(matches_media_query(&anime, "kidou", TitleLang::English));
        assert!(matches_media_query(&anime, "軌道", TitleLang::English));
        assert!(matches_media_query(&anime, "kumo", TitleLang::English));
        assert!(matches_media_query(&anime, "sci-fi", TitleLang::English));
        assert!(matches_media_query(&anime, "space", TitleLang::English));
        assert!(!matches_media_query(&anime, "mecha", TitleLang::English));
    }

    #[test]
    fn normalize_auto_entry_and_default_private_behave_consistently() {
        let today = SimpleDate::new(2026, 12, 26);
        let settings = Settings {
            default_private: true,
            auto_start_date: true,
            auto_complete: true,
            ..Settings::default()
        };

        let mut entry = create_entry_with_defaults(ListStatus::Current, 0, &settings, today, 100);
        assert!(entry.private);
        assert!(entry.started_at.is_none());

        entry.progress = 1;
        assert!(!normalize_auto_entry(
            &mut entry,
            Some(12),
            &settings,
            today,
            101
        ));
        assert_eq!(entry.started_at, Some(today));
        assert_eq!(entry.updated_at, 101);

        entry.progress = 12;
        assert!(normalize_auto_entry(
            &mut entry,
            Some(12),
            &settings,
            today,
            102
        ));
        assert_eq!(entry.status, ListStatus::Completed);
        assert_eq!(entry.completed_at, Some(today));

        let mut manual =
            create_entry_with_defaults(ListStatus::Completed, 3, &settings, today, 200);
        assert!(!normalize_auto_entry(
            &mut manual,
            Some(12),
            &settings,
            today,
            201
        ));
        assert_eq!(manual.progress, 12);
        assert_eq!(manual.completed_at, Some(today));
    }

    #[test]
    fn unit_label_and_total_of_match_media_type() {
        let anime = sample_anime();
        let manga = sample_manga();
        assert_eq!(unit_label(anime.media_type), "EP");
        assert_eq!(total_of(&anime), Some(12));
        assert_eq!(unit_label(manga.media_type), "CH");
        assert_eq!(total_of(&manga), Some(48));
    }

    #[test]
    fn status_text_handles_all_entries_without_leaking_enums() {
        assert_eq!(status_text(ListStatus::All, MediaType::Anime), "All Entries");
        assert_eq!(status_text(ListStatus::All, MediaType::Manga), "All Entries");
        assert_eq!(
            status_text(ListStatus::Current, MediaType::Anime),
            "Watching"
        );
        assert_eq!(
            status_text(ListStatus::Current, MediaType::Manga),
            "Reading"
        );
        assert_eq!(
            status_text(ListStatus::Planning, MediaType::Anime),
            "Plan to Watch"
        );
        assert_eq!(
            status_text(ListStatus::Planning, MediaType::Manga),
            "Plan to Read"
        );
        assert_eq!(
            status_text(ListStatus::Repeating, MediaType::Anime),
            "Rewatching"
        );
        assert_eq!(
            status_text(ListStatus::Repeating, MediaType::Manga),
            "Rereading"
        );
    }

    #[test]
    fn secondary_titles_cycle_positions_across_all_three_languages() {
        let mut media = crate::fixtures::synthetic_media()[0].clone();
        media.title.english = Some("Orbital Drift".to_owned());
        media.title.romaji = "Kidou no Nagare".to_owned();
        media.title.native = "軌道の流れ".to_owned();

        assert_eq!(preferred_title(&media, TitleLang::English), "Orbital Drift");
        assert_eq!(
            secondary_titles(&media, TitleLang::English),
            vec!["Kidou no Nagare", "軌道の流れ"]
        );

        assert_eq!(preferred_title(&media, TitleLang::Romaji), "Kidou no Nagare");
        assert_eq!(
            secondary_titles(&media, TitleLang::Romaji),
            vec!["Orbital Drift", "軌道の流れ"]
        );

        assert_eq!(preferred_title(&media, TitleLang::Native), "軌道の流れ");
        assert_eq!(
            secondary_titles(&media, TitleLang::Native),
            vec!["Orbital Drift", "Kidou no Nagare"]
        );

        // Deduplicates when English equals Romaji.
        media.title.english = Some("ONE PIECE".to_owned());
        media.title.romaji = "ONE PIECE".to_owned();
        media.title.native = "ワンピース".to_owned();
        assert_eq!(secondary_titles(&media, TitleLang::English), vec!["ワンピース"]);
        assert_eq!(secondary_titles(&media, TitleLang::Native), vec!["ONE PIECE"]);
    }

    #[test]
    fn format_compact_count_formats_counts_without_rank_prefix() {
        assert_eq!(format_compact_count(-5), "0");
        assert_eq!(format_compact_count(14), "14");
        assert_eq!(format_compact_count(842), "842");
        assert_eq!(format_compact_count(1_250), "1.2k");
        assert_eq!(format_compact_count(41_200), "41.2k");
        assert_eq!(format_compact_count(120_450), "120k");
        assert_eq!(format_compact_count(1_300_000), "1.3M");
    }

    #[test]
    fn parse_rich_review_strips_html_embeds_dividers_and_keeps_bold() {
        let raw = "<center><a>Considerations</a></center>\n===★===\n═══★═══\n<center>━━━✦━━━</center>\n<b>Great</b> show!\nimg420(https://media1.tenor.com/m/abc.gif)\n**Must watch** ~!secret!~";
        let paras = parse_rich_review(raw);
        let joined = paras
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!joined.contains("<center>"));
        assert!(!joined.contains("<a>"));
        assert!(!joined.contains("img420("));
        assert!(!joined.contains("tenor.com"));
        assert!(!joined.contains("~!"));
        assert!(!joined.contains('═'));
        assert!(!joined.contains('━'));
        assert!(!joined.contains('★'));
        assert!(joined.contains("Considerations"));
        assert!(joined.contains("Great show!"));
        assert!(joined.contains("Must watch"));
    }

    #[test]
    fn parse_rich_synopsis_strips_br_decodes_entities_and_keeps_bold_italic() {
        let raw = "Hello <b>world</b> &amp; <i>friends</i>!<br><br>(Source: &#39;Crunchyroll&#39;)";
        let paras = parse_rich_synopsis(raw);
        assert_eq!(paras.len(), 2);
        assert_eq!(paras[0].text, "Hello world & friends!");
        assert!(paras[0].spans.iter().any(|s| s.bold && &paras[0].text[s.start..s.end] == "world"));
        assert!(paras[0].spans.iter().any(|s| s.italic && &paras[0].text[s.start..s.end] == "friends"));
        assert_eq!(paras[1].text, "(Source: 'Crunchyroll')");
    }
}
