//! Pure domain types shared by `animo-core` and any swappable UI crate.
//!
//! Contains zero UI-framework or design-library types so skins can be replaced completely without
//! touching core logic or persistence.

/// Maximum number of simultaneously visible toast/notice messages.
pub const MAX_TOASTS: usize = 3;

/// Design-system-agnostic calendar date matching AniList's `FuzzyDate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimpleDate {
    pub year: i32,
    /// `1..=12`
    pub month: u8,
    /// `1..=31`
    pub day: u8,
}

impl SimpleDate {
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Derives today's UTC civil date using first-party `rune_time`.
    pub fn today_utc() -> Self {
        let secs = rune_time::SystemTime::now()
            .duration_since(rune_time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let days = secs.div_euclid(86_400);
        let (year, month, day) = rune_time::civil_from_days(days);
        Self { year, month, day }
    }

    /// Maps this date's month to the corresponding AniList broadcast season.
    pub const fn current_season(self) -> MediaSeason {
        match self.month {
            1..=3 => MediaSeason::Winter,
            4..=6 => MediaSeason::Spring,
            7..=9 => MediaSeason::Summer,
            _ => MediaSeason::Fall,
        }
    }
}

/// User-selected visual density preference (mapped by each UI crate to its own spacing scale).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DensityChoice {
    #[default]
    Comfortable,
    Compact,
}

impl DensityChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Comfortable => "comfortable",
            Self::Compact => "compact",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "compact" => Self::Compact,
            _ => Self::Comfortable,
        }
    }
}

/// User-selected theme polarity preference (mapped by each UI crate to its own palette/skin).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    /// Flips between `Light` and `Dark`, resolving `System` against the current effective dark flag.
    pub fn toggled_from(self, currently_dark: bool) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
            Self::System => {
                if currently_dark {
                    Self::Light
                } else {
                    Self::Dark
                }
            }
        }
    }
}

