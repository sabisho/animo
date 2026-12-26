//! Native Rune persistence & cache layer using `rune_core::{dirs, prefs, fs}`, `rune_json`,
//! and `rune_sha`.
//!
//! Zero `directories`, zero `tempfile`, zero `serde`, zero `sha2`.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rune_core::dirs::AppDirs;
use rune_core::fs::write_atomic;
use rune_core::prefs::Prefs;

use crate::cache_codec::{
    parse_browse_page_node, parse_character_detail_node, parse_feed_node, parse_media_detail_node,
    parse_staff_detail_node, parse_studio_detail_node, write_browse_page, write_character_detail,
    write_feed, write_media_detail, write_staff_detail, write_studio_detail,
};
use crate::codec::{
    CACHE_ENVELOPE_VERSION, parse_synced_list_node, read_cache_envelope, settings_from_json,
    settings_to_json, write_cache_envelope, write_synced_list,
};
use crate::model::{
    CharacterDetailData, FeedItem, Media, MediaDetailData, MediaStatus, MediaType, PageInfo,
    Settings, StaffDetailData, StudioDetailData,
};

/// Reverse-DNS application identifier used for OS config/cache directories.
pub const APP_ID: &str = "dev.sabisho.animo";

const PREFS_SETTINGS_KEY: &str = "animo_settings_json";

/// Maximum number of recent `Browse` query pages persisted on disk.
pub const BROWSE_DISK_MAX_FILES: usize = 20;

/// Maximum disk usage for `cache/posters/` before LRU eviction kicks in (`100 MiB`).
pub const POSTER_CACHE_MAX_BYTES: u64 = 100 * 1024 * 1024;

/// Maximum number of files inside `cache/posters/` before LRU eviction kicks in.
pub const POSTER_CACHE_MAX_FILES: usize = 1_000;

/// Maximum age since last use for `cache/posters/` files (`30 days`).
pub const POSTER_CACHE_MAX_AGE_SECS: u64 = 30 * 24 * 60 * 60;

// Stale-While-Revalidate (SWR) TTLs (seconds).
pub const TTL_MY_LIST_SECS: u64 = 10 * 60;
pub const TTL_BROWSE_SECS: u64 = 20 * 60;
pub const TTL_DETAIL_RELEASING_SECS: u64 = 12 * 60 * 60;
pub const TTL_DETAIL_FINISHED_SECS: u64 = 7 * 24 * 60 * 60;
pub const TTL_ENTITY_SECS: u64 = 7 * 24 * 60 * 60;
pub const TTL_FEED_SECS: u64 = 3 * 60;

/// Quota-aware Stale-While-Revalidate decision for background cache refreshes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshDecision {
    /// Cached payload is within its TTL — serve immediately with no network request.
    Fresh,
    /// Cached payload is stale and quota allows revalidation (`remaining > 15`).
    Revalidate,
    /// Cached payload is stale, quota is low (`<= 15`) — serve stale quietly.
    ServeStale,
    /// Quota is critically low (`<= 2`) — pause all background refreshes.
    Paused,
}

/// Evaluates whether a cached entry should serve fresh, revalidate, serve stale quietly, or pause.
pub fn evaluate_swr_refresh(
    fetched_at: u64,
    now_secs: u64,
    ttl_secs: u64,
    rate_limit_remaining: u32,
) -> RefreshDecision {
    if rate_limit_remaining <= 2 {
        return RefreshDecision::Paused;
    }
    if now_secs.saturating_sub(fetched_at) < ttl_secs {
        return RefreshDecision::Fresh;
    }
    if rate_limit_remaining <= 15 {
        return RefreshDecision::ServeStale;
    }
    RefreshDecision::Revalidate
}

