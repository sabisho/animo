//! Synthetic fixture dataset covering every finalized card-meta and filter edge case.
//!
//! Mirrors the variety in `DESIGN_BLUEPRINT.md` and `design/animo-mockup.html` so all screens
//! can be exercised offline when signed out or during snapshot verification.

use crate::model::{
    CastPairing, Character, CustomList, FeedItem, FeedKind, ListStatus, Media, MediaFormat,
    MediaListEntry, MediaRelation, MediaSeason, MediaStats, MediaStatus, MediaTag, MediaTitle,
    MediaType, NextAiring, ReviewItem, ScheduleSlot, ScoreBucket, SimpleDate, Staff, StaffCredit,
    Studio, WeekdayKey,
};

fn entry(
    status: ListStatus,
    progress: i32,
    progress_volumes: i32,
    score: i32,
    updated_at: i64,
) -> MediaListEntry {
    MediaListEntry {
        id: None,
        status,
        progress,
        progress_volumes,
        score,
        repeat: 0,
        private: false,
        started_at: Some(SimpleDate::new(2026, 10, 4)),
        completed_at: (status == ListStatus::Completed).then_some(SimpleDate::new(2026, 12, 1)),
        updated_at,
        notes: String::new(),
    }
}

/// Returns the initial synthetic anime & manga catalog.
pub fn synthetic_media() -> Vec<Media> {
    vec![
        Media {
            id: 101,
            media_type: MediaType::Anime,
            format: MediaFormat::Tv,
            status: MediaStatus::Releasing,
            season: Some(MediaSeason::Fall),
            season_year: Some(2026),
            episodes: Some(12),
            chapters: None,
            volumes: None,
            duration: Some(24),
            average_score: 88,
            popularity: 185_000,
            favourites: 41200,
            trending: 98,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: true,
            is_favourite: true,
            synopsis: "A salvage courier aboard a decaying relay station intercepts an unlogged distress beacon transmitting in her own voice from the outer belt.".to_owned(),
            title: MediaTitle {
                english: Some("Orbital Drift".to_owned()),
                romaji: "Kidou no Nagare".to_owned(),
                native: "軌道の流れ".to_owned(),
            },
            studio: "Studio Kumo".to_owned(),
            poster_code: "OD-09".to_owned(),
            cover_url: None,
            poster_accent_idx: 1,
            genres: vec!["Sci-Fi".to_owned(), "Drama".to_owned(), "Mystery".to_owned()],
            tags: vec![
                MediaTag { name: "Space".to_owned(), is_spoiler: false },
                MediaTag { name: "Time Loop".to_owned(), is_spoiler: true },
            ],
            next_airing: Some(NextAiring {
                episode: 9,
                label: "IN 1D 04H".to_owned(),
            }),
            list_entry: Some(entry(ListStatus::Current, 8, 0, 90, 1_766_700_500)),
        },
        Media {
            id: 102,
            media_type: MediaType::Anime,
            format: MediaFormat::Tv,
            status: MediaStatus::Releasing,
            season: Some(MediaSeason::Fall),
            season_year: Some(2026),
            episodes: Some(24),
            chapters: None,
            volumes: None,
            duration: Some(24),
            average_score: 84,
            popularity: 112_000,
            favourites: 22900,
            trending: 87,
            country: "JP".to_owned(),
            source: "MANGA".to_owned(),
            is_licensed: true,
            is_favourite: false,
            synopsis: "Two rival clockmakers are forced to rebuild a flooded city's tide bell before the winter solstice kingtide erases the lower ward.".to_owned(),
            title: MediaTitle {
                english: Some("Bellwether Meridian".to_owned()),
                romaji: "Kanejirushi no Shigosen".to_owned(),
                native: "鐘標の子午線".to_owned(),
            },
            studio: "Atelier Sora".to_owned(),
            poster_code: "BM-24".to_owned(),
            cover_url: None,
            poster_accent_idx: 0,
            genres: vec!["Fantasy".to_owned(), "Adventure".to_owned()],
            tags: vec![MediaTag { name: "Urban Fantasy".to_owned(), is_spoiler: false }],
            next_airing: Some(NextAiring {
                episode: 14,
                label: "IN 3D 08H".to_owned(),
            }),
            list_entry: Some(entry(ListStatus::Current, 13, 0, 82, 1_766_700_400)),
        },
        Media {
            id: 103,
            media_type: MediaType::Anime,
            format: MediaFormat::Movie,
            status: MediaStatus::Finished,
            season: Some(MediaSeason::Spring),
            season_year: Some(2025),
            episodes: Some(1),
            chapters: None,
            volumes: None,
            duration: Some(112),
            average_score: 91,
            popularity: 148_000,
            favourites: 38400,
            trending: 64,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: true,
            is_favourite: true,
            synopsis: "On the final night before a coastal rail line closes permanently, a retiring conductor delivers seven decades of forgotten lost-property letters.".to_owned(),
            title: MediaTitle {
                english: Some("Last Platform North".to_owned()),
                romaji: "Kita no Shuuchaku".to_owned(),
                native: "北の終着".to_owned(),
            },
            studio: "Gekko Works".to_owned(),
            poster_code: "LP-01".to_owned(),
            cover_url: None,
            poster_accent_idx: 2,
            genres: vec!["Slice of Life".to_owned(), "Drama".to_owned()],
            tags: vec![MediaTag { name: "Trains".to_owned(), is_spoiler: false }],
            next_airing: None,
            list_entry: Some(entry(ListStatus::Planning, 0, 0, 0, 1_766_700_300)),
        },
        Media {
            id: 104,
            media_type: MediaType::Anime,
            format: MediaFormat::Movie,
            status: MediaStatus::Finished,
            season: Some(MediaSeason::Summer),
            season_year: Some(2025),
            episodes: Some(1),
            chapters: None,
            volumes: None,
            duration: Some(98),
            average_score: 79,
            popularity: 38_000,
            favourites: 9200,
            trending: 51,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: false,
            is_favourite: false,
            synopsis: "An amateur cartographer maps an abandoned glasshouse island rumored to shift its coastline after every summer typhoon.".to_owned(),
            title: MediaTitle {
                english: Some("Glasshouse Cartography".to_owned()),
                romaji: "Buidoro Chizu".to_owned(),
                native: "硝子地図".to_owned(),
            },
            studio: "Kaze Film".to_owned(),
            poster_code: "GC-98".to_owned(),
            cover_url: None,
            poster_accent_idx: 1,
            genres: vec!["Adventure".to_owned(), "Mystery".to_owned()],
            tags: vec![],
            next_airing: None,
            list_entry: None,
        },
        Media {
            id: 105,
            media_type: MediaType::Anime,
            format: MediaFormat::Ova,
            status: MediaStatus::Finished,
            season: Some(MediaSeason::Winter),
            season_year: Some(2026),
            episodes: Some(4),
            chapters: None,
            volumes: None,
            duration: Some(32),
            average_score: 86,
            popularity: 64_000,
            favourites: 14700,
            trending: 56,
            country: "JP".to_owned(),
            source: "LIGHT_NOVEL".to_owned(),
            is_licensed: true,
            is_favourite: false,
            synopsis: "Four self-contained winter vignettes following a mountain weather observer who records radio dramas for distant lighthouse crews.".to_owned(),
            title: MediaTitle {
                english: Some("Static Over Timberline".to_owned()),
                romaji: "Shinrin Genkai no Zatsuon".to_owned(),
                native: "森林限界の雑音".to_owned(),
            },
            studio: "Studio Kumo".to_owned(),
            poster_code: "ST-04".to_owned(),
            cover_url: None,
            poster_accent_idx: 3,
            genres: vec!["Slice of Life".to_owned(), "Music".to_owned()],
            tags: vec![],
            next_airing: None,
            list_entry: Some(entry(ListStatus::Completed, 4, 0, 88, 1_766_600_000)),
        },
        Media {
            id: 106,
            media_type: MediaType::Anime,
            format: MediaFormat::Ona,
            status: MediaStatus::NotYetReleased,
            season: Some(MediaSeason::Summer),
            season_year: Some(2026),
            episodes: Some(10),
            chapters: None,
            volumes: None,
            duration: Some(25),
            average_score: 0,
            popularity: 79_000,
            favourites: 11200,
            trending: 92,
            country: "KR".to_owned(),
            source: "VIDEO_GAME".to_owned(),
            is_licensed: true,
            is_favourite: false,
            synopsis: "An underground synth crew hijacks rooftop LED billboards across Seoul to broadcast clues pointing to a missing archive server.".to_owned(),
            title: MediaTitle {
                english: Some("Neon Signal Zero".to_owned()),
                romaji: "Neon Shingou Zero".to_owned(),
                native: "네온 시그널 제로".to_owned(),
            },
            studio: "Han River Studio".to_owned(),
            poster_code: "NS-10".to_owned(),
            cover_url: None,
            poster_accent_idx: 2,
            genres: vec!["Action".to_owned(), "Sci-Fi".to_owned(), "Music".to_owned()],
            tags: vec![MediaTag { name: "Cyberpunk".to_owned(), is_spoiler: false }],
            next_airing: None,
            list_entry: None,
        },
        Media {
            id: 107,
            media_type: MediaType::Anime,
            format: MediaFormat::Tv,
            status: MediaStatus::Hiatus,
            season: Some(MediaSeason::Spring),
            season_year: Some(2025),
            episodes: Some(12),
            chapters: None,
            volumes: None,
            duration: Some(24),
            average_score: 76,
            popularity: 24_000,
            favourites: 6800,
            trending: 28,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: true,
            is_favourite: false,
            synopsis: "A municipal archivist discovers that redacted census records are rewriting living citizens' memories one street block at a time.".to_owned(),
            title: MediaTitle {
                english: Some("Redacted District".to_owned()),
                romaji: "Kuro-Nuri no Ku".to_owned(),
                native: "黒塗りの区".to_owned(),
            },
            studio: "Tetsu Animation".to_owned(),
            poster_code: "RD-12".to_owned(),
            cover_url: None,
            poster_accent_idx: 0,
            genres: vec!["Mystery".to_owned(), "Thriller".to_owned()],
            tags: vec![],
            next_airing: None,
            list_entry: Some(entry(ListStatus::Paused, 5, 0, 72, 1_766_500_000)),
        },
        Media {
            id: 108,
            media_type: MediaType::Anime,
            format: MediaFormat::Tv,
            status: MediaStatus::Finished,
            season: Some(MediaSeason::Fall),
            season_year: Some(2024),
            episodes: Some(12),
            chapters: None,
            volumes: None,
            duration: Some(24),
            average_score: 89,
            popularity: 162_000,
            favourites: 34100,
            trending: 70,
            country: "JP".to_owned(),
            source: "MANGA".to_owned(),
            is_licensed: true,
            is_favourite: true,
            synopsis: "A high-altitude glider club attempts a dawn crossing over the volcanic caldera before funding cuts dissolve their hangar.".to_owned(),
            title: MediaTitle {
                english: Some("Thermal Break".to_owned()),
                romaji: "Joushou Kiryuu".to_owned(),
                native: "上昇気流".to_owned(),
            },
            studio: "Atelier Sora".to_owned(),
            poster_code: "TB-12".to_owned(),
            cover_url: None,
            poster_accent_idx: 3,
            genres: vec!["Sports".to_owned(), "Drama".to_owned()],
            tags: vec![MediaTag { name: "Aviation".to_owned(), is_spoiler: false }],
            next_airing: None,
            list_entry: Some(entry(ListStatus::Repeating, 6, 0, 92, 1_766_650_000)),
        },
        Media {
            id: 201,
            media_type: MediaType::Manga,
            format: MediaFormat::Manga,
            status: MediaStatus::Releasing,
            season: None,
            season_year: Some(2021),
            episodes: None,
            chapters: Some(64),
            volumes: Some(8),
            duration: None,
            average_score: 90,
            popularity: 210_000,
            favourites: 29500,
            trending: 95,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: true,
            is_favourite: true,
            synopsis: "An apprentice mason builds scale models of cities erased from maps, only to wake inside each miniature when night falls.".to_owned(),
            title: MediaTitle {
                english: Some("Paper Citadel".to_owned()),
                romaji: "Kami no Toride".to_owned(),
                native: "紙の砦".to_owned(),
            },
            studio: "Kuroboshi Press".to_owned(),
            poster_code: "PC-64".to_owned(),
            cover_url: None,
            poster_accent_idx: 0,
            genres: vec!["Fantasy".to_owned(), "Mystery".to_owned()],
            tags: vec![MediaTag { name: "Architecture".to_owned(), is_spoiler: false }],
            next_airing: None,
            list_entry: Some(entry(ListStatus::Current, 41, 5, 91, 1_766_700_480)),
        },
        Media {
            id: 202,
            media_type: MediaType::Manga,
            format: MediaFormat::Manga,
            status: MediaStatus::Finished,
            season: None,
            season_year: Some(2022),
            episodes: None,
            chapters: Some(48),
            volumes: Some(6),
            duration: None,
            average_score: 85,
            popularity: 124_000,
            favourites: 17300,
            trending: 54,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: true,
            is_favourite: false,
            synopsis: "Two night-shift bakers trade notes on a cramped chalkboard in a basement kitchen they share on alternating days.".to_owned(),
            title: MediaTitle {
                english: Some("Salt & Sourdough".to_owned()),
                romaji: "Shio to Tane".to_owned(),
                native: "塩と種".to_owned(),
            },
            studio: "Aozora Books".to_owned(),
            poster_code: "SS-48".to_owned(),
            cover_url: None,
            poster_accent_idx: 3,
            genres: vec!["Slice of Life".to_owned(), "Comedy".to_owned()],
            tags: vec![],
            next_airing: None,
            list_entry: Some(entry(ListStatus::Completed, 48, 6, 86, 1_766_400_000)),
        },
        Media {
            id: 203,
            media_type: MediaType::Manga,
            format: MediaFormat::Novel,
            status: MediaStatus::Hiatus,
            season: None,
            season_year: Some(2023),
            episodes: None,
            chapters: Some(36),
            volumes: Some(4),
            duration: None,
            average_score: 83,
            popularity: 51_000,
            favourites: 8400,
            trending: 39,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: true,
            is_favourite: false,
            synopsis: "A postal inspector aboard a desert maglev untangles a chain of forged transit passes signed by vanished governors.".to_owned(),
            title: MediaTitle {
                english: Some("Iron Stamp Ledger".to_owned()),
                romaji: "Tetsuin Choubo".to_owned(),
                native: "鉄印帳簿".to_owned(),
            },
            studio: "Kuroboshi Press".to_owned(),
            poster_code: "IS-36".to_owned(),
            cover_url: None,
            poster_accent_idx: 1,
            genres: vec!["Mystery".to_owned(), "Adventure".to_owned()],
            tags: vec![],
            next_airing: None,
            list_entry: Some(entry(ListStatus::Planning, 0, 0, 0, 1_766_300_000)),
        },
        Media {
            id: 204,
            media_type: MediaType::Manga,
            format: MediaFormat::OneShot,
            status: MediaStatus::Finished,
            season: None,
            season_year: Some(2025),
            episodes: None,
            chapters: Some(1),
            volumes: None,
            duration: None,
            average_score: 87,
            popularity: 32_000,
            favourites: 6100,
            trending: 76,
            country: "JP".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: false,
            is_favourite: false,
            synopsis: "Forty sharp pages about a projectionist threading the final 35mm reel during a harbor blackout.".to_owned(),
            title: MediaTitle {
                english: Some("Reel Change".to_owned()),
                romaji: "Rīru Koukan".to_owned(),
                native: "リール交換".to_owned(),
            },
            studio: "Minato Press".to_owned(),
            poster_code: "RC-01".to_owned(),
            cover_url: None,
            poster_accent_idx: 2,
            genres: vec!["Drama".to_owned(), "Slice of Life".to_owned()],
            tags: vec![],
            next_airing: None,
            list_entry: None,
        },
        Media {
            id: 205,
            media_type: MediaType::Manga,
            format: MediaFormat::Manga,
            status: MediaStatus::Releasing,
            season: None,
            season_year: Some(2024),
            episodes: None,
            chapters: Some(29),
            volumes: Some(3),
            duration: None,
            average_score: 82,
            popularity: 72_000,
            favourites: 10900,
            trending: 88,
            country: "KR".to_owned(),
            source: "ORIGINAL".to_owned(),
            is_licensed: true,
            is_favourite: false,
            synopsis: "Street divers descend into flooded subway vaults to recover obsolete analog chips before corporate demolition crews seal the shafts.".to_owned(),
            title: MediaTitle {
                english: Some("Subway Salvage".to_owned()),
                romaji: "Chikatetsu Kaishuu".to_owned(),
                native: "지하철 인양".to_owned(),
            },
            studio: "Seoul Ink".to_owned(),
            poster_code: "SV-29".to_owned(),
            cover_url: None,
            poster_accent_idx: 1,
            genres: vec!["Action".to_owned(), "Sci-Fi".to_owned()],
            tags: vec![MediaTag { name: "Diving".to_owned(), is_spoiler: false }],
            next_airing: None,
            list_entry: None,
        },
    ]
}