/// Semantic tone for user-facing notifications/toasts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NoticeTone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaType {
    Anime,
    Manga,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaFormat {
    Tv,
    TvShort,
    Movie,
    Special,
    Ova,
    Ona,
    Music,
    Manga,
    Novel,
    OneShot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaStatus {
    Finished,
    Releasing,
    NotYetReleased,
    Cancelled,
    Hiatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaSeason {
    Winter,
    Spring,
    Summer,
    Fall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListStatus {
    All,
    Current,
    Planning,
    Completed,
    Paused,
    Dropped,
    Repeating,
}

impl ListStatus {
    /// Ordered status tabs shown on `My List`.
    pub const TABS: [ListStatus; 6] = [
        ListStatus::Current,
        ListStatus::Planning,
        ListStatus::Completed,
        ListStatus::Paused,
        ListStatus::Dropped,
        ListStatus::Repeating,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSort {
    #[default]
    Updated,
    Score,
    Title,
}

impl ListSort {
    pub const ALL: [ListSort; 3] = [Self::Updated, Self::Score, Self::Title];

    pub fn label(self) -> &'static str {
        match self {
            Self::Updated => "Last Updated",
            Self::Score => "Score",
            Self::Title => "Title",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BrowseSort {
    #[default]
    Trending,
    Popularity,
    Score,
    Favourites,
    StartDate,
    TitleRomaji,
}

impl BrowseSort {
    pub const ALL: [BrowseSort; 6] = [
        Self::Trending,
        Self::Popularity,
        Self::Score,
        Self::Favourites,
        Self::StartDate,
        Self::TitleRomaji,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Trending => "Trending",
            Self::Popularity => "Popularity",
            Self::Score => "Score",
            Self::Favourites => "Favourites",
            Self::StartDate => "Newest",
            Self::TitleRomaji => "Title",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BrowseListMode {
    #[default]
    All,
    HideOnList,
    OnlyOnList,
}

impl BrowseListMode {
    pub const ALL: [BrowseListMode; 3] = [Self::All, Self::HideOnList, Self::OnlyOnList];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All Titles",
            Self::HideOnList => "Hide On List",
            Self::OnlyOnList => "Only On List",
        }
    }
}

/// Active filter state for Screen 3 (`Browse`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrowseFilters {
    pub query: String,
    pub sort: BrowseSort,
    pub genres: Vec<String>,
    pub year: Option<i32>,
    pub season: Option<MediaSeason>,
    pub format: Option<MediaFormat>,
    pub status: Option<MediaStatus>,
    pub country: Option<String>,
    pub source: Option<String>,
    pub list_mode: BrowseListMode,
    pub licensed_only: bool,
    pub min_score: i32,
}

impl BrowseFilters {
    /// Counts active secondary/drawer filters shown on `More Filters (n)`.
    pub fn more_count(&self, media_type: MediaType) -> usize {
        let mut n = 0;
        if media_type == MediaType::Anime && self.country.is_some() {
            n += 1;
        }
        if self.source.is_some() {
            n += 1;
        }
        if self.list_mode != BrowseListMode::All {
            n += 1;
        }
        if self.licensed_only {
            n += 1;
        }
        if self.min_score > 0 {
            n += 1;
        }
        n
    }

    pub fn has_any(&self) -> bool {
        !self.query.trim().is_empty()
            || !self.genres.is_empty()
            || self.year.is_some()
            || self.season.is_some()
            || self.format.is_some()
            || self.status.is_some()
            || self.country.is_some()
            || self.source.is_some()
            || self.list_mode != BrowseListMode::All
            || self.licensed_only
            || self.min_score > 0
    }

    pub fn clear(&mut self) {
        let sort = self.sort;
        *self = Self {
            sort,
            ..Self::default()
        };
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScoreFormat {
    #[default]
    Point100,
    Point10Decimal,
    Point10,
    Point5,
    Point3,
}

impl ScoreFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Point100 => "POINT_100",
            Self::Point10Decimal => "POINT_10_DECIMAL",
            Self::Point10 => "POINT_10",
            Self::Point5 => "POINT_5",
            Self::Point3 => "POINT_3",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "POINT_10_DECIMAL" => Self::Point10Decimal,
            "POINT_10" => Self::Point10,
            "POINT_5" => Self::Point5,
            "POINT_3" => Self::Point3,
            _ => Self::Point100,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TitleLang {
    #[default]
    English,
    Romaji,
    Native,
}

impl TitleLang {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::Romaji => "romaji",
            Self::Native => "native",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "romaji" => Self::Romaji,
            "native" => Self::Native,
            _ => Self::English,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaTitle {
    pub english: Option<String>,
    pub romaji: String,
    pub native: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaTag {
    pub name: String,
    pub is_spoiler: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextAiring {
    pub episode: i32,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaListEntry {
    /// AniList server `MediaList.id` (present for synced/saved entries; needed by `DeleteMediaListEntry`).
    pub id: Option<i32>,
    pub status: ListStatus,
    pub progress: i32,
    pub progress_volumes: i32,
    /// Normalized `0..=100` score (`0` = unrated).
    pub score: i32,
    pub repeat: i32,
    pub private: bool,
    pub started_at: Option<SimpleDate>,
    pub completed_at: Option<SimpleDate>,
    pub updated_at: i64,
    pub notes: String,
}

/// Default number of cards fetched and displayed per `Browse` page (divisible by 6, 4, 3, 2, 1).
pub const BROWSE_PER_PAGE: u32 = 24;

/// Default number of cards displayed per `My List` page (divisible by 6, 4, 3, 2, 1).
pub const LIST_PER_PAGE: u32 = 24;

/// Default number of cards displayed per `Studio -> Catalog` page (divisible by 6, 4, 3, 2, 1).
pub const STUDIO_PER_PAGE: u32 = 24;

/// Default number of cards displayed per `Stats -> Favourites` page (divisible by 6, 4, 3, 2, 1).
pub const FAVS_PER_PAGE: u32 = 12;

/// Default number of cards displayed per `Detail -> Recommendations` page (divisible by 6, 4, 3, 2, 1).
pub const RECS_PER_PAGE: u32 = 12;

/// Splits any ordered card collection into one fixed-size page with clamped [`PageInfo`].
pub fn paginate_slice<T>(items: Vec<T>, page: u32, per_page: u32) -> (Vec<T>, PageInfo) {
    let per = per_page.max(1);
    let total = items.len() as u32;
    let last_page = (total.div_ceil(per)).max(1);
    let cur = page.clamp(1, last_page);
    let start = ((cur - 1) * per) as usize;
    let slice = items.into_iter().skip(start).take(per as usize).collect();
    (
        slice,
        PageInfo {
            current_page: cur,
            last_page,
            has_next_page: cur < last_page,
            total,
        },
    )
}

/// Pagination metadata returned by AniList's `Page.pageInfo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageInfo {
    pub current_page: u32,
    pub last_page: u32,
    pub has_next_page: bool,
    pub total: u32,
}

impl Default for PageInfo {
    fn default() -> Self {
        Self {
            current_page: 1,
            last_page: 1,
            has_next_page: false,
            total: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Media {
    pub id: i32,
    pub media_type: MediaType,
    pub format: MediaFormat,
    pub status: MediaStatus,
    pub season: Option<MediaSeason>,
    pub season_year: Option<i32>,
    pub episodes: Option<i32>,
    pub chapters: Option<i32>,
    pub volumes: Option<i32>,
    pub duration: Option<i32>,
    pub average_score: i32,
    pub popularity: i32,
    pub favourites: i32,
    pub trending: i32,
    pub country: String,
    pub source: String,
    pub is_licensed: bool,
    pub is_favourite: bool,
    pub synopsis: String,
    pub title: MediaTitle,
    pub studio: String,
    /// Deterministic glyph/accent seed used for synthetic poster artwork before live covers load.
    pub poster_code: String,
    pub poster_accent_idx: u8,
    /// Optional HTTPS AniList cover image URL (`coverImage.extraLarge` / `large`).
    pub cover_url: Option<String>,
    pub genres: Vec<String>,
    pub tags: Vec<MediaTag>,
    pub next_airing: Option<NextAiring>,
    pub list_entry: Option<MediaListEntry>,
}

/// Editable draft backing the `Edit Entry` overlay (`modal` desktop / `bottom_sheet` compact).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditEntryDraft {
    pub media_id: i32,
    pub is_new: bool,
    pub status: ListStatus,
    pub progress: i32,
    pub progress_volumes: i32,
    pub score: i32,
    pub repeat: i32,
    pub private: bool,
    pub started_at: Option<SimpleDate>,
    pub completed_at: Option<SimpleDate>,
    pub notes: String,
}

/// Core user preferences persisted via `rune_json` / `rune::prefs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub title_lang: TitleLang,
    pub score_format: ScoreFormat,
    pub theme: ThemeChoice,
    pub default_private: bool,
    pub auto_start_date: bool,
    pub auto_complete: bool,
    pub density: DensityChoice,
    pub reduced_motion: bool,
    pub week_starts_sunday: bool,
    pub offline_read_only: bool,
    pub notify_airing: bool,
    pub notify_social: bool,
    pub followers_only_feed: bool,
    pub hide_spoilers_default: bool,
    pub show_adult_content: bool,
    /// Public AniList OAuth2 `client_id` (digits only, NEVER a secret/token).
    pub anilist_client_id: String,
    /// Persisted custom list definitions (`None` before first explicit save).
    pub custom_lists: Option<Vec<CustomList>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            title_lang: TitleLang::English,
            score_format: ScoreFormat::Point100,
            theme: ThemeChoice::System,
            default_private: false,
            auto_start_date: true,
            auto_complete: true,
            density: DensityChoice::Comfortable,
            reduced_motion: false,
            week_starts_sunday: false,
            offline_read_only: false,
            notify_airing: true,
            notify_social: true,
            followers_only_feed: false,
            hide_spoilers_default: true,
            show_adult_content: false,
            anilist_client_id: String::new(),
            custom_lists: None,
        }
    }
}

/// Reversible mutation descriptor attached to a toast's `UNDO` action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UndoAction {
    RestoreEntry {
        media_id: i32,
        previous: Option<MediaListEntry>,
    },
}

/// Active notification item (queue capped strictly to [`MAX_TOASTS`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ToastItem {
    pub id: u64,
    pub title: String,
    pub message: String,
    pub tone: NoticeTone,
    pub undo: Option<UndoAction>,
    pub retry: Option<crate::api::mutations::RemoteMutation>,
    pub remaining_secs: f32,
}

/// Core semantic overlay requested by the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Overlay {
    CatalogSearch,
    EditEntry { media_id: i32 },
    ConfirmDeleteCustomList { index: usize },
    CoverLightbox { media_id: i32 },
}

/// Weekday enum used by `Schedule`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeekdayKey {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl WeekdayKey {
    pub const MON_FIRST: [Self; 7] = [
        Self::Mon,
        Self::Tue,
        Self::Wed,
        Self::Thu,
        Self::Fri,
        Self::Sat,
        Self::Sun,
    ];
    pub const SUN_FIRST: [Self; 7] = [
        Self::Sun,
        Self::Mon,
        Self::Tue,
        Self::Wed,
        Self::Thu,
        Self::Fri,
        Self::Sat,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mon => "Mon",
            Self::Tue => "Tue",
            Self::Wed => "Wed",
            Self::Thu => "Thu",
            Self::Fri => "Fri",
            Self::Sat => "Sat",
            Self::Sun => "Sun",
        }
    }
}

/// One airing slot on Screen 4 (`Schedule`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleSlot {
    pub id: i32,
    pub day: WeekdayKey,
    pub time_label: String,
    pub media_id: i32,
    pub episode: i32,
    pub status_label: String,
    pub aired: bool,
}

/// Category filter on Screen 6 (`Feed`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FeedTab {
    #[default]
    All,
    Airing,
    Activity,
    Mentions,
}

impl FeedTab {
    pub const ALL: [Self; 4] = [Self::All, Self::Airing, Self::Activity, Self::Mentions];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Airing => "Airing",
            Self::Activity => "Activity",
            Self::Mentions => "Mentions",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedKind {
    Airing,
    Activity,
    Mention,
}

/// Notification or activity item shown on Screen 6 (`Feed`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedItem {
    pub id: u64,
    /// Un-offset AniList server activity ID (present for live `ListActivity`/`TextActivity` items
    /// and posted activities once acknowledged; `None` for notifications or synthetic fixtures).
    pub server_id: Option<u64>,
    pub kind: FeedKind,
    pub author: String,
    pub message: String,
    pub time_label: String,
    pub media_id: Option<i32>,
    pub unread: bool,
    pub like_count: u32,
    pub is_liked: bool,
}

/// User-defined custom list entry managed in `Settings -> Lists & Scoring`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomList {
    pub name: String,
    pub is_public: bool,
}

/// Active tab on Screen 7 (`Settings`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsTab {
    #[default]
    Account,
    ListsScoring,
    Appearance,
    NotificationsPrivacy,
    ScheduleApi,
    About,
}

impl SettingsTab {
    pub const ALL: [Self; 6] = [
        Self::Account,
        Self::ListsScoring,
        Self::Appearance,
        Self::NotificationsPrivacy,
        Self::ScheduleApi,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Account => "Account",
            Self::ListsScoring => "Lists & Scoring",
            Self::Appearance => "Appearance",
            Self::NotificationsPrivacy => "Notifications & Privacy",
            Self::ScheduleApi => "Schedule & API",
            Self::About => "About",
        }
    }
}

