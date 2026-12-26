//! Bounded LRU decoded image cache, persistent worker pool, and visible cover queue.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};

use animo_core::{ImageHttpClient, LocalStore, Route, entity_cache_key, poster_cache_key};
use animo_tls::NativeTlsConnector;

use super::bg::{BgEvent, BgQueue};
use super::AppHostState;

/// Maximum decoded poster covers kept resident in RAM (LRU eviction).
pub const COVER_IMAGE_LRU_CAP: usize = 100;

/// Maximum decoded character/staff portraits kept resident in RAM (LRU eviction).
pub const ENTITY_IMAGE_LRU_CAP: usize = 40;

/// Bounded LRU cache for decoded GPU images (no interior mutability; promote via [`touch`]).
pub struct LruCache<K, V> {
    cap: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn touch(&mut self, key: &K) {
        if self.map.contains_key(key) {
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                self.order.remove(pos);
            }
            self.order.push_back(key.clone());
        }
    }

    /// Inserts `(key, value)`, promoting it to MRU and returning the evicted LRU key if over cap.
    pub fn insert(&mut self, key: K, value: V) -> Option<K> {
        if let Some(pos) = self.order.iter().position(|k| k == &key) {
            self.order.remove(pos);
        }
        self.map.insert(key.clone(), value);
        self.order.push_back(key);
        if self.order.len() > self.cap
            && let Some(oldest) = self.order.pop_front()
        {
            self.map.remove(&oldest);
            return Some(oldest);
        }
        None
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }
}

/// Persistent `rune::task::serve` worker count for off-UI image decoding/fetching.
pub const IMAGE_WORKER_LANES: usize = 3;

pub(super) enum ImageJob {
    Avatar {
        viewer_id: i32,
        url: String,
        offline: bool,
        epoch: u64,
        epoch_ref: Arc<AtomicU64>,
        sender: BgQueue,
    },
    Entity {
        key: String,
        url: String,
        offline: bool,
        epoch: u64,
        epoch_ref: Arc<AtomicU64>,
        sender: BgQueue,
    },
    Cover {
        media_id: i32,
        url: String,
        offline: bool,
        epoch: u64,
        epoch_ref: Arc<AtomicU64>,
        sender: BgQueue,
    },
}

/// Bounded round-robin pool of persistent `rune::task::serve` workers preventing thread churn
/// when scrolling rapidly through large poster grids.
#[derive(Default)]
pub struct ImageWorkerPool {
    lanes: Vec<Sender<ImageJob>>,
    next_lane: usize,
}