/// Synthetic studio / imprint dossiers matching titles in [`synthetic_media`].
pub fn synthetic_studios() -> Vec<Studio> {
    vec![
        Studio {
            id: 1,
            name: "Studio Kumo".to_owned(),
            is_animation_studio: true,
            founded: "2014".to_owned(),
            city: "Tokyo".to_owned(),
            favourites: 18400,
            is_favourite: true,
        },
        Studio {
            id: 2,
            name: "Atelier Sora".to_owned(),
            is_animation_studio: true,
            founded: "2011".to_owned(),
            city: "Kyoto".to_owned(),
            favourites: 12900,
            is_favourite: false,
        },
        Studio {
            id: 3,
            name: "Gekko Works".to_owned(),
            is_animation_studio: true,
            founded: "2008".to_owned(),
            city: "Tokyo".to_owned(),
            favourites: 9800,
            is_favourite: false,
        },
        Studio {
            id: 4,
            name: "Kuroboshi Press".to_owned(),
            is_animation_studio: false,
            founded: "2003".to_owned(),
            city: "Osaka".to_owned(),
            favourites: 5400,
            is_favourite: false,
        },
    ]
}

/// Synthetic character dossiers.
pub fn synthetic_characters() -> Vec<Character> {
    vec![
        Character {
            id: 301,
            name: "Mina Sato".to_owned(),
            native_name: "佐藤 ミナ".to_owned(),
            age: "24".to_owned(),
            gender: "Female".to_owned(),
            birthday: "Nov 14".to_owned(),
            bio: "Senior orbital salvage courier assigned to Relay Seven. Known for stubborn composure during solar storms and repairing analog tape decks in zero-g.".to_owned(),
            spoiler_note: Some("The distress beacon she receives turns out to be her own backup log delayed across a gravitational fold.".to_owned()),
            favourites: 14200,
            is_favourite: true,
            accent_idx: 1,
            code: "CH-01".to_owned(),
            appearances: vec![(101, "Main".to_owned(), Some(401))],
        },
        Character {
            id: 302,
            name: "Kenji Takahashi".to_owned(),
            native_name: "高橋 健司".to_owned(),
            age: "29".to_owned(),
            gender: "Male".to_owned(),
            birthday: "Mar 02".to_owned(),
            bio: "Flight dispatcher overseeing docking corridors around the outer belt. Balances dry humor with relentless crew safety checklists.".to_owned(),
            spoiler_note: None,
            favourites: 6300,
            is_favourite: false,
            accent_idx: 0,
            code: "CH-02".to_owned(),
            appearances: vec![(101, "Supporting".to_owned(), Some(402))],
        },
        Character {
            id: 303,
            name: "Haru Mizuno".to_owned(),
            native_name: "水野 ハル".to_owned(),
            age: "19".to_owned(),
            gender: "Female".to_owned(),
            birthday: "Jul 21".to_owned(),
            bio: "Apprentice stone mason who drafts vanished districts from fragmented river charts and wakes inside her own miniature models.".to_owned(),
            spoiler_note: None,
            favourites: 9100,
            is_favourite: false,
            accent_idx: 2,
            code: "CH-03".to_owned(),
            appearances: vec![(201, "Main".to_owned(), None)],
        },
    ]
}

