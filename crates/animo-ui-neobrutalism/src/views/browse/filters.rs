//! Browse filter constants & helpers (deduplicated country dropdown, status/source labels).

use animo_core::{AppAction, MediaFormat, MediaSeason, MediaStatus};
use neo_brutalism_rune::{Skin, ThemeContext};
use rune::El;

use crate::components::managed_dropdown;
use crate::shell::AppHostState;

pub(super) const ANIME_FORMATS: [MediaFormat; 7] = [
    MediaFormat::Tv,
    MediaFormat::TvShort,
    MediaFormat::Movie,
    MediaFormat::Special,
    MediaFormat::Ova,
    MediaFormat::Ona,
    MediaFormat::Music,
];
pub(super) const MANGA_FORMATS: [MediaFormat; 3] = [
    MediaFormat::Manga,
    MediaFormat::Novel,
    MediaFormat::OneShot,
];
pub(super) const COUNTRIES: [&str; 5] = ["Any Country", "JP", "KR", "CN", "TW"];
pub(super) const COUNTRY_CODES: [Option<&str>; 5] = [None, Some("JP"), Some("KR"), Some("CN"), Some("TW")];
pub(super) const YEAR_PRESETS: [i32; 10] = [2027, 2026, 2025, 2024, 2023, 2022, 2021, 2020, 2019, 2018];
pub(super) const SOURCE_KEYS: [&str; 7] = [
    "ORIGINAL",
    "MANGA",
    "LIGHT_NOVEL",
    "VISUAL_NOVEL",
    "VIDEO_GAME",
    "NOVEL",
    "WEB_MANGA",
];
pub(super) const SOURCE_LABELS: [&str; 8] = [
    "Any Source",
    "Original",
    "Manga",
    "Light Novel",
    "Visual Novel",
    "Video Game",
    "Novel",
    "Web Manga",
];
pub(super) const SEASONS: [MediaSeason; 4] = [
    MediaSeason::Winter,
    MediaSeason::Spring,
    MediaSeason::Summer,
    MediaSeason::Fall,
];

pub(super) fn source_label(raw: &str) -> &str {
    SOURCE_KEYS
        .iter()
        .position(|&k| k.eq_ignore_ascii_case(raw))
        .and_then(|i| SOURCE_LABELS.get(i + 1).copied())
        .unwrap_or(raw)
}
pub(super) const STATUSES: [MediaStatus; 5] = [
    MediaStatus::Releasing,
    MediaStatus::Finished,
    MediaStatus::NotYetReleased,
    MediaStatus::Hiatus,
    MediaStatus::Cancelled,
];

pub(super) fn status_filter_label(st: MediaStatus) -> &'static str {
    match st {
        MediaStatus::Releasing => "Airing / Ongoing",
        MediaStatus::Finished => "Finished",
        MediaStatus::NotYetReleased => "Upcoming",
        MediaStatus::Hiatus => "On Hiatus",
        MediaStatus::Cancelled => "Cancelled",
    }
}


/// Shared Country dropdown used in both the Anime `More Filters` drawer and Manga primary row.
pub(super) fn country_dropdown(
    s: &AppHostState,
    skin: &dyn Skin,
    ctx: ThemeContext,
    width_dp: f32,
) -> El {
    let c_idx = s
        .core
        .browse_filters
        .country
        .as_deref()
        .and_then(|code| COUNTRY_CODES.iter().position(|&x| x == Some(code)))
        .unwrap_or(0);
    managed_dropdown(
        s,
        skin,
        ctx,
        "browse-country-dd",
        None,
        &COUNTRIES,
        c_idx,
        Some(width_dp),
        |st, idx, tx| {
            let next = COUNTRY_CODES
                .get(idx)
                .copied()
                .flatten()
                .map(str::to_owned);
            st.dispatch_action(AppAction::SetBrowseCountry(next), tx);
        },
    )
}