impl ImageWorkerPool {
    fn ensure_started(&mut self) {
        if !self.lanes.is_empty() {
            return;
        }
        for idx in 0..IMAGE_WORKER_LANES {
            let (tx, rx) = mpsc::channel::<ImageJob>();
            let name = match idx {
                0 => "animo-img-0",
                1 => "animo-img-1",
                _ => "animo-img-2",
            };
            let started = rune::task::serve(name, rx, |job| {
                // Keep a single cache-only LocalStore (never reads/parses prefs.json) and reusable
                // keep-alive HTTP/TLS client alive across every job on this worker thread.
                thread_local! {
                    static WORKER_STORE: Option<LocalStore> = LocalStore::open_cache_default();
                    static WORKER_HTTP: ImageHttpClient =
                        ImageHttpClient::new(Arc::new(NativeTlsConnector));
                }
                WORKER_STORE.with(|store| {
                    WORKER_HTTP.with(|http| {
                    match job {
                        ImageJob::Avatar {
                            viewer_id,
                            url,
                            offline,
                            epoch,
                            epoch_ref,
                            sender,
                        } => {
                            let disk_key = entity_cache_key("avatar", viewer_id, &url);
                            if let Some(cached) =
                                store.as_ref().and_then(|st| st.read_named_image_bytes(&disk_key))
                            {
                                sender.send(BgEvent::AvatarBytesReady {
                                    epoch,
                                    bytes: cached,
                                });
                                return;
                            }
                            if offline {
                                sender.send(BgEvent::AvatarFailed { epoch });
                                return;
                            }
                            match http.fetch(&url) {
                                Ok(bytes) => {
                                    if epoch_ref.load(Ordering::Relaxed) == epoch
                                        && let Some(st) = store.as_ref()
                                    {
                                        let _ = st.write_named_image_bytes(&disk_key, &bytes);
                                    }
                                    sender.send(BgEvent::AvatarBytesReady { epoch, bytes });
                                }
                                Err(_) => sender.send(BgEvent::AvatarFailed { epoch }),
                            }
                        }
                        ImageJob::Entity {
                            key,
                            url,
                            offline,
                            epoch,
                            epoch_ref,
                            sender,
                        } => {
                            let disk_key = format!("{key}_{}", animo_core::short_url_hash(&url));
                            if let Some(cached) =
                                store.as_ref().and_then(|st| st.read_named_image_bytes(&disk_key))
                            {
                                sender.send(BgEvent::EntityImageBytesReady {
                                    key,
                                    epoch,
                                    bytes: cached,
                                });
                                return;
                            }
                            if offline {
                                sender.send(BgEvent::EntityImageFailed { key, epoch });
                                return;
                            }
                            match http.fetch(&url) {
                                Ok(bytes) => {
                                    if epoch_ref.load(Ordering::Relaxed) == epoch
                                        && let Some(st) = store.as_ref()
                                    {
                                        let _ = st.write_named_image_bytes(&disk_key, &bytes);
                                    }
                                    sender.send(BgEvent::EntityImageBytesReady {
                                        key,
                                        epoch,
                                        bytes,
                                    });
                                }
                                Err(_) => sender.send(BgEvent::EntityImageFailed { key, epoch }),
                            }
                        }
                        ImageJob::Cover {
                            media_id,
                            url,
                            offline,
                            epoch,
                            epoch_ref,
                            sender,
                        } => {
                            let disk_key = poster_cache_key(media_id, &url);
                            if let Some(cached) =
                                store.as_ref().and_then(|st| st.read_named_image_bytes(&disk_key))
                            {
                                sender.send(BgEvent::CoverBytesReady {
                                    media_id,
                                    epoch,
                                    bytes: cached,
                                });
                                return;
                            }
                            if offline {
                                sender.send(BgEvent::CoverFailed { media_id, epoch });
                                return;
                            }
                            match http.fetch(&url) {
                                Ok(bytes) => {
                                    if epoch_ref.load(Ordering::Relaxed) == epoch
                                        && let Some(st) = store.as_ref()
                                    {
                                        let _ = st.write_named_image_bytes(&disk_key, &bytes);
                                    }
                                    sender.send(BgEvent::CoverBytesReady {
                                        media_id,
                                        epoch,
                                        bytes,
                                    });
                                }
                                Err(_) => sender.send(BgEvent::CoverFailed { media_id, epoch }),
                            }
                        }
                    }
                    });
                });
                ControlFlow::Continue(())
            });
            if started.is_ok() {
                self.lanes.push(tx);
            }
        }
    }

    pub(super) fn enqueue(&mut self, job: ImageJob) {
        self.ensure_started();
        if self.lanes.is_empty() {
            return;
        }
        let idx = self.next_lane % self.lanes.len();
        self.next_lane = self.next_lane.wrapping_add(1);
        let _ = self.lanes[idx].send(job);
    }
}