/// Synthetic staff & voice actor dossiers.
pub fn synthetic_staff() -> Vec<Staff> {
    vec![
        Staff {
            id: 401,
            name: "Aoi Hayakawa".to_owned(),
            native_name: "早川 葵".to_owned(),
            language: "Japanese".to_owned(),
            occupations: vec!["Voice Actor".to_owned(), "Narrator".to_owned()],
            birthday: "Apr 18, 1994".to_owned(),
            hometown: "Sapporo, Hokkaido".to_owned(),
            years_active: "2015–present".to_owned(),
            bio: "Recognized for grounded, understated lead performances in sci-fi dramas and radio plays.".to_owned(),
            favourites: 11800,
            is_favourite: true,
            accent_idx: 2,
            code: "VA-01".to_owned(),
            voiced_characters: vec![(301, 101)],
            production_credits: vec![(105, "Narration".to_owned())],
        },
        Staff {
            id: 402,
            name: "Renji Mori".to_owned(),
            native_name: "森 蓮司".to_owned(),
            language: "Japanese".to_owned(),
            occupations: vec!["Voice Actor".to_owned()],
            birthday: "Sep 09, 1989".to_owned(),
            hometown: "Sendai, Miyagi".to_owned(),
            years_active: "2012–present".to_owned(),
            bio: "Veteran character actor frequently cast as calm mentors, dispatchers, and weary detectives.".to_owned(),
            favourites: 5900,
            is_favourite: false,
            accent_idx: 0,
            code: "VA-02".to_owned(),
            voiced_characters: vec![(302, 101)],
            production_credits: vec![],
        },
        Staff {
            id: 403,
            name: "Naoki Watanabe".to_owned(),
            native_name: "渡辺 直樹".to_owned(),
            language: "Japanese".to_owned(),
            occupations: vec!["Director".to_owned(), "Storyboard".to_owned()],
            birthday: "Jan 27, 1981".to_owned(),
            hometown: "Kanazawa, Ishikawa".to_owned(),
            years_active: "2006–present".to_owned(),
            bio: "Co-founder of Studio Kumo known for crisp architectural framing, tactile sound design, and restrained pacing.".to_owned(),
            favourites: 8200,
            is_favourite: false,
            accent_idx: 3,
            code: "ST-01".to_owned(),
            voiced_characters: vec![],
            production_credits: vec![
                (101, "Director".to_owned()),
                (105, "Series Composition".to_owned()),
            ],
        },
    ]
}

