//! Coalesced serial off-UI disk writer for settings and library lists.

use std::ops::ControlFlow;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use animo_core::{AppState, LocalStore, Media, MediaType, Settings};

/// Quiet window before coalesced dirty list/settings writes flush to disk.
pub const DISK_FLUSH_DEBOUNCE_SECS: f64 = 2.0;

/// Maximum time dirty writes may be postponed during continuous edit bursts.
pub const DISK_FLUSH_MAX_WAIT_SECS: f64 = 10.0;

/// Serialized off-UI disk write jobs executed strictly in order via `rune::task::serve`.
enum DiskIoJob {
    SaveSettings(Settings),
    SaveSyncedList {
        media_type: MediaType,
        items: Vec<Media>,
        custom_list_names: Vec<String>,
    },
    DeleteSyncedLists,
    ClearCache,
    Drain(Sender<()>),
}

/// Lazy handle to the single `rune::task::serve` disk-persistence worker thread with
/// dirty-flag write coalescing (`DISK_FLUSH_DEBOUNCE_SECS` quiet window + immediate `Drop` flush).
///
/// Crucially, marking a list dirty sets only a boolean flag (`dirty_anime` / `dirty_manga`) so
/// rapid mutations (`+1 EP` bursts) perform **zero** `Vec<Media>` cloning until the quiet window
/// expires and a single snapshot is handed off to the background writer (and freed there).
#[derive(Default)]
pub struct DiskIoQueue {
    tx: Option<Sender<DiskIoJob>>,
    #[cfg(test)]
    test_root: Option<std::path::PathBuf>,
    pub dirty_settings: Option<Settings>,
    pub dirty_anime: bool,
    pub dirty_manga: bool,
    dirty_first_secs: Option<f64>,
    dirty_deadline_secs: Option<f64>,
    #[cfg(test)]
    pub flushed_jobs_count: usize,
}

impl DiskIoQueue {
    #[cfg(test)]
    pub fn rooted(root: std::path::PathBuf) -> Self {
        let mut q = Self::default();
        q.test_root = Some(root);
        q
    }

    fn ensure_started(&mut self) -> Option<&Sender<DiskIoJob>> {
        if self.tx.is_none() {
            let (tx, rx) = mpsc::channel::<DiskIoJob>();
            #[cfg(test)]
            let test_root = self.test_root.clone();
            let mut store_opt: Option<LocalStore> = None;
            let started = rune::task::serve("animo-disk-io", rx, move |job| {
                if let DiskIoJob::Drain(ack) = job {
                    let _ = ack.send(());
                    return ControlFlow::Break(());
                }
                // Keep one LocalStore alive inside this serial worker so prefs.json is not
                // re-read/re-parsed on every save.
                let store = match &mut store_opt {
                    Some(st) => st,
                    None => {
                        #[cfg(test)]
                        let opened = test_root
                            .as_ref()
                            .map(LocalStore::rooted)
                            .or_else(LocalStore::open_default);
                        #[cfg(not(test))]
                        let opened = LocalStore::open_default();
                        store_opt = opened;
                        match &mut store_opt {
                            Some(st) => st,
                            None => return ControlFlow::Continue(()),
                        }
                    }
                };
                match job {
                    DiskIoJob::SaveSettings(settings) => {
                        let _ = store.save_settings(&settings);
                    }
                    DiskIoJob::SaveSyncedList {
                        media_type,
                        items,
                        custom_list_names,
                    } => {
                        let _ = store.save_synced_list(media_type, &items, &custom_list_names);
                    }
                    DiskIoJob::DeleteSyncedLists => {
                        let _ = store.delete_synced_lists();
                    }
                    DiskIoJob::ClearCache => {
                        let _ = store.clear_cache();
                    }
                    DiskIoJob::Drain(_) => unreachable!(),
                }
                ControlFlow::Continue(())
            });
            if started.is_ok() {
                self.tx = Some(tx);
            }
        }
        self.tx.as_ref()
    }

    fn enqueue(&mut self, job: DiskIoJob) {
        #[cfg(test)]
        if self.test_root.is_none() {
            let _ = &job;
            self.flushed_jobs_count += 1;
            return;
        }
        if let Some(tx) = self.ensure_started() {
            let _ = tx.send(job);
        }
    }

    /// Synchronously drains all queued writes on the worker thread before shutdown.
    pub fn drain(&mut self) {
        if let Some(tx) = self.tx.take() {
            let (ack_tx, ack_rx) = mpsc::channel();
            if tx.send(DiskIoJob::Drain(ack_tx)).is_ok() {
                let _ = ack_rx.recv_timeout(Duration::from_secs(5));
            }
        }
    }

    pub fn has_dirty(&self) -> bool {
        self.dirty_settings.is_some() || self.dirty_anime || self.dirty_manga
    }

    pub fn remaining_debounce(&self, now_secs: f64) -> Option<Duration> {
        let deadline = self.dirty_deadline_secs?;
        if !self.has_dirty() {
            return None;
        }
        let rem = (deadline - now_secs).max(0.0);
        Some(Duration::from_secs_f64(rem))
    }

