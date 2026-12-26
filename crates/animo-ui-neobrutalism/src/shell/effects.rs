//! Effect execution bridge (`AppEffect` -> Rune tasks, `Latest`, `DiskIoQueue`, `ImageWorkerPool`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use animo_core::{
    AniListClient, ApiError, AppAction, AppEffect, BrowseFilters, CREDENTIAL_ACCOUNT,
    CREDENTIAL_SERVICE, DEFAULT_CLIENT_ID, LocalStore, MediaType, Overlay, RateLimitState,
    RefreshDecision, TTL_BROWSE_SECS, TTL_ENTITY_SECS, TTL_FEED_SECS, build_implicit_authorize_url,
    detail_ttl_secs, dispatch, evaluate_swr_refresh, execute_remote_mutation, unix_now_secs,
};
use animo_tls::NativeTlsConnector;
use neo_brutalism_rune::CalendarViewMode;
use rune::{TextEdit, Tx};

use super::bg::{
    BgEvent, BgQueue, BrowseFetchOutcome, SessionTokenCache, read_or_load_session_token,
    read_session_token,
};
use super::disk_io::DISK_FLUSH_DEBOUNCE_SECS;
use super::{AppHostState, CONTENT_SCROLL_KEY};
use crate::theme::focus_slot_key;

/// Shared Stale-While-Revalidate (SWR) off-UI worker spawner used by Media Detail, Character,
/// Staff, and Studio dossier fetches so cache lookup, quota gating, TLS setup, and disk
/// persistence live in one place.
#[allow(clippy::too_many_arguments)]
fn spawn_swr_fetch<T: Send + 'static>(
    task_name: &'static str,
    offline: bool,
    quota_rem: u32,
    ttl_secs: u64,
    epoch: u64,
    sender: BgQueue,
    token_cache: SessionTokenCache,
    load_disk: impl FnOnce(&LocalStore) -> Option<(T, u64)> + Send + 'static,
    save_disk: impl FnOnce(&LocalStore, &T, u64) -> Result<(), String> + Send + 'static,
    fetch_remote: impl FnOnce(&mut AniListClient, bool) -> Result<(T, RateLimitState), ApiError> + Send + 'static,
    make_loaded: impl Fn(u64, T, RateLimitState) -> BgEvent + Send + 'static,
    make_failed: impl FnOnce(u64, String) -> BgEvent + Send + 'static,
) {
    let _ = rune::task::spawn(task_name, move || {
        let store = LocalStore::open_cache_default();
        if let Some((cached, fetched_at)) = store.as_ref().and_then(load_disk) {
            let decision = evaluate_swr_refresh(fetched_at, unix_now_secs(), ttl_secs, quota_rem);
            sender.send(make_loaded(
                epoch,
                cached,
                RateLimitState {
                    remaining: quota_rem,
                    ..RateLimitState::default()
                },
            ));
            if offline
                || matches!(
                    decision,
                    RefreshDecision::Fresh
                        | RefreshDecision::ServeStale
                        | RefreshDecision::Paused
                )
            {
                return;
            }
        }
        let opt_token = read_session_token(&token_cache);
        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
        client.set_bearer_token(opt_token);
        match fetch_remote(&mut client, offline) {
            Ok((data, rate_limit)) => {
                if let Some(st) = store.as_ref() {
                    let _ = save_disk(st, &data, unix_now_secs());
                }
                sender.send(make_loaded(epoch, data, rate_limit));
            }
            Err(err) => {
                sender.send(make_failed(epoch, err.to_string()));
            }
        }
    });
}