/// Entity dossier: Character (`character:{id}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Character {
    pub id: i32,
    pub name: String,
    pub native_name: String,
    pub age: String,
    pub gender: String,
    pub birthday: String,
    pub bio: String,
    pub spoiler_note: Option<String>,
    pub favourites: i32,
    pub is_favourite: bool,
    pub accent_idx: u8,
    pub code: String,
    /// `(media_id, role, optional_va_staff_id)`
    pub appearances: Vec<(i32, String, Option<i32>)>,
}

/// Entity dossier: Staff / Voice Actor (`staff:{id}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staff {
    pub id: i32,
    pub name: String,
    pub native_name: String,
    pub language: String,
    pub occupations: Vec<String>,
    pub birthday: String,
    pub hometown: String,
    pub years_active: String,
    pub bio: String,
    pub favourites: i32,
    pub is_favourite: bool,
    pub accent_idx: u8,
    pub code: String,
    /// `(character_id, media_id)`
    pub voiced_characters: Vec<(i32, i32)>,
    /// `(media_id, staff_role)`
    pub production_credits: Vec<(i32, String)>,
}

/// Entity dossier: Studio / Imprint (`studio:{id}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Studio {
    pub id: i32,
    pub name: String,
    pub is_animation_studio: bool,
    pub founded: String,
    pub city: String,
    pub favourites: i32,
    pub is_favourite: bool,
}

