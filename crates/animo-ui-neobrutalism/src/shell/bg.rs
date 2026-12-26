//! Background event queue, session token cache, and epoch-gating helpers.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use animo_core::{
    CREDENTIAL_ACCOUNT, CREDENTIAL_SERVICE, CharacterDetailData, FeedItem, Media, MediaDetailData,
    MediaType, MutationResult, PageInfo, RateLimitState, RemoteMutation, SecretToken,
    StaffDetailData, StudioDetailData,
};
use rune::Waker;

use super::noop_waker;

/// In-memory cache of the active OAuth2 Bearer token so background API workers avoid blocking
/// on OS Secret Service / D-Bus IPC on every GraphQL request.
pub type SessionTokenCache = Arc<Mutex<Option<SecretToken>>>;

#[inline]
pub(super) fn read_session_token(cache: &SessionTokenCache) -> Option<SecretToken> {
    cache.lock().ok().and_then(|g| g.clone())
}

#[inline]
pub(super) fn read_or_load_session_token(cache: &SessionTokenCache) -> Result<Option<SecretToken>, String> {
    if let Some(tok) = read_session_token(cache) {
        return Ok(Some(tok));
    }
    let creds = rune::credentials::Credentials::system();
    match creds.read_account(CREDENTIAL_SERVICE, CREDENTIAL_ACCOUNT) {
        Ok(Some(c)) => match SecretToken::from_secret_bytes(c.secret()) {
            Ok(tok) => {
                if let Ok(mut g) = cache.lock() {
                    *g = Some(tok.clone());
                }
                Ok(Some(tok))
            }
            Err(msg) => Err(msg),
        },
        Ok(None) => Ok(None),
        Err(err) => Err(format!("OS vault error: {err}")),
    }
}

/// Waker-backed queue for off-UI background worker events (replaces polled `mpsc::Receiver`).
#[derive(Clone)]
pub struct BgQueue {
    events: Arc<Mutex<VecDeque<BgEvent>>>,
    waker: Arc<Mutex<Waker>>,
}

impl Default for BgQueue {
    fn default() -> Self {
        Self::new(noop_waker())
    }
}

impl BgQueue {
    pub fn new(waker: Waker) -> Self {
        Self {
            events: Arc::new(Mutex::new(VecDeque::new())),
            waker: Arc::new(Mutex::new(waker)),
        }
    }

    pub fn set_waker(&self, waker: Waker) {
        if let Ok(mut guard) = self.waker.lock() {
            *guard = waker;
        }
    }

    pub fn send(&self, event: BgEvent) {
        if let Ok(mut q) = self.events.lock() {
            q.push_back(event);
        }
        let wake = self.waker.lock().ok().map(|w| w.clone());
        if let Some(wake) = wake {
            wake();
        }
    }

    pub fn drain(&self) -> Vec<BgEvent> {
        self.events
            .lock()
            .map(|mut q| q.drain(..).collect())
            .unwrap_or_default()
    }
}


/// Latest-wins outcome returned by `rune::Latest` for debounced live Browse requests.
pub enum BrowseFetchOutcome {
    Loaded {
        epoch: u64,
        cache_key: String,
        items: Vec<Media>,
        page_info: PageInfo,
        rate_limit: RateLimitState,
    },
    Failed {
        epoch: u64,
        cache_key: String,
        message: String,
    },
}