/// Cast pairings for a media dossier (Manga omits VAs so `cast_pair_card` collapses cleanly).
pub fn cast_for_media(media_id: i32) -> Vec<CastPairing> {
    match media_id {
        101 => vec![
            CastPairing {
                character_id: 301,
                role: "Main".to_owned(),
                va_staff_id: Some(401),
            },
            CastPairing {
                character_id: 302,
                role: "Supporting".to_owned(),
                va_staff_id: Some(402),
            },
        ],
        201 => vec![CastPairing {
            character_id: 303,
            role: "Main".to_owned(),
            va_staff_id: None,
        }],
        _ => vec![CastPairing {
            character_id: 301,
            role: "Main".to_owned(),
            va_staff_id: Some(401),
        }],
    }
}

/// Production staff credits for a media dossier.
pub fn staff_for_media(media_id: i32) -> Vec<StaffCredit> {
    match media_id {
        101 => vec![
            StaffCredit {
                staff_id: 403,
                role: "Director".to_owned(),
            },
            StaffCredit {
                staff_id: 401,
                role: "Narration".to_owned(),
            },
        ],
        105 => vec![
            StaffCredit {
                staff_id: 403,
                role: "Series Composition".to_owned(),
            },
            StaffCredit {
                staff_id: 401,
                role: "Narration".to_owned(),
            },
        ],
        _ => vec![StaffCredit {
            staff_id: 403,
            role: "Storyboard".to_owned(),
        }],
    }
}