/// Paired cast link on Media Detail (`character:{id}` ⇄ optional `staff:{id}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CastPairing {
    pub character_id: i32,
    pub role: String,
    pub va_staff_id: Option<i32>,
}

/// Production staff credit on Media Detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffCredit {
    pub staff_id: i32,
    pub role: String,
}

/// Related title link on Media Detail (`Relations` tab).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaRelation {
    pub relation_label: String,
    pub media_id: i32,
}

/// User review entry on Media Detail (`Reviews & Stats` tab).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewItem {
    pub id: i32,
    pub author: String,
    pub score: i32,
    pub helpful_count: i32,
    pub summary: String,
    pub body: String,
    pub has_spoiler: bool,
}

/// Score distribution bucket (`10..=100`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreBucket {
    pub label: &'static str,
    pub count: u32,
}

/// Aggregate distribution stats for a single media title.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaStats {
    pub status_counts: [u32; 5], // Current, Planning, Completed, Paused, Dropped
    pub scores: Vec<ScoreBucket>,
    pub trend: Vec<f32>,
}

/// Live AniList cast entry paired with its primary Japanese voice actor (if any).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailCastItem {
    pub character_id: i32,
    pub character_name: String,
    pub character_native: String,
    pub character_image_url: Option<String>,
    pub role: String,
    pub va_staff_id: Option<i32>,
    pub va_name: Option<String>,
    pub va_native: Option<String>,
    pub va_language: Option<String>,
    pub va_image_url: Option<String>,
}