/// Lightweight signature covering every state input read by [`queue_visible_covers`].
/// Lets `poll()` skip filtering/sorting `state.core.media` when nothing relevant changed.
fn compute_covers_signature(s: &AppHostState) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.core.nav.current.hash(&mut h);
    s.core.settings.offline_read_only.hash(&mut h);
    s.core.list_media_type.hash(&mut h);
    s.core.list_status.hash(&mut h);
    s.core.list_sort.hash(&mut h);
    s.core.list_page.hash(&mut h);
    s.core.list_query.hash(&mut h);
    s.core.browse_media_type.hash(&mut h);
    s.core.browse_filters.query.hash(&mut h);
    s.core.browse_filters.sort.hash(&mut h);
    s.core.browse_filters.genres.hash(&mut h);
    s.core.browse_filters.year.hash(&mut h);
    s.core.browse_filters.season.hash(&mut h);
    s.core.browse_filters.format.hash(&mut h);
    s.core.browse_filters.status.hash(&mut h);
    s.core.browse_filters.country.hash(&mut h);
    s.core.browse_filters.source.hash(&mut h);
    s.core.browse_filters.list_mode.hash(&mut h);
    s.core.browse_filters.licensed_only.hash(&mut h);
    s.core.browse_filters.min_score.hash(&mut h);
    s.core.browse_page.hash(&mut h);
    s.core.browse_live_active.hash(&mut h);
    s.core.browse_loading.hash(&mut h);
    s.core.studio_page.hash(&mut h);
    s.core.studio_sort.hash(&mut h);
    s.core.studio_main_only.hash(&mut h);
    s.core.stats_favs_page.hash(&mut h);
    s.core.detail_recs_page.hash(&mut h);
    s.core.media.len().hash(&mut h);
    s.core.browse_live_items.len().hash(&mut h);
    s.core.detail_cache.len().hash(&mut h);
    s.core.character_cache.len().hash(&mut h);
    s.core.staff_cache.len().hash(&mut h);
    s.core.studio_cache.len().hash(&mut h);
    s.ui.cache_epoch.load(Ordering::Relaxed).hash(&mut h);
    s.ui.cover_pending.len().hash(&mut h);
    s.ui.cover_images.len().hash(&mut h);
    s.ui.cover_attempted.len().hash(&mut h);
    s.ui.entity_pending.len().hash(&mut h);
    s.ui.entity_attempted.len().hash(&mut h);
    s.ui.viewer_avatar_pending.hash(&mut h);
    s.ui.viewer_avatar_attempted.hash(&mut h);
    match &s.core.auth_status {
        animo_core::AuthStatus::SignedIn {
            viewer_id,
            avatar_url,
            ..
        } => {
            1u8.hash(&mut h);
            viewer_id.hash(&mut h);
            avatar_url.hash(&mut h);
        }
        _ => 0u8.hash(&mut h),
    }
    h.finish()
}

