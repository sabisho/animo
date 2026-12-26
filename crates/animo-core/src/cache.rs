//! Native Rune persistence & cache layer using `rune_core::{dirs, prefs, fs}`.
//!
//! Zero `directories`, zero `tempfile`, zero `serde`.

use std::io;
use std::path::PathBuf;

use rune_core::dirs::AppDirs;
use rune_core::fs::write_atomic;
use rune_core::prefs::Prefs;

use crate::codec::{
    settings_from_json, settings_to_json, synced_list_from_json, synced_list_to_json,
};
use crate::model::{Media, MediaType, Settings};

/// Reverse-DNS application identifier used for OS config/cache directories.
pub const APP_ID: &str = "dev.sabisho.animo";

const PREFS_SETTINGS_KEY: &str = "animo_settings_json";

/// Manages platform directories, atomic settings (`Prefs`), and atomic JSON cache files.
pub struct LocalStore {
    dirs: AppDirs,
    prefs: Prefs,
}

impl LocalStore {
    /// Opens the user's real OS directories and `prefs.json` store (honouring `RUNE_DIRS_ROOT`).
    pub fn open_default() -> Option<Self> {
        let dirs = AppDirs::new(APP_ID)?;
        let prefs = Prefs::open(APP_ID);
        Some(Self { dirs, prefs })
    }

    /// Opens an isolated store rooted under `root` (used by tests and sandboxed runs).
    pub fn rooted(root: impl Into<PathBuf>) -> Self {
        let dirs = AppDirs::rooted(root, APP_ID);
        let prefs = Prefs::at(dirs.config().join("prefs.json"));
        Self { dirs, prefs }
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.dirs.cache().to_path_buf()
    }

    pub fn poster_cache_dir(&self) -> PathBuf {
        self.dirs.cache().join("posters")
    }

    /// Loads persisted [`Settings`] from `rune_core::prefs::Prefs`, falling back to defaults.
    pub fn load_settings(&self) -> Settings {
        self.prefs
            .get::<String>(PREFS_SETTINGS_KEY)
            .and_then(|raw| settings_from_json(&raw).ok())
            .unwrap_or_default()
    }

    /// Persists [`Settings`] atomically via `rune_core::prefs::Prefs` (`rune_json` encoded).
    pub fn save_settings(&mut self, settings: &Settings) -> Result<(), String> {
        let encoded = settings_to_json(settings).map_err(|e| e.to_string())?;
        self.prefs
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

    /// Atomically writes raw poster image bytes under `AppDirs::cache()/posters/<id>.img`.
    pub fn write_poster_bytes(&self, media_id: i32, bytes: &[u8]) -> io::Result<PathBuf> {
        self.write_named_image_bytes(&format!("{media_id}"), bytes)
    }

    /// Reads cached poster image bytes for `media_id`, if present on disk.
    pub fn read_poster_bytes(&self, media_id: i32) -> Option<Vec<u8>> {
        self.read_named_image_bytes(&format!("{media_id}"))
    }

    /// Atomically writes named image bytes (e.g. `avatar_42`) inside `AppDirs::cache()/posters/`.
    pub fn write_named_image_bytes(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let dir = self.poster_cache_dir();
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{name}.img"));
        write_atomic(&path, bytes)?;
        Ok(path)
    }

    /// Reads named image bytes from `AppDirs::cache()/posters/`, if present on disk.
    pub fn read_named_image_bytes(&self, name: &str) -> Option<Vec<u8>> {
        let path = self.poster_cache_dir().join(format!("{name}.img"));
        std::fs::read(path).ok()
    }

    /// Atomically persists synced AniList list items + custom list names for `media_type`.
    pub fn save_synced_list(
        &self,
        media_type: MediaType,
        items: &[Media],
        custom_lists: &[String],
    ) -> Result<(), String> {
        let name = match media_type {
            MediaType::Anime => "synced_anime",
            MediaType::Manga => "synced_manga",
        };
        let encoded = synced_list_to_json(items, custom_lists).map_err(|e| e.to_string())?;
        self.write_cache_json(name, &encoded)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Loads previously cached AniList list items + custom list names for `media_type`, if any.
    pub fn load_synced_list(&self, media_type: MediaType) -> Option<(Vec<Media>, Vec<String>)> {
        let name = match media_type {
            MediaType::Anime => "synced_anime",
            MediaType::Manga => "synced_manga",
        };
        let raw = self.read_cache_json(name)?;
        synced_list_from_json(&raw).ok()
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
    use crate::model::{DensityChoice, ScoreFormat, ThemeChoice, TitleLang};

    #[test]
    fn settings_and_atomic_cache_round_trip_in_isolated_root() {
        let root = std::env::temp_dir().join(format!("animo-store-test-{}", std::process::id()));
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

        store.clear_cache().expect("clear cache");
        assert!(store.read_cache_json("browse_anime").is_none());
        assert!(store.load_synced_list(MediaType::Anime).is_none());

        let _ = std::fs::remove_dir_all(&root);
    }
}