/// Live AniList production staff credit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailStaffItem {
    pub staff_id: i32,
    pub name: String,
    pub native_name: String,
    pub role: String,
    pub image_url: Option<String>,
}

/// One media appearance row inside a live [`CharacterDetailData`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterAppearanceItem {
    pub media: Media,
    pub role: String,
    pub va_staff_id: Option<i32>,
    pub va_name: Option<String>,
    pub va_language: Option<String>,
}

/// Complete live AniList character dossier cached per character ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterDetailData {
    pub id: i32,
    pub name: String,
    pub native_name: String,
    pub image_url: Option<String>,
    pub description: String,
    pub gender: Option<String>,
    pub age: Option<String>,
    pub birthday: Option<SimpleDate>,
    pub favourites: i32,
    pub is_favourite: bool,
    pub appearances: Vec<CharacterAppearanceItem>,
}

/// One voiced character role inside a live [`StaffDetailData`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffVoicedItem {
    pub character_id: i32,
    pub character_name: String,
    pub role: String,
    pub media: Media,
}

/// One production credit inside a live [`StaffDetailData`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffMediaCreditItem {
    pub role: String,
    pub media: Media,
}

/// Complete live AniList staff / voice-actor dossier cached per staff ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaffDetailData {
    pub id: i32,
    pub name: String,
    pub native_name: String,
    pub image_url: Option<String>,
    pub language: Option<String>,
    pub occupations: Vec<String>,
    pub hometown: Option<String>,
    pub birthday: Option<SimpleDate>,
    pub years_active: Vec<i32>,
    pub description: String,
    pub favourites: i32,
    pub is_favourite: bool,
    pub voiced_characters: Vec<StaffVoicedItem>,
    pub production_credits: Vec<StaffMediaCreditItem>,
}

/// Live AniList relation link attached to a fetched [`MediaDetailData`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailRelationItem {
    pub media_id: i32,
    pub relation_label: String,
    pub media: Media,
}

/// Sort order for a studio's paginated AniList catalog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StudioSort {
    #[default]
    Newest,
    Popularity,
    Score,
}

impl StudioSort {
    pub const ALL: [Self; 3] = [Self::Newest, Self::Popularity, Self::Score];

    pub fn label(self) -> &'static str {
        match self {
            Self::Newest => "Newest",
            Self::Popularity => "Popular",
            Self::Score => "Score",
        }
    }

    pub fn graphql_value(self) -> &'static str {
        match self {
            Self::Newest => "START_DATE_DESC",
            Self::Popularity => "POPULARITY_DESC",
            Self::Score => "SCORE_DESC",
        }
    }
}

/// Live AniList studio dossier and one paginated catalog slice cached per query key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StudioDetailData {
    pub id: i32,
    pub name: String,
    pub is_animation_studio: bool,
    pub site_url: Option<String>,
    pub favourites: i32,
    pub is_favourite: bool,
    pub media: Vec<Media>,
    pub page_info: PageInfo,
}

/// Complete live AniList dossier payload cached per media ID (`detail_cache`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaDetailData {
    pub media_id: i32,
    pub start_date: Option<SimpleDate>,
    pub end_date: Option<SimpleDate>,
    pub hashtag: Option<String>,
    pub synonyms: Vec<String>,
    pub main_studio_id: Option<i32>,
    pub main_studio_name: Option<String>,
    pub producers: Vec<String>,
    pub tags: Vec<MediaTag>,
    pub cast: Vec<DetailCastItem>,
    pub staff: Vec<DetailStaffItem>,
    pub relations: Vec<DetailRelationItem>,
    pub reviews: Vec<ReviewItem>,
    pub recommendations: Vec<Media>,
    /// `[Current, Planning, Completed, Paused, Dropped]`.
    pub status_counts: [u32; 5],
    /// `(score_label, count)` sorted ascending (`10..=100`).
    pub score_buckets: Vec<(String, u32)>,
    pub mean_score: i32,
}