/// Returns the appropriate SWR TTL for a `Media Detail` payload based on airing status.
pub fn detail_ttl_secs(status: Option<MediaStatus>) -> u64 {
    match status {
        Some(MediaStatus::Finished) | Some(MediaStatus::Cancelled) => TTL_DETAIL_FINISHED_SECS,
        _ => TTL_DETAIL_RELEASING_SECS,
    }
}

/// Returns current wall-clock time as Unix epoch seconds.
pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Returns an 8-hex-char SHA-256 prefix computed via first-party `rune-sha`.
pub fn short_url_hash(input: &str) -> String {
    let digest = rune_sha::sha256(input.as_bytes());
    rune_sha::hex_lower(&digest[..4])
}

/// Returns a 16-hex-char SHA-256 prefix for Browse/Studio disk cache filenames.
pub fn query_cache_hash(key: &str) -> String {
    let digest = rune_sha::sha256(key.as_bytes());
    rune_sha::hex_lower(&digest[..8])
}

/// Deterministic URL-hashed poster filename stem (`<id>_<hash8(url)>`).
pub fn poster_cache_key(media_id: i32, url: &str) -> String {
    format!("{media_id}_{}", short_url_hash(url))
}

/// Deterministic URL-hashed entity portrait filename stem (`<prefix>_<id>_<hash8(url)>`).
pub fn entity_cache_key(prefix: &str, id: i32, url: &str) -> String {
    format!("{prefix}_{id}_{}", short_url_hash(url))
}

fn touch_mtime(path: &Path) {
    if let Ok(file) = std::fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

fn sweep_dir_by_lru(
    dir: &Path,
    now_secs: u64,
    max_bytes: u64,
    max_files: usize,
    max_age_secs: u64,
) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut entries: Vec<(PathBuf, u64, u64)> = Vec::new(); // (path, mtime_secs, size)
    let mut removed = 0;
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let size = meta.len();
        let mtime_secs = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        if max_age_secs > 0 && now_secs.saturating_sub(mtime_secs) > max_age_secs {
            if std::fs::remove_file(&path).is_ok() {
                removed += 1;
            }
            continue;
        }
        entries.push((path, mtime_secs, size));
    }

    // Oldest mtime first (LRU eviction).
    entries.sort_by_key(|(_, mtime, _)| *mtime);
    let mut total_bytes: u64 = entries.iter().map(|(_, _, sz)| *sz).sum();
    let mut remaining_files = entries.len();
    for (path, _, sz) in entries {
        let over_files = remaining_files > max_files;
        let over_bytes = total_bytes > max_bytes;
        if !over_files && !over_bytes {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            removed += 1;
            remaining_files = remaining_files.saturating_sub(1);
            total_bytes = total_bytes.saturating_sub(sz);
        }
    }
    removed
}

/// Manages platform directories, atomic settings (`Prefs`), and versioned atomic JSON/poster caches.
///
/// `prefs` is opened lazily so cache-only workers never re-read or parse `prefs.json` from disk.
pub struct LocalStore {
    dirs: AppDirs,
    prefs: Option<Prefs>,
}

impl LocalStore {
    /// Opens the user's real OS directories and `prefs.json` store (honouring `RUNE_DIRS_ROOT`).
    pub fn open_default() -> Option<Self> {
        let dirs = AppDirs::new(APP_ID)?;
        let prefs = Some(Prefs::open(APP_ID));
        Some(Self { dirs, prefs })
    }

    /// Opens only `AppDirs` without touching/parsing `prefs.json` on disk (fast path for
    /// background cache and image workers).
    pub fn open_cache_default() -> Option<Self> {
        let dirs = AppDirs::new(APP_ID)?;
        Some(Self { dirs, prefs: None })
    }

    /// Opens an isolated store rooted under `root` (used by tests and sandboxed runs).
    pub fn rooted(root: impl Into<PathBuf>) -> Self {
        let dirs = AppDirs::rooted(root, APP_ID);
        let prefs = Some(Prefs::at(dirs.config().join("prefs.json")));
        Self { dirs, prefs }
    }

