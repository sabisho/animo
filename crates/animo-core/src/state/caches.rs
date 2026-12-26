//! Bounded LRU cache helpers shared by all five in-memory `AppState` caches.

use std::collections::{BTreeMap, VecDeque};

use crate::model::{
    CharacterDetailData, Media, MediaDetailData, PageInfo, StaffDetailData, StudioDetailData,
};
use crate::state::{AppState, BROWSE_CACHE_MAX_ENTRIES, DETAIL_CACHE_MAX_ENTRIES};

/// Removes `key` from `order` if present so it can be re-pushed as MRU.
pub(crate) fn lru_remove_key<K: Eq>(order: &mut VecDeque<K>, key: &K) {
    if let Some(pos) = order.iter().position(|k| k == key) {
        order.remove(pos);
    }
}

/// Inserts `(key, value)` into `(map, order)` with bounded LRU eviction.
pub(crate) fn lru_insert<K: Ord + Clone, V>(
    map: &mut BTreeMap<K, V>,
    order: &mut VecDeque<K>,
    cap: usize,
    key: K,
    value: V,
) {
    lru_remove_key(order, &key);
    map.insert(key.clone(), value);
    order.push_back(key);
    while order.len() > cap {
        if let Some(oldest) = order.pop_front() {
            map.remove(&oldest);
        }
    }
}

/// Looks up `key` in `(map, order)`, promotes it to MRU, and returns a cloned value.
pub(crate) fn lru_get_cloned<K: Ord + Clone, V: Clone>(
    map: &BTreeMap<K, V>,
    order: &mut VecDeque<K>,
    key: &K,
) -> Option<V> {
    let val = map.get(key).cloned()?;
    lru_remove_key(order, key);
    order.push_back(key.clone());
    Some(val)
}

impl AppState {
    pub fn studio_cache_key(&self, id: i32, page: u32) -> String {
        format!(
            "studio|{id}|p{}|{:?}|m{}",
            page.max(1),
            self.studio_sort,
            u8::from(self.studio_main_only)
        )
    }

    pub fn studio_cache_insert(&mut self, key: String, data: StudioDetailData) {
        lru_insert(
            &mut self.studio_cache,
            &mut self.studio_cache_order,
            DETAIL_CACHE_MAX_ENTRIES,
            key,
            data,
        );
    }

    pub fn character_cache_insert(&mut self, id: i32, data: CharacterDetailData) {
        lru_insert(
            &mut self.character_cache,
            &mut self.character_cache_order,
            DETAIL_CACHE_MAX_ENTRIES,
            id,
            data,
        );
    }

    pub fn staff_cache_insert(&mut self, id: i32, data: StaffDetailData) {
        lru_insert(
            &mut self.staff_cache,
            &mut self.staff_cache_order,
            DETAIL_CACHE_MAX_ENTRIES,
            id,
            data,
        );
    }

    /// Inserts a fetched [`MediaDetailData`] into the bounded LRU cache (`DETAIL_CACHE_MAX_ENTRIES`).
    pub fn detail_cache_insert(&mut self, media_id: i32, data: MediaDetailData) {
        lru_insert(
            &mut self.detail_cache,
            &mut self.detail_cache_order,
            DETAIL_CACHE_MAX_ENTRIES,
            media_id,
            data,
        );
    }

    /// Looks up a cached `Browse` page and promotes it to most-recently-used.
    pub fn browse_cache_get(&mut self, key: &str) -> Option<(Vec<Media>, PageInfo)> {
        lru_get_cloned(&self.browse_cache, &mut self.browse_cache_order, &key.to_owned())
    }

    /// Inserts a `Browse` page into the bounded LRU cache (`BROWSE_CACHE_MAX_ENTRIES`).
    pub fn browse_cache_insert(&mut self, key: String, items: Vec<Media>, info: PageInfo) {
        lru_insert(
            &mut self.browse_cache,
            &mut self.browse_cache_order,
            BROWSE_CACHE_MAX_ENTRIES,
            key,
            (items, info),
        );
    }
}