/// Related titles for a media dossier (`Relations` tab).
pub fn relations_for_media(media_id: i32) -> Vec<MediaRelation> {
    match media_id {
        101 => vec![
            MediaRelation {
                relation_label: "Side Story".to_owned(),
                media_id: 105,
            },
            MediaRelation {
                relation_label: "Spin Off".to_owned(),
                media_id: 108,
            },
        ],
        105 => vec![MediaRelation {
            relation_label: "Parent Story".to_owned(),
            media_id: 101,
        }],
        201 => vec![MediaRelation {
            relation_label: "Alternative".to_owned(),
            media_id: 203,
        }],
        _ => vec![MediaRelation {
            relation_label: "Recommended".to_owned(),
            media_id: 101,
        }],
    }
}

/// User reviews for a media dossier (`Reviews & Stats` tab).
pub fn reviews_for_media(media_id: i32) -> Vec<ReviewItem> {
    if media_id == 201 {
        vec![ReviewItem {
            id: 502,
            author: "draftline".to_owned(),
            score: 91,
            helpful_count: 64,
            summary: "Draftsman linework that turns empty rooms into puzzles.".to_owned(),
            body: "Every chapter doubles as a blueprint lesson. The panel pacing stays quiet, tactile, and deeply rewarding on rereads.".to_owned(),
            has_spoiler: false,
        }]
    } else {
        vec![
            ReviewItem {
                id: 501,
                author: "koma_reader".to_owned(),
                score: 90,
                helpful_count: 112,
                summary: "Rare hard sci-fi restraint with razor-sharp sound design.".to_owned(),
                body: "Instead of leaning on exposition dumps, Orbital Drift lets dead air, relay hums, and crisp framing carry every revelation. Easily the standout of the season.".to_owned(),
                has_spoiler: false,
            },
            ReviewItem {
                id: 503,
                author: "orbital_notes".to_owned(),
                score: 84,
                helpful_count: 37,
                summary: "Slow burn opening pays off huge around episode six.".to_owned(),
                body: "The mid-season turn reframes the earlier beacon transcripts cleanly without breaking the grounded tone.".to_owned(),
                has_spoiler: true,
            },
        ]
    }
}