    fn ensure_prefs(&mut self) -> &mut Prefs {
        self.prefs.get_or_insert_with(|| Prefs::open(APP_ID))
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.dirs.cache().to_path_buf()
    }

    pub fn poster_cache_dir(&self) -> PathBuf {
        self.dirs.cache().join("posters")
    }

    fn sub_cache_dir(&self, sub: &str) -> PathBuf {
        self.dirs.cache().join(sub)
    }

    /// Loads persisted [`Settings`] from `rune_core::prefs::Prefs`, falling back to defaults.
    pub fn load_settings(&self) -> Settings {
        self.prefs
            .as_ref()
            .and_then(|p| p.get::<String>(PREFS_SETTINGS_KEY))
            .and_then(|raw| settings_from_json(&raw).ok())
            .unwrap_or_default()
    }

    /// Persists [`Settings`] atomically via `rune_core::prefs::Prefs` (`rune_json` encoded).
    pub fn save_settings(&mut self, settings: &Settings) -> Result<(), String> {
        let encoded = settings_to_json(settings).map_err(|e| e.to_string())?;
        self.ensure_prefs()
            .set(PREFS_SETTINGS_KEY, &encoded)
            .map_err(|e| format!("{e:?}"))
    }

    /// Atomically writes a named JSON cache file inside `AppDirs::cache()`.
    pub fn write_cache_json(&self, name: &str, json_body: &str) -> io::Result<PathBuf> {
        let path = self.dirs.cache().join(format!("{name}.json"));
        write_atomic(&path, json_body.as_bytes())?;
        Ok(path)
    }

    /// Reads a cached JSON file from `AppDirs::cache()`, if present.
    pub fn read_cache_json(&self, name: &str) -> Option<String> {
        let path = self.dirs.cache().join(format!("{name}.json"));
        std::fs::read_to_string(path).ok()
    }