/// Lazily loads up to 4 missing cover images for the currently visible route (plus viewer
/// avatar in Account) completely off the UI thread: checks the local disk cache on the worker
/// first, then falls back to HTTPS via `rune_http` + `animo-tls` and writes atomically there.
pub(super) fn queue_visible_covers(s: &mut AppHostState) {
    let sig = compute_covers_signature(s);
    if sig == s.ui.last_covers_sig {
        return;
    }
    s.ui.last_covers_sig = sig;
    let offline = s.core.settings.offline_read_only;
    if s.ui.viewer_avatar.is_none()
        && !s.ui.viewer_avatar_pending
        && !s.ui.viewer_avatar_attempted
        && let animo_core::AuthStatus::SignedIn {
            viewer_id,
            avatar_url: Some(url),
            ..
        } = s.core.auth_status.clone()
    {
        s.ui.viewer_avatar_pending = true;
        s.ui.viewer_avatar_attempted = true;
        let sender = s.ui.bg.clone();
        let epoch_ref = s.ui.cache_epoch.clone();
        let my_epoch = epoch_ref.load(Ordering::Relaxed);
        s.ui.img_pool.enqueue(ImageJob::Avatar {
            viewer_id,
            url,
            offline,
            epoch: my_epoch,
            epoch_ref,
            sender,
        });
    }
    if s.ui.cover_pending.len() >= 4 {
        return;
    }
    let targets: Vec<(i32, String)> = match s.core.nav.current {
        Route::MyList => s
            .core
            .current_list_page_items()
            .0
            .into_iter()
            .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
            .collect(),
        Route::Browse => s
            .core
            .current_browse_page_items()
            .0
            .into_iter()
            .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
            .collect(),
        Route::Detail { media_id } => {
            let mut list = Vec::new();
            if let Some(m) = s.core.find_media(media_id) {
                let mt = m.media_type;
                if let Some(u) = &m.cover_url {
                    list.push((m.id, u.clone()));
                }
                let all_recs: Vec<_> = if let Some(d) = s.core.detail_cache.get(&media_id)
                    && !d.recommendations.is_empty()
                {
                    d.recommendations.iter().collect()
                } else if media_id > 1000 {
                    Vec::new()
                } else {
                    s.core
                        .media
                        .iter()
                        .filter(|r| r.media_type == mt && r.id != media_id)
                        .collect()
                };
                let (recs, _) = animo_core::paginate_slice(
                    all_recs,
                    s.core.detail_recs_page,
                    animo_core::RECS_PER_PAGE,
                );
                for rec in recs {
                    if let Some(u) = &rec.cover_url {
                        list.push((rec.id, u.clone()));
                    }
                }
            }
            list
        }
        Route::Studio { id } => {
            let cache_key = s.core.studio_cache_key(id, s.core.studio_page);
            if let Some(live) = s.core.studio_cache.get(&cache_key) {
                live.media
                    .iter()
                    .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
                    .collect()
            } else if let Some(st) = s.core.find_studio(id) {
                let (works, _) = animo_core::paginate_slice(
                    s.core.media_for_studio(&st.name),
                    s.core.studio_page,
                    animo_core::STUDIO_PER_PAGE,
                );
                works
                    .into_iter()
                    .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
                    .collect()
            } else {
                Vec::new()
            }
        }
        Route::Stats => {
            let all_favs: Vec<_> = s.core.media.iter().filter(|m| m.is_favourite).collect();
            let (favs, _) = animo_core::paginate_slice(
                all_favs,
                s.core.stats_favs_page,
                animo_core::FAVS_PER_PAGE,
            );
            favs.into_iter()
                .filter_map(|m| m.cover_url.clone().map(|u| (m.id, u)))
                .collect()
        }
        Route::Character { id } => s
            .core
            .character_cache
            .get(&id)
            .map(|ch| {
                ch.appearances
                    .iter()
                    .filter_map(|a| a.media.cover_url.clone().map(|u| (a.media.id, u)))
                    .collect()
            })
            .unwrap_or_default(),
        Route::Staff { id } => s
            .core
            .staff_cache
            .get(&id)
            .map(|st| {
                st.voiced_characters
                    .iter()
                    .filter_map(|v| v.media.cover_url.clone().map(|u| (v.media.id, u)))
                    .chain(
                        st.production_credits
                            .iter()
                            .filter_map(|p| p.media.cover_url.clone().map(|u| (p.media.id, u))),
                    )
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };

    let entity_targets: Vec<(String, String)> = match s.core.nav.current {
        Route::Character { id } => s
            .core
            .character_cache
            .get(&id)
            .and_then(|c| c.image_url.clone().map(|u| vec![(format!("char_{id}"), u)]))
            .unwrap_or_default(),
        Route::Staff { id } => s
            .core
            .staff_cache
            .get(&id)
            .and_then(|st| st.image_url.clone().map(|u| vec![(format!("staff_{id}"), u)]))
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    for (key, url) in entity_targets {
        if s.ui.entity_images.contains_key(&key) {
            s.ui.entity_images.touch(&key);
            continue;
        }
        if s.ui.entity_pending.contains(&key) || s.ui.entity_attempted.contains(&key) {
            continue;
        }
        s.ui.entity_pending.insert(key.clone());
        s.ui.entity_attempted.insert(key.clone());
        let sender = s.ui.bg.clone();
        let epoch_ref = s.ui.cache_epoch.clone();
        let my_epoch = epoch_ref.load(Ordering::Relaxed);
        s.ui.img_pool.enqueue(ImageJob::Entity {
            key,
            url,
            offline,
            epoch: my_epoch,
            epoch_ref,
            sender,
        });
    }

    for (media_id, url) in targets {
        if s.ui.cover_images.contains_key(&media_id) {
            s.ui.cover_images.touch(&media_id);
            continue;
        }
        if s.ui.cover_pending.contains(&media_id) || s.ui.cover_attempted.contains(&media_id) {
            continue;
        }
        if s.ui.cover_pending.len() >= 4 {
            break;
        }
        s.ui.cover_pending.insert(media_id);
        s.ui.cover_attempted.insert(media_id);
        let sender = s.ui.bg.clone();
        let epoch_ref = s.ui.cache_epoch.clone();
        let my_epoch = epoch_ref.load(Ordering::Relaxed);
        s.ui.img_pool.enqueue(ImageJob::Cover {
            media_id,
            url,
            offline,
            epoch: my_epoch,
            epoch_ref,
            sender,
        });
    }
}