/// Aggregate status, score, and popularity trend data for a media dossier.
pub fn stats_for_media(media_id: i32) -> MediaStats {
    let shift = media_id.unsigned_abs() % 15;
    MediaStats {
        status_counts: [1420 + shift * 20, 3100 + shift * 40, 2680, 290, 140],
        scores: vec![
            ScoreBucket { label: "10", count: 12 },
            ScoreBucket { label: "20", count: 18 },
            ScoreBucket { label: "30", count: 29 },
            ScoreBucket { label: "40", count: 44 },
            ScoreBucket { label: "50", count: 95 },
            ScoreBucket { label: "60", count: 190 },
            ScoreBucket { label: "70", count: 420 },
            ScoreBucket { label: "80", count: 780 + shift * 10 },
            ScoreBucket { label: "90", count: 920 },
            ScoreBucket { label: "100", count: 510 },
        ],
        trend: vec![38.0, 44.0, 52.0, 49.0, 63.0, 74.0, 82.0, 91.0, 95.0],
    }
}

/// Synthetic weekly airing schedule slots for Screen 4 (`Schedule`).
pub fn synthetic_schedule() -> Vec<ScheduleSlot> {
    vec![
        ScheduleSlot {
            id: 1,
            day: WeekdayKey::Fri,
            time_label: "18:30".to_owned(),
            media_id: 101,
            episode: 9,
            status_label: "In 1d 4h".to_owned(),
            aired: false,
        },
        ScheduleSlot {
            id: 2,
            day: WeekdayKey::Fri,
            time_label: "22:00".to_owned(),
            media_id: 106,
            episode: 1,
            status_label: "Aired".to_owned(),
            aired: true,
        },
        ScheduleSlot {
            id: 3,
            day: WeekdayKey::Sat,
            time_label: "20:00".to_owned(),
            media_id: 102,
            episode: 14,
            status_label: "In 3d 8h".to_owned(),
            aired: false,
        },
        ScheduleSlot {
            id: 4,
            day: WeekdayKey::Sun,
            time_label: "17:30".to_owned(),
            media_id: 105,
            episode: 4,
            status_label: "Aired".to_owned(),
            aired: true,
        },
        ScheduleSlot {
            id: 5,
            day: WeekdayKey::Wed,
            time_label: "23:15".to_owned(),
            media_id: 108,
            episode: 7,
            status_label: "Aired".to_owned(),
            aired: true,
        },
    ]
}