    fn bump_deadline(&mut self, now_secs: Option<f64>) {
        let Some(now) = now_secs else {
            // Defer deadline anchoring until the first real `poll(now)` timestamp arrives.
            return;
        };
        let first = *self.dirty_first_secs.get_or_insert(now);
        self.dirty_deadline_secs =
            Some((now + DISK_FLUSH_DEBOUNCE_SECS).min(first + DISK_FLUSH_MAX_WAIT_SECS));
    }

    pub fn mark_settings_dirty(&mut self, settings: Settings, now_secs: f64) {
        self.dirty_settings = Some(settings);
        self.bump_deadline(Some(now_secs));
    }

    pub fn mark_settings_dirty_opt(&mut self, settings: Settings, now_secs: Option<f64>) {
        self.dirty_settings = Some(settings);
        self.bump_deadline(now_secs);
    }

    pub fn mark_list_dirty(&mut self, media_type: MediaType, now_secs: f64) {
        match media_type {
            MediaType::Anime => self.dirty_anime = true,
            MediaType::Manga => self.dirty_manga = true,
        }
        self.bump_deadline(Some(now_secs));
    }

    pub fn mark_list_dirty_opt(&mut self, media_type: MediaType, now_secs: Option<f64>) {
        match media_type {
            MediaType::Anime => self.dirty_anime = true,
            MediaType::Manga => self.dirty_manga = true,
        }
        self.bump_deadline(now_secs);
    }

    pub fn drop_pending_lists(&mut self) {
        self.dirty_anime = false;
        self.dirty_manga = false;
        if self.dirty_settings.is_none() {
            self.dirty_first_secs = None;
            self.dirty_deadline_secs = None;
        }
    }

    /// Flushes dirty entries if `now_secs >= dirty_deadline_secs`. Returns `true` if flushed.
    pub fn flush_if_due(&mut self, core: &AppState, now_secs: f64) -> bool {
        if !self.has_dirty() {
            self.dirty_first_secs = None;
            self.dirty_deadline_secs = None;
            return false;
        }
        if self.dirty_deadline_secs.is_none() {
            self.bump_deadline(Some(now_secs));
            return false;
        }
        if let Some(deadline) = self.dirty_deadline_secs
            && now_secs >= deadline
        {
            self.flush_now(core);
            return true;
        }
        false
    }

    /// Immediately snapshots and enqueues all dirty settings and library-only list flags in order.
    pub fn flush_now(&mut self, core: &AppState) {
        self.dirty_first_secs = None;
        self.dirty_deadline_secs = None;
        if let Some(settings) = self.dirty_settings.take() {
            self.enqueue(DiskIoJob::SaveSettings(settings));
        }
        if self.dirty_anime || self.dirty_manga {
            let resolve_custom_lists = |mt: MediaType| -> Vec<String> {
                let per_type = match mt {
                    MediaType::Anime => core.anime_custom_lists.as_ref(),
                    MediaType::Manga => core.manga_custom_lists.as_ref(),
                };
                per_type
                    .cloned()
                    .unwrap_or_else(|| core.custom_lists.iter().map(|l| l.name.clone()).collect())
            };
            let both = self.dirty_anime && self.dirty_manga;
            if both {
                self.dirty_anime = false;
                self.dirty_manga = false;
                let anime_items: Vec<Media> = core
                    .media
                    .iter()
                    .filter(|m| {
                        m.media_type == MediaType::Anime
                            && (m.list_entry.is_some() || m.is_favourite)
                    })
                    .cloned()
                    .collect();
                let manga_items: Vec<Media> = core
                    .media
                    .iter()
                    .filter(|m| {
                        m.media_type == MediaType::Manga
                            && (m.list_entry.is_some() || m.is_favourite)
                    })
                    .cloned()
                    .collect();
                self.enqueue(DiskIoJob::SaveSyncedList {
                    media_type: MediaType::Anime,
                    items: anime_items,
                    custom_list_names: resolve_custom_lists(MediaType::Anime),
                });
                self.enqueue(DiskIoJob::SaveSyncedList {
                    media_type: MediaType::Manga,
                    items: manga_items,
                    custom_list_names: resolve_custom_lists(MediaType::Manga),
                });
            } else {
                let mt = if self.dirty_anime {
                    self.dirty_anime = false;
                    MediaType::Anime
                } else {
                    self.dirty_manga = false;
                    MediaType::Manga
                };
                let custom_list_names = resolve_custom_lists(mt);
                let items: Vec<Media> = core
                    .media
                    .iter()
                    .filter(|m| {
                        m.media_type == mt && (m.list_entry.is_some() || m.is_favourite)
                    })
                    .cloned()
                    .collect();
                self.enqueue(DiskIoJob::SaveSyncedList {
                    media_type: mt,
                    items,
                    custom_list_names,
                });
            }
        }
    }

    pub fn delete_synced_lists(&mut self) {
        self.drop_pending_lists();
        self.enqueue(DiskIoJob::DeleteSyncedLists);
    }

    pub fn clear_cache(&mut self) {
        self.drop_pending_lists();
        self.enqueue(DiskIoJob::ClearCache);
    }
}

impl Drop for DiskIoQueue {
    fn drop(&mut self) {
        if let Some(settings) = self.dirty_settings.take() {
            self.enqueue(DiskIoJob::SaveSettings(settings));
        }
        self.drain();
    }
}