/// Events sent from off-UI `rune::task::spawn` workers back to `poll()`.
pub enum BgEvent {
    AuthVerified {
        session_epoch: u64,
        username: String,
        viewer_id: i32,
        avatar_url: Option<String>,
        from_restore: bool,
    },
    AuthFailed {
        session_epoch: u64,
        message: String,
    },
    AvatarBytesReady {
        epoch: u64,
        bytes: Vec<u8>,
    },
    AvatarFailed {
        epoch: u64,
    },
    ListSynced {
        epoch: u64,
        media_type: MediaType,
        items: Vec<Media>,
        custom_list_names: Vec<String>,
        rate_limit: RateLimitState,
        from_cache: bool,
    },
    SyncFailed {
        session_epoch: u64,
        message: String,
        unauthorized: bool,
    },
    SyncFinished {
        session_epoch: u64,
    },
    CoverBytesReady {
        media_id: i32,
        epoch: u64,
        bytes: Vec<u8>,
    },
    CoverFailed {
        media_id: i32,
        epoch: u64,
    },
    BrowseCached {
        epoch: u64,
        cache_key: String,
        items: Vec<Media>,
        page_info: PageInfo,
    },
    MediaDetailLoaded {
        epoch: u64,
        media_id: i32,
        data: MediaDetailData,
        rate_limit: RateLimitState,
    },
    MediaDetailFailed {
        epoch: u64,
        media_id: i32,
        message: String,
    },
    CharacterDetailLoaded {
        epoch: u64,
        id: i32,
        data: CharacterDetailData,
        rate_limit: RateLimitState,
    },
    CharacterDetailFailed {
        epoch: u64,
        id: i32,
        message: String,
    },
    StaffDetailLoaded {
        epoch: u64,
        id: i32,
        data: StaffDetailData,
        rate_limit: RateLimitState,
    },
    StaffDetailFailed {
        epoch: u64,
        id: i32,
        message: String,
    },
    StudioDetailLoaded {
        epoch: u64,
        cache_key: String,
        id: i32,
        data: StudioDetailData,
        rate_limit: RateLimitState,
    },
    StudioDetailFailed {
        epoch: u64,
        id: i32,
        cache_key: String,
        message: String,
    },
    FeedLoaded {
        epoch: u64,
        items: Vec<FeedItem>,
        rate_limit: RateLimitState,
    },
    FeedFailed {
        epoch: u64,
        message: String,
    },
    EntityImageBytesReady {
        key: String,
        epoch: u64,
        bytes: Vec<u8>,
    },
    EntityImageFailed {
        key: String,
        epoch: u64,
    },
    MutationSucceeded {
        session_epoch: u64,
        result: MutationResult,
    },
    MutationFailed {
        session_epoch: u64,
        mutation: RemoteMutation,
        message: String,
        unauthorized: bool,
    },
}


/// Returns `false` for `BrowseFetchOutcome` results dispatched before a `ClearCache` or
/// `SignOut` invalidated `cache_epoch`.
pub(super) fn browse_outcome_matches_epoch(outcome: &BrowseFetchOutcome, current_cache_epoch: u64) -> bool {
    match outcome {
        BrowseFetchOutcome::Loaded { epoch, .. } | BrowseFetchOutcome::Failed { epoch, .. } => {
            *epoch == current_cache_epoch
        }
    }
}

/// Returns `false` for epoch-tagged background events dispatched before a `ClearCache`
/// (`cache_epoch`) or `SignOut` (`session_epoch`) invalidated them.
pub(super) fn bg_event_matches_epoch(
    ev: &BgEvent,
    current_cache_epoch: u64,
    current_session_epoch: u64,
) -> bool {
    match ev {
        BgEvent::AvatarBytesReady { epoch, .. }
        | BgEvent::AvatarFailed { epoch }
        | BgEvent::ListSynced { epoch, .. }
        | BgEvent::CoverBytesReady { epoch, .. }
        | BgEvent::CoverFailed { epoch, .. }
        | BgEvent::BrowseCached { epoch, .. }
        | BgEvent::MediaDetailLoaded { epoch, .. }
        | BgEvent::MediaDetailFailed { epoch, .. }
        | BgEvent::CharacterDetailLoaded { epoch, .. }
        | BgEvent::CharacterDetailFailed { epoch, .. }
        | BgEvent::StaffDetailLoaded { epoch, .. }
        | BgEvent::StaffDetailFailed { epoch, .. }
        | BgEvent::StudioDetailLoaded { epoch, .. }
        | BgEvent::StudioDetailFailed { epoch, .. }
        | BgEvent::FeedLoaded { epoch, .. }
        | BgEvent::FeedFailed { epoch, .. }
        | BgEvent::EntityImageBytesReady { epoch, .. }
        | BgEvent::EntityImageFailed { epoch, .. } => *epoch == current_cache_epoch,
        BgEvent::SyncFailed { session_epoch, .. }
        | BgEvent::SyncFinished { session_epoch }
        | BgEvent::MutationSucceeded { session_epoch, .. }
        | BgEvent::MutationFailed { session_epoch, .. }
        | BgEvent::AuthVerified { session_epoch, .. }
        | BgEvent::AuthFailed { session_epoch, .. } => *session_epoch == current_session_epoch,
    }
}