/// Synthetic feed notifications and activities for Screen 6 (`Feed`).
pub fn synthetic_feed() -> Vec<FeedItem> {
    vec![
        FeedItem {
            id: 1,
            server_id: None,
            kind: FeedKind::Airing,
            author: "Animo Schedule".to_owned(),
            message: "Episode 9 of Orbital Drift airs tomorrow at 18:30.".to_owned(),
            time_label: "2h ago".to_owned(),
            media_id: Some(101),
            unread: true,
            like_count: 0,
            is_liked: false,
        },
        FeedItem {
            id: 2,
            server_id: None,
            kind: FeedKind::Activity,
            author: "sabisho".to_owned(),
            message: "Finished Static Over Timberline (88/100) — crisp winter OVA.".to_owned(),
            time_label: "5h ago".to_owned(),
            media_id: Some(105),
            unread: true,
            like_count: 14,
            is_liked: false,
        },
        FeedItem {
            id: 3,
            server_id: None,
            kind: FeedKind::Mention,
            author: "@koma_reader".to_owned(),
            message: "Mentioned you on Paper Citadel: check chapter 41's double-page blueprint!".to_owned(),
            time_label: "1d ago".to_owned(),
            media_id: Some(201),
            unread: false,
            like_count: 6,
            is_liked: true,
        },
    ]
}