impl AppHostState {
    /// Executes an [`AppAction`] through `animo-core` and applies all returned [`AppEffect`]s.
    pub fn dispatch_action(&mut self, action: AppAction, tx: &mut Tx) {
        if matches!(
            action,
            AppAction::NavigateTopLevel { .. }
                | AppAction::OpenDossier { .. }
                | AppAction::GoBack
        ) {
            self.ui.open_dropdown_id = None;
        }
        if let AppAction::OpenDossier { route, .. } = &action
            && *route != self.core.nav.current
        {
            self.ui.spoiler_tags_open = false;
            self.ui.char_spoiler_open = false;
            self.ui.open_review_idx = Some(0);
            self.ui.detail_score_hover = None;
        }
        if matches!(
            action,
            AppAction::JumpToBrowseGenre { .. }
                | AppAction::JumpToBrowseCountry { .. }
                | AppAction::JumpToBrowseSource { .. }
                | AppAction::ClearBrowseFilters
        ) {
            self.ui.browse_search_edit = TextEdit::new("");
        }
        if matches!(action, AppAction::OpenOverlay { .. } | AppAction::OpenEditEntry { .. }) {
            self.ui.open_dropdown_id = None;
            self.ui.edit_date_picker_open = None;
        }
        if matches!(action, AppAction::CloseOverlay) {
            self.ui.edit_date_picker_open = None;
            self.ui.open_dropdown_id = None;
        }
        let cancelled_sign_in = matches!(action, AppAction::CancelSignIn);
        if cancelled_sign_in {
            self.ui.session_epoch.fetch_add(1, Ordering::Release);
            if let Some(flag) = self.ui.oauth_cancel.take() {
                flag.store(true, Ordering::Release);
            }
        }
        let opened_edit = matches!(action, AppAction::OpenEditEntry { .. });
        let opened_catalog = matches!(
            action,
            AppAction::OpenOverlay {
                overlay: Overlay::CatalogSearch,
                ..
            }
        );
        let was_offline = self.core.settings.offline_read_only;
        for effect in dispatch(&mut self.core, action) {
            match effect {
                AppEffect::ScrollToY(y) => tx.scroll_to_y(CONTENT_SCROLL_KEY, y),
                AppEffect::RestoreFocus(slot) => tx.focus(focus_slot_key(slot), true),
                AppEffect::PersistSettings => {
                    let now = self.ui.last_poll_secs;
                    self.ui
                        .disk_io
                        .mark_settings_dirty_opt(self.core.settings.clone(), now);
                    if let Some(now_s) = now
                        && let Some(delay) = self.ui.disk_io.remaining_debounce(now_s)
                    {
                        tx.wake_after(delay);
                    } else {
                        tx.wake_after(Duration::from_secs_f64(DISK_FLUSH_DEBOUNCE_SECS));
                    }
                }
                AppEffect::PersistSyncedList { media_type } => {
                    let now = self.ui.last_poll_secs;
                    self.ui.disk_io.mark_list_dirty_opt(media_type, now);
                    if let Some(now_s) = now
                        && let Some(delay) = self.ui.disk_io.remaining_debounce(now_s)
                    {
                        tx.wake_after(delay);
                    } else {
                        tx.wake_after(Duration::from_secs_f64(DISK_FLUSH_DEBOUNCE_SECS));
                    }
                }
                AppEffect::ClearCache => {
                    self.ui.cache_epoch.fetch_add(1, Ordering::Relaxed);
                    self.core.browse_loading = false;
                    self.core.feed_loading = false;
                    self.ui.cover_images.clear();
                    self.ui.cover_pending.clear();
                    self.ui.cover_attempted.clear();
                    self.ui.entity_images.clear();
                    self.ui.entity_pending.clear();
                    self.ui.entity_attempted.clear();
                    self.ui.viewer_avatar = None;
                    self.ui.viewer_avatar_pending = false;
                    self.ui.viewer_avatar_attempted = false;
                    self.ui.disk_io.clear_cache();
                }
                AppEffect::DeleteSyncedLists => {
                    self.ui.cache_epoch.fetch_add(1, Ordering::Release);
                    self.ui.session_epoch.fetch_add(1, Ordering::Release);
                    self.ui.syncing = false;
                    self.ui.last_covers_sig = 0;
                    self.ui.edit_notes_edit = TextEdit::new("");
                    self.ui.feed_composer_edit = TextEdit::new("");
                    self.ui.custom_list_edit = TextEdit::new("");
                    self.ui.list_search_edit = TextEdit::new("");
                    self.ui.browse_search_edit = TextEdit::new("");
                    self.ui.catalog_search_edit = TextEdit::new("");
                    self.ui.cover_images.clear();
                    self.ui.cover_pending.clear();
                    self.ui.cover_attempted.clear();
                    self.ui.entity_images.clear();
                    self.ui.entity_pending.clear();
                    self.ui.entity_attempted.clear();
                    self.ui.disk_io.delete_synced_lists();
                }
                AppEffect::OpenExternalUrl(url) => {
                    if let Err(err) = tx.open_url_redacted(&url) {
                        self.core.push_toast(
                            "Could Not Open Browser",
                            err.to_string(),
                            animo_core::NoticeTone::Warning,
                            None,
                        );
                    }
                }
                AppEffect::StartLoopbackAuth => {
                    if let Some(prev) = self.ui.oauth_cancel.take() {
                        prev.store(true, Ordering::Release);
                    }
                    let cid = if self.core.settings.anilist_client_id.trim().is_empty() {
                        DEFAULT_CLIENT_ID
                    } else {
                        self.core.settings.anilist_client_id.trim()
                    };
                    // Use AniList's canonical Implicit Grant URL (no mismatched `redirect_uri` query).
                    let url = match build_implicit_authorize_url(cid) {
                        Ok(u) => u,
                        Err(msg) => {
                            let _ = dispatch(&mut self.core, AppAction::AuthFailed(msg));
                            continue;
                        }
                    };
                    let cancel = Arc::new(AtomicBool::new(false));
                    let session_epoch_ref = self.ui.session_epoch.clone();
                    let expected_epoch = session_epoch_ref.load(Ordering::Acquire);
                    if let Err(msg) = crate::oauth_server::spawn_loopback_listener(
                        self.ui.bg.clone(),
                        self.ui.token_cache.clone(),
                        self.ui.cred_lock.clone(),
                        self.core.settings.offline_read_only,
                        cancel.clone(),
                        session_epoch_ref,
                        expected_epoch,
                    ) {
                        let _ = dispatch(&mut self.core, AppAction::AuthFailed(msg));
                        continue;
                    }
                    self.ui.oauth_cancel = Some(cancel);
                    if let Err(err) = tx.open_url_redacted(&url) {
                        if let Some(flag) = self.ui.oauth_cancel.take() {
                            flag.store(true, Ordering::Release);
                        }
                        let _ = dispatch(
                            &mut self.core,
                            AppAction::AuthFailed(format!("Could not open browser: {err}")),
                        );
                    }
                }
                AppEffect::FetchBrowsePage {
                    cache_key,
                    media_type,
                    filters,
                    page,
                    per_page,
                } => {
                    let offline = self.core.settings.offline_read_only;
                    let show_adult = self.core.settings.show_adult_content;
                    let quota_rem = self.core.rate_limit.remaining;
                    let epoch = self.ui.cache_epoch.load(Ordering::Relaxed);
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let input: (String, MediaType, BrowseFilters, u32, u32, bool, bool, u32, u64) =
                        (
                            cache_key,
                            media_type,
                            filters,
                            page,
                            per_page,
                            show_adult,
                            offline,
                            quota_rem,
                            epoch,
                        );
                    self.ui.browse_latest.request(
                        input,
                        move |(
                            cache_key,
                            media_type,
                            filters,
                            page,
                            per_page,
                            show_adult,
                            offline,
                            quota_rem,
                            epoch,
                        )| {
                            let store = LocalStore::open_cache_default();
                            let now = unix_now_secs();
                            if let Some((items, page_info, fetched_at)) =
                                store.as_ref().and_then(|st| st.load_browse_page(&cache_key))
                            {
                                let decision = evaluate_swr_refresh(
                                    fetched_at,
                                    now,
                                    TTL_BROWSE_SECS,
                                    quota_rem,
                                );
                                if offline
                                    || matches!(
                                        decision,
                                        RefreshDecision::Fresh
                                            | RefreshDecision::ServeStale
                                            | RefreshDecision::Paused
                                    )
                                {
                                    return BrowseFetchOutcome::Loaded {
                                        epoch,
                                        cache_key,
                                        items,
                                        page_info,
                                        rate_limit: RateLimitState {
                                            remaining: quota_rem,
                                            ..RateLimitState::default()
                                        },
                                    };
                                }
                                sender.send(BgEvent::BrowseCached {
                                    epoch,
                                    cache_key: cache_key.clone(),
                                    items,
                                    page_info,
                                });
                            }
                            let opt_token = read_session_token(&token_cache);
                            let mut client =
                                AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                            client.set_bearer_token(opt_token);
                            match client.fetch_browse_page(
                                media_type, &filters, page, per_page, show_adult, offline,
                            ) {
                                Ok((items, page_info, rate_limit)) => {
                                    if let Some(st) = store.as_ref() {
                                        let _ = st.save_browse_page(
                                            &cache_key,
                                            &items,
                                            page_info,
                                            unix_now_secs(),
                                        );
                                    }
                                    BrowseFetchOutcome::Loaded {
                                        epoch,
                                        cache_key,
                                        items,
                                        page_info,
                                        rate_limit,
                                    }
                                }
                                Err(err) => BrowseFetchOutcome::Failed {
                                    epoch,
                                    cache_key,
                                    message: err.to_string(),
                                },
                            }
                        },
                    );
                }
                AppEffect::FetchMediaDetail { media_id } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let media_status = self.core.find_media(media_id).map(|m| m.status);
                    let epoch = self.ui.cache_epoch.load(Ordering::Relaxed);
                    spawn_swr_fetch(
                        "animo-media-detail",
                        offline,
                        quota_rem,
                        detail_ttl_secs(media_status),
                        epoch,
                        self.ui.bg.clone(),
                        self.ui.token_cache.clone(),
                        move |st| st.load_media_detail(media_id),
                        move |st, data, ts| st.save_media_detail(media_id, data, ts),
                        move |c, off| c.fetch_media_detail(media_id, off),
                        move |ep, data, rate_limit| BgEvent::MediaDetailLoaded {
                            epoch: ep,
                            media_id,
                            data,
                            rate_limit,
                        },
                        move |ep, message| BgEvent::MediaDetailFailed {
                            epoch: ep,
                            media_id,
                            message,
                        },
                    );
                }
                AppEffect::FetchCharacterDetail { id } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let epoch = self.ui.cache_epoch.load(Ordering::Relaxed);
                    spawn_swr_fetch(
                        "animo-character-detail",
                        offline,
                        quota_rem,
                        TTL_ENTITY_SECS,
                        epoch,
                        self.ui.bg.clone(),
                        self.ui.token_cache.clone(),
                        move |st| st.load_character_detail(id),
                        move |st, data, ts| st.save_character_detail(id, data, ts),
                        move |c, off| c.fetch_character_detail(id, off),
                        move |ep, data, rate_limit| BgEvent::CharacterDetailLoaded {
                            epoch: ep,
                            id,
                            data,
                            rate_limit,
                        },
                        move |ep, message| BgEvent::CharacterDetailFailed {
                            epoch: ep,
                            id,
                            message,
                        },
                    );
                }
                AppEffect::FetchStaffDetail { id } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let epoch = self.ui.cache_epoch.load(Ordering::Relaxed);
                    spawn_swr_fetch(
                        "animo-staff-detail",
                        offline,
                        quota_rem,
                        TTL_ENTITY_SECS,
                        epoch,
                        self.ui.bg.clone(),
                        self.ui.token_cache.clone(),
                        move |st| st.load_staff_detail(id),
                        move |st, data, ts| st.save_staff_detail(id, data, ts),
                        move |c, off| c.fetch_staff_detail(id, off),
                        move |ep, data, rate_limit| BgEvent::StaffDetailLoaded {
                            epoch: ep,
                            id,
                            data,
                            rate_limit,
                        },
                        move |ep, message| BgEvent::StaffDetailFailed {
                            epoch: ep,
                            id,
                            message,
                        },
                    );
                }
                AppEffect::FetchStudioDetail {
                    cache_key,
                    id,
                    page,
                    sort,
                    main_only,
                } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let epoch = self.ui.cache_epoch.load(Ordering::Relaxed);
                    let load_key = cache_key.clone();
                    let save_key = cache_key.clone();
                    let loaded_key = cache_key.clone();
                    spawn_swr_fetch(
                        "animo-studio-detail",
                        offline,
                        quota_rem,
                        TTL_ENTITY_SECS,
                        epoch,
                        self.ui.bg.clone(),
                        self.ui.token_cache.clone(),
                        move |st| st.load_studio_detail(&load_key),
                        move |st, data, ts| st.save_studio_detail(&save_key, data, ts),
                        move |c, off| {
                            c.fetch_studio_detail(
                                id,
                                page,
                                animo_core::STUDIO_PER_PAGE,
                                sort,
                                main_only,
                                off,
                            )
                        },
                        move |ep, data, rate_limit| BgEvent::StudioDetailLoaded {
                            epoch: ep,
                            cache_key: loaded_key.clone(),
                            id,
                            data,
                            rate_limit,
                        },
                        move |ep, message| BgEvent::StudioDetailFailed {
                            epoch: ep,
                            id,
                            cache_key,
                            message,
                        },
                    );
                }
                AppEffect::FetchFeed {
                    viewer_id,
                    title_lang,
                } => {
                    let offline = self.core.settings.offline_read_only;
                    let quota_rem = self.core.rate_limit.remaining;
                    let epoch = self.ui.cache_epoch.load(Ordering::Relaxed);
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-fetch-feed", move || {
                        let store = LocalStore::open_cache_default();
                        if let Some((cached, fetched_at)) =
                            store.as_ref().and_then(|st| st.load_feed())
                        {
                            let decision = evaluate_swr_refresh(
                                fetched_at,
                                unix_now_secs(),
                                TTL_FEED_SECS,
                                quota_rem,
                            );
                            sender.send(BgEvent::FeedLoaded {
                                epoch,
                                items: cached,
                                rate_limit: RateLimitState {
                                    remaining: quota_rem,
                                    ..RateLimitState::default()
                                },
                            });
                            if offline
                                || matches!(
                                    decision,
                                    RefreshDecision::Fresh
                                        | RefreshDecision::ServeStale
                                        | RefreshDecision::Paused
                                )
                            {
                                return;
                            }
                        }
                        let opt_token = match read_or_load_session_token(&token_cache) {
                            Ok(tok) => tok,
                            Err(msg) => {
                                sender.send(BgEvent::FeedFailed {
                                    epoch,
                                    message: msg,
                                });
                                return;
                            }
                        };
                        let Some(token) = opt_token else {
                            sender.send(BgEvent::FeedFailed {
                                epoch,
                                message: "Sign in to load your AniList feed.".to_owned(),
                            });
                            return;
                        };
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token));
                        match client.fetch_feed(viewer_id, title_lang, offline) {
                            Ok((items, rate_limit)) => {
                                if let Some(st) = store.as_ref() {
                                    let _ = st.save_feed(&items, unix_now_secs());
                                }
                                sender.send(BgEvent::FeedLoaded {
                                    epoch,
                                    items,
                                    rate_limit,
                                });
                            }
                            Err(err) => {
                                sender.send(BgEvent::FeedFailed {
                                    epoch,
                                    message: err.to_string(),
                                });
                            }
                        }
                    });
                }
                AppEffect::SyncAccountData { viewer_id } => {
                    self.ui.syncing = true;
                    let offline = self.core.settings.offline_read_only;
                    let epoch = self.ui.cache_epoch.load(Ordering::Relaxed);
                    let session_epoch = self.ui.session_epoch.load(Ordering::Relaxed);
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-sync-lists", move || {
                        let token = match read_or_load_session_token(&token_cache) {
                            Ok(Some(t)) => t,
                            Ok(None) => {
                                sender.send(BgEvent::SyncFailed {
                                    session_epoch,
                                    message: "No stored token found in OS vault.".to_owned(),
                                    unauthorized: true,
                                });
                                sender.send(BgEvent::SyncFinished { session_epoch });
                                return;
                            }
                            Err(msg) => {
                                let unauth = !msg.starts_with("OS vault error:");
                                sender.send(BgEvent::SyncFailed {
                                    session_epoch,
                                    message: msg,
                                    unauthorized: unauth,
                                });
                                sender.send(BgEvent::SyncFinished { session_epoch });
                                return;
                            }
                        };
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token));
                        for mt in [MediaType::Anime, MediaType::Manga] {
                            match client.fetch_media_list_collection(viewer_id, mt, offline) {
                                Ok((items, custom_list_names, rate_limit)) => {
                                    sender.send(BgEvent::ListSynced {
                                        epoch,
                                        media_type: mt,
                                        items,
                                        custom_list_names,
                                        rate_limit,
                                        from_cache: false,
                                    });
                                }
                                Err(err) => {
                                    let unauthorized = matches!(err, ApiError::Unauthorized);
                                    sender.send(BgEvent::SyncFailed {
                                        session_epoch,
                                        message: err.to_string(),
                                        unauthorized,
                                    });
                                    break;
                                }
                            }
                        }
                        sender.send(BgEvent::SyncFinished { session_epoch });
                    });
                }
                AppEffect::ExecuteMutation(mutation) => {
                    let offline = self.core.settings.offline_read_only;
                    let session_epoch = self.ui.session_epoch.load(Ordering::Relaxed);
                    let sender = self.ui.bg.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let _ = rune::task::spawn("animo-mutation", move || {
                        let token = match read_or_load_session_token(&token_cache) {
                            Ok(Some(t)) => t,
                            Ok(None) => {
                                sender.send(BgEvent::MutationFailed {
                                    session_epoch,
                                    mutation,
                                    message: "Sign in to sync changes with AniList.".to_owned(),
                                    unauthorized: true,
                                });
                                return;
                            }
                            Err(msg) => {
                                let unauth = !msg.starts_with("OS vault error:");
                                sender.send(BgEvent::MutationFailed {
                                    session_epoch,
                                    mutation,
                                    message: msg,
                                    unauthorized: unauth,
                                });
                                return;
                            }
                        };
                        let mut client = AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token));
                        match execute_remote_mutation(&mut client, &mutation, offline) {
                            Ok(result) => {
                                sender.send(BgEvent::MutationSucceeded {
                                    session_epoch,
                                    result,
                                });
                            }
                            Err(err) => {
                                let unauthorized = matches!(err, ApiError::Unauthorized);
                                sender.send(BgEvent::MutationFailed {
                                    session_epoch,
                                    mutation,
                                    message: err.to_string(),
                                    unauthorized,
                                });
                            }
                        }
                    });
                }
                AppEffect::DeleteStoredToken => {
                    if let Some(flag) = self.ui.oauth_cancel.take() {
                        flag.store(true, Ordering::Release);
                    }
                    if let Ok(mut g) = self.ui.token_cache.lock() {
                        *g = None;
                    }
                    self.ui.viewer_avatar = None;
                    self.ui.viewer_avatar_pending = false;
                    self.ui.viewer_avatar_attempted = false;
                    let cred_lock = self.ui.cred_lock.clone();
                    let token_cache = self.ui.token_cache.clone();
                    let session_epoch_ref = self.ui.session_epoch.clone();
                    // Atomically bump and capture the new epoch so this delete owns the final
                    // epoch regardless of whether DeleteSyncedLists already bumped it.
                    let expected_epoch = session_epoch_ref.fetch_add(1, Ordering::AcqRel) + 1;
                    // Always run OS credential store calls off the UI thread, serialized with
                    // OAuth writes so a delayed delete can never wipe a newer sign-in's token.
                    let _ = rune::task::spawn("animo-delete-token", move || {
                        let _cred_guard = cred_lock.lock().unwrap_or_else(|e| e.into_inner());
                        if session_epoch_ref.load(Ordering::Acquire) != expected_epoch {
                            return;
                        }
                        if let Ok(mut g) = token_cache.lock() {
                            *g = None;
                        }
                        let creds = rune::credentials::Credentials::system();
                        let _ = creds.delete_account(CREDENTIAL_SERVICE, CREDENTIAL_ACCOUNT);
                        let _ = creds.delete(CREDENTIAL_SERVICE);
                    });
                }
            }
        }
        if was_offline && !self.core.settings.offline_read_only {
            self.ui.cover_attempted.clear();
            self.ui.entity_attempted.clear();
            self.ui.viewer_avatar_attempted = false;
        }
        if opened_edit {
            let notes = self
                .core
                .edit_draft
                .as_ref()
                .map(|d| d.notes.as_str())
                .unwrap_or("");
            self.ui.edit_notes_edit = TextEdit::new(notes);
            let start_ym = self
                .core
                .edit_draft
                .as_ref()
                .and_then(|d| d.started_at)
                .map_or((self.core.today.year, self.core.today.month), |d| {
                    (d.year, d.month)
                });
            let finish_ym = self
                .core
                .edit_draft
                .as_ref()
                .and_then(|d| d.completed_at)
                .map_or((self.core.today.year, self.core.today.month), |d| {
                    (d.year, d.month)
                });
            self.ui.edit_start_date_ym = start_ym;
            self.ui.edit_start_date_mode = CalendarViewMode::Days;
            self.ui.edit_finish_date_ym = finish_ym;
            self.ui.edit_finish_date_mode = CalendarViewMode::Days;
            self.ui.edit_date_picker_open = None;
        }
        if opened_catalog {
            self.ui.catalog_search_edit = TextEdit::new(&self.core.catalog_search_query);
        }
    }

}