    fn write_enveloped_with(
        &self,
        rel_path: PathBuf,
        fetched_at: u64,
        write_data: impl FnOnce(&mut rune_json::JsonWriter<'_, String>) -> Result<(), rune_json::JsonError>,
    ) -> Result<(), String> {
        if let Some(parent) = rel_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let wrapped = write_cache_envelope(fetched_at, write_data).map_err(|e| e.to_string())?;
        write_atomic(&rel_path, wrapped.as_bytes()).map_err(|e| e.to_string())
    }

    fn read_enveloped_with<T>(
        &self,
        rel_path: PathBuf,
        decode: impl FnOnce(rune_json::Node<'_>) -> Option<T>,
    ) -> Option<(u64, T)> {
        let raw = std::fs::read_to_string(rel_path).ok()?;
        read_cache_envelope(&raw, CACHE_ENVELOPE_VERSION, decode)
    }

    /// Atomically writes URL-hashed poster/portrait bytes under `AppDirs::cache()/posters/<key>.img`.
    pub fn write_named_image_bytes(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let dir = self.poster_cache_dir();
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{name}.img"));
        write_atomic(&path, bytes)?;
        Ok(path)
    }

    /// Reads URL-hashed poster/portrait bytes and refreshes `mtime` for LRU tracking.
    pub fn read_named_image_bytes(&self, name: &str) -> Option<Vec<u8>> {
        let path = self.poster_cache_dir().join(format!("{name}.img"));
        let bytes = std::fs::read(&path).ok()?;
        touch_mtime(&path);
        Some(bytes)
    }

    pub fn write_poster_bytes(&self, media_id: i32, bytes: &[u8]) -> io::Result<PathBuf> {
        self.write_named_image_bytes(&format!("{media_id}"), bytes)
    }

    pub fn read_poster_bytes(&self, media_id: i32) -> Option<Vec<u8>> {
        self.read_named_image_bytes(&format!("{media_id}"))
    }

    pub fn write_poster_bytes_for_url(
        &self,
        media_id: i32,
        url: &str,
        bytes: &[u8],
    ) -> io::Result<PathBuf> {
        self.write_named_image_bytes(&poster_cache_key(media_id, url), bytes)
    }

    pub fn read_poster_bytes_for_url(&self, media_id: i32, url: &str) -> Option<Vec<u8>> {
        self.read_named_image_bytes(&poster_cache_key(media_id, url))
    }

    /// Sweeps `cache/posters/` with explicit limits (used by unit tests and [`sweep_poster_cache`]).
    pub fn sweep_poster_cache_with_limits(
        &self,
        now_secs: u64,
        max_bytes: u64,
        max_files: usize,
        max_age_secs: u64,
    ) -> usize {
        sweep_dir_by_lru(
            &self.poster_cache_dir(),
            now_secs,
            max_bytes,
            max_files,
            max_age_secs,
        )
    }

    /// Lazy startup/idle sweep capping `cache/posters/` at `100 MiB`, `1,000` files, and `30 days`.
    pub fn sweep_poster_cache(&self) -> usize {
        self.sweep_poster_cache_with_limits(
            unix_now_secs(),
            POSTER_CACHE_MAX_BYTES,
            POSTER_CACHE_MAX_FILES,
            POSTER_CACHE_MAX_AGE_SECS,
        )
    }

    /// Atomically persists synced AniList list items + custom list names inside a versioned envelope.
    pub fn save_synced_list(
        &self,
        media_type: MediaType,
        items: &[Media],
        custom_lists: &[String],
    ) -> Result<(), String> {
        self.save_synced_list_at(media_type, items, custom_lists, unix_now_secs())
    }

    pub fn save_synced_list_at(
        &self,
        media_type: MediaType,
        items: &[Media],
        custom_lists: &[String],
        fetched_at: u64,
    ) -> Result<(), String> {
        let name = match media_type {
            MediaType::Anime => "synced_anime.json",
            MediaType::Manga => "synced_manga.json",
        };
        self.write_enveloped_with(self.dirs.cache().join(name), fetched_at, |w| {
            write_synced_list(w, items, custom_lists)
        })
    }

    /// Loads previously cached AniList list items + custom list names, rejecting mismatched versions.
    pub fn load_synced_list(&self, media_type: MediaType) -> Option<(Vec<Media>, Vec<String>)> {
        self.load_synced_list_with_meta(media_type)
            .map(|(items, names, _)| (items, names))
    }

    pub fn load_synced_list_with_meta(
        &self,
        media_type: MediaType,
    ) -> Option<(Vec<Media>, Vec<String>, u64)> {
        let name = match media_type {
            MediaType::Anime => "synced_anime.json",
            MediaType::Manga => "synced_manga.json",
        };
        let (fetched_at, (items, names)) =
            self.read_enveloped_with(self.dirs.cache().join(name), |n| {
                Some(parse_synced_list_node(n))
            })?;
        Some((items, names, fetched_at))
    }

    /// Persists a `Browse` page inside a versioned envelope and trims `cache/browse/` to 20 files.
    pub fn save_browse_page(
        &self,
        cache_key: &str,
        items: &[Media],
        info: PageInfo,
        fetched_at: u64,
    ) -> Result<(), String> {
        let dir = self.sub_cache_dir("browse");
        let path = dir.join(format!("p_{}.json", query_cache_hash(cache_key)));
        self.write_enveloped_with(path, fetched_at, |w| write_browse_page(w, items, info))?;
        let _ = sweep_dir_by_lru(&dir, unix_now_secs(), u64::MAX, BROWSE_DISK_MAX_FILES, 0);
        Ok(())
    }

    pub fn load_browse_page(&self, cache_key: &str) -> Option<(Vec<Media>, PageInfo, u64)> {
        let path = self
            .sub_cache_dir("browse")
            .join(format!("p_{}.json", query_cache_hash(cache_key)));
        let (fetched_at, (items, info)) =
            self.read_enveloped_with(path, |n| Some(parse_browse_page_node(n)))?;
        Some((items, info, fetched_at))
    }

    pub fn save_media_detail(
        &self,
        media_id: i32,
        data: &MediaDetailData,
        fetched_at: u64,
    ) -> Result<(), String> {
        let path = self
            .sub_cache_dir("detail")
            .join(format!("{media_id}.json"));
        self.write_enveloped_with(path, fetched_at, |w| write_media_detail(w, data))
    }

    pub fn load_media_detail(&self, media_id: i32) -> Option<(MediaDetailData, u64)> {
        let path = self
            .sub_cache_dir("detail")
            .join(format!("{media_id}.json"));
        let (fetched_at, data) =
            self.read_enveloped_with(path, |n| Some(parse_media_detail_node(n)))?;
        Some((data, fetched_at))
    }

    pub fn save_character_detail(
        &self,
        id: i32,
        data: &CharacterDetailData,
        fetched_at: u64,
    ) -> Result<(), String> {
        let path = self
            .sub_cache_dir("character")
            .join(format!("{id}.json"));
        self.write_enveloped_with(path, fetched_at, |w| write_character_detail(w, data))
    }

    pub fn load_character_detail(&self, id: i32) -> Option<(CharacterDetailData, u64)> {
        let path = self
            .sub_cache_dir("character")
            .join(format!("{id}.json"));
        let (fetched_at, data) =
            self.read_enveloped_with(path, |n| Some(parse_character_detail_node(n)))?;
        Some((data, fetched_at))
    }

    pub fn save_staff_detail(
        &self,
        id: i32,
        data: &StaffDetailData,
        fetched_at: u64,
    ) -> Result<(), String> {
        let path = self.sub_cache_dir("staff").join(format!("{id}.json"));
        self.write_enveloped_with(path, fetched_at, |w| write_staff_detail(w, data))
    }

    pub fn load_staff_detail(&self, id: i32) -> Option<(StaffDetailData, u64)> {
        let path = self.sub_cache_dir("staff").join(format!("{id}.json"));
        let (fetched_at, data) =
            self.read_enveloped_with(path, |n| Some(parse_staff_detail_node(n)))?;
        Some((data, fetched_at))
    }

    pub fn save_studio_detail(
        &self,
        cache_key: &str,
        data: &StudioDetailData,
        fetched_at: u64,
    ) -> Result<(), String> {
        let path = self
            .sub_cache_dir("studio")
            .join(format!("s_{}.json", query_cache_hash(cache_key)));
        self.write_enveloped_with(path, fetched_at, |w| write_studio_detail(w, data))
    }

    pub fn load_studio_detail(&self, cache_key: &str) -> Option<(StudioDetailData, u64)> {
        let path = self
            .sub_cache_dir("studio")
            .join(format!("s_{}.json", query_cache_hash(cache_key)));
        let (fetched_at, data) =
            self.read_enveloped_with(path, |n| Some(parse_studio_detail_node(n)))?;
        Some((data, fetched_at))
    }

    pub fn save_feed(&self, items: &[FeedItem], fetched_at: u64) -> Result<(), String> {
        self.write_enveloped_with(self.dirs.cache().join("feed.json"), fetched_at, |w| {
            write_feed(w, items)
        })
    }

    pub fn load_feed(&self) -> Option<(Vec<FeedItem>, u64)> {
        let (fetched_at, items) =
            self.read_enveloped_with(self.dirs.cache().join("feed.json"), |n| {
                Some(parse_feed_node(n))
            })?;
        Some((items, fetched_at))
    }

    /// Removes persisted account-specific list & feed files (`synced_anime.json`,
    /// `synced_manga.json`, `feed.json`), leaving `prefs.json` and unrelated cache files intact.
    pub fn delete_synced_lists(&self) -> io::Result<()> {
        for name in ["synced_anime.json", "synced_manga.json", "feed.json"] {
            let path = self.dirs.cache().join(name);
            if path.exists() {
                std::fs::remove_file(path)?;
            }
        }
        Ok(())
    }

    /// Clears all cached files inside `AppDirs::cache()`.
    pub fn clear_cache(&self) -> io::Result<()> {
        let dir = self.dirs.cache();
        if dir.exists() {
            std::fs::remove_dir_all(dir)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use crate::codec::{unwrap_cache_envelope, wrap_cache_envelope};
    use crate::model::{DensityChoice, ScoreFormat, ThemeChoice, TitleLang};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("animo-cache-{tag}-{}", std::process::id()))
    }

    #[test]
    fn settings_and_atomic_cache_round_trip_in_isolated_root() {
        let root = unique_temp_dir("roundtrip");
        let _ = std::fs::remove_dir_all(&root);

        let mut store = LocalStore::rooted(&root);
        let custom = Settings {
            title_lang: TitleLang::Native,
            score_format: ScoreFormat::Point5,
            theme: ThemeChoice::Dark,
            default_private: true,
            auto_start_date: false,
            auto_complete: true,
            density: DensityChoice::Compact,
            reduced_motion: true,
            week_starts_sunday: true,
            offline_read_only: true,
            notify_airing: false,
            notify_social: true,
            followers_only_feed: true,
            hide_spoilers_default: false,
            show_adult_content: true,
            anilist_client_id: "98765".to_owned(),
            custom_lists: Some(vec![crate::model::CustomList {
                name: "Favorites".to_owned(),
                is_public: true,
            }]),
        };
        store.save_settings(&custom).expect("save settings");
        let reloaded = LocalStore::rooted(&root).load_settings();
        assert_eq!(reloaded, custom);

        store
            .write_cache_json("browse_anime", r#"{"data":{"Page":{"media":[]}}}"#)
            .expect("write cache");
        assert!(store.read_cache_json("browse_anime").is_some());

        let sample = crate::fixtures::synthetic_media()
            .into_iter()
            .filter(|m| m.media_type == MediaType::Anime)
            .take(2)
            .collect::<Vec<_>>();
        let custom_names = vec!["Weekend Picks".to_owned()];
        store
            .save_synced_list(MediaType::Anime, &sample, &custom_names)
            .expect("save synced list");
        let (loaded, loaded_names) = store
            .load_synced_list(MediaType::Anime)
            .expect("load synced list");
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].id, sample[0].id);
        assert_eq!(loaded_names, custom_names);

        store
            .save_synced_list(MediaType::Manga, &sample, &custom_names)
            .expect("save synced manga");
        store.delete_synced_lists().expect("delete synced lists");
        assert!(store.load_synced_list(MediaType::Anime).is_none());
        assert!(store.load_synced_list(MediaType::Manga).is_none());
        assert!(store.read_cache_json("browse_anime").is_some());

        // Round-trip Browse & Detail envelopes.
        store
            .save_browse_page("k1", &sample, PageInfo::default(), 1_700_000_000)
            .expect("save browse");
        let (b_items, _, b_ts) = store.load_browse_page("k1").expect("load browse");
        assert_eq!(b_items.len(), 2);
        assert_eq!(b_ts, 1_700_000_000);

        let det = MediaDetailData {
            media_id: 101,
            hashtag: Some("#test".to_owned()),
            main_studio_id: Some(21),
            main_studio_name: Some("MAPPA".to_owned()),
            ..Default::default()
        };
        store
            .save_media_detail(101, &det, 1_700_000_123)
            .expect("save detail");
        let (d_loaded, d_ts) = store.load_media_detail(101).expect("load detail");
        assert_eq!(d_loaded.main_studio_name.as_deref(), Some("MAPPA"));
        assert_eq!(d_ts, 1_700_000_123);

        store.clear_cache().expect("clear cache");
        assert!(store.read_cache_json("browse_anime").is_none());
        assert!(store.load_browse_page("k1").is_none());
        assert!(store.load_media_detail(101).is_none());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn envelope_rejects_version_mismatch_and_swr_quota_gating_works() {
        let wrapped = wrap_cache_envelope(1_000, r#"{"hello":"world"}"#).expect("wrap");
        assert!(unwrap_cache_envelope(&wrapped, CACHE_ENVELOPE_VERSION).is_some());
        assert!(unwrap_cache_envelope(&wrapped, CACHE_ENVELOPE_VERSION + 1).is_none());
        assert!(unwrap_cache_envelope(r#"{"v":99,"fetched_at":1,"data":{}}"#, CACHE_ENVELOPE_VERSION).is_none());

        // Fresh inside TTL when quota is healthy.
        assert_eq!(
            evaluate_swr_refresh(1_000, 1_200, TTL_BROWSE_SECS, 50),
            RefreshDecision::Fresh
        );
        // Stale & quota > 15 -> Revalidate.
        assert_eq!(
            evaluate_swr_refresh(1_000, 1_000 + TTL_BROWSE_SECS, TTL_BROWSE_SECS, 40),
            RefreshDecision::Revalidate
        );
        // Stale & quota <= 15 -> ServeStale quietly.
        assert_eq!(
            evaluate_swr_refresh(1_000, 1_000 + TTL_BROWSE_SECS, TTL_BROWSE_SECS, 15),
            RefreshDecision::ServeStale
        );
        // Quota <= 2 -> Paused even if fresh or stale.
        assert_eq!(
            evaluate_swr_refresh(1_000, 1_100, TTL_BROWSE_SECS, 2),
            RefreshDecision::Paused
        );
        assert_eq!(detail_ttl_secs(Some(MediaStatus::Finished)), TTL_DETAIL_FINISHED_SECS);
        assert_eq!(detail_ttl_secs(Some(MediaStatus::Releasing)), TTL_DETAIL_RELEASING_SECS);
    }

    #[test]
    fn poster_url_hash_and_lru_sweep_evict_old_and_over_budget_files() {
        let root = unique_temp_dir("posters");
        let _ = std::fs::remove_dir_all(&root);
        let store = LocalStore::rooted(&root);

        let k1 = poster_cache_key(101, "https://example.com/a.jpg");
        let k2 = poster_cache_key(101, "https://example.com/b.jpg");
        assert_ne!(k1, k2);
        assert!(k1.starts_with("101_"));
        assert_eq!(k1.len(), "101_".len() + 8);

        let p1 = store.write_poster_bytes_for_url(101, "https://example.com/a.jpg", &[1u8; 40]).unwrap();
        let p2 = store.write_poster_bytes_for_url(102, "https://example.com/b.jpg", &[2u8; 40]).unwrap();
        let p3 = store.write_poster_bytes_for_url(103, "https://example.com/c.jpg", &[3u8; 40]).unwrap();

        let now = unix_now_secs();
        // Make p1 older than 30 days, p2 10 seconds old, p3 brand new.
        std::fs::OpenOptions::new().write(true).open(&p1).unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(now.saturating_sub(POSTER_CACHE_MAX_AGE_SECS + 10))).unwrap();
        std::fs::OpenOptions::new().write(true).open(&p2).unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(now.saturating_sub(10))).unwrap();
        std::fs::OpenOptions::new().write(true).open(&p3).unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(now)).unwrap();

        // Cap at 50 bytes (fits 1 file of 40 bytes) -> evicts expired p1 and older p2, keeps p3.
        let removed = store.sweep_poster_cache_with_limits(now, 50, 10, POSTER_CACHE_MAX_AGE_SECS);
        assert_eq!(removed, 2);
        assert!(!p1.exists());
        assert!(!p2.exists());
        assert!(p3.exists());

        let _ = std::fs::remove_dir_all(&root);
    }
}