/// Default synthetic custom lists for `Settings -> Lists & Scoring`.
pub fn synthetic_custom_lists() -> Vec<CustomList> {
    vec![
        CustomList {
            name: "Comfort Rewatches".to_owned(),
            is_public: true,
        },
        CustomList {
            name: "Watch With Friends".to_owned(),
            is_public: true,
        },
        CustomList {
            name: "Hidden Gems Queue".to_owned(),
            is_public: false,
        },
    ]
}

/// Deterministic 48-week (336-day) activity counts for Screen 5 (`Stats`) heatmap.
pub fn synthetic_heatmap_counts() -> Vec<(String, u32, u8)> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut out = Vec::with_capacity(48 * 7);
    for day in 0..(48 * 7) {
        let wave = ((day * 37 + (day / 7) * 13) % 19) as u32;
        let count = if wave < 6 {
            0
        } else if wave < 11 {
            1
        } else if wave < 14 {
            2
        } else if wave < 17 {
            4
        } else {
            6
        };
        let level = match count {
            0 => 0,
            1 => 1,
            2 => 2,
            3..=4 => 3,
            _ => 4,
        };
        let m = MONTHS[(day / 28) % 12];
        let d = (day % 28) + 1;
        out.push((format!("{m} {d:02}"), count, level));
    }
    out
}
