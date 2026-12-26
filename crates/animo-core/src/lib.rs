//! `animo-core` — Headless, design-system-agnostic core crate for Animo.
//!
//! Strictly decoupled from any UI framework, rendering library, layout, animation, or skin:
//! - UI crates read [`AppState`] and emit typed [`AppAction`] commands.
//! - [`dispatch`] mutates [`AppState`] and returns [`AppEffect`] instructions for the shell/host.
//! - Pure formatting, search, and list-entry rules live in [`helpers`].
//! - Settings JSON encoding/decoding uses first-party `rune_json` in [`codec`].

#![forbid(unsafe_code)]

pub mod actions;
pub mod api;
pub mod cache;
pub mod codec;
pub mod fixtures;
pub mod helpers;
pub mod model;
pub mod router;
pub mod state;

pub use actions::{AppAction, AppEffect, FocusSlot, dispatch};
pub use api::auth::{
    ANILIST_PIN_REDIRECT_URI, AuthStatus, CREDENTIAL_ACCOUNT, CREDENTIAL_SERVICE,
    DEFAULT_CLIENT_ID, LOOPBACK_BIND_ADDR, LOOPBACK_REDIRECT_URI, SecretToken,
    build_implicit_authorize_url, build_implicit_authorize_url_with_redirect, validate_client_id,
};
pub use api::mutations::{MutationResult, RemoteMutation, execute_remote_mutation};
pub use api::{
    ANILIST_GRAPHQL_ENDPOINT, AniListClient, ApiError, RateLimitState, fetch_image_bytes,
};
pub use cache::LocalStore;
pub use model::{
    BROWSE_PER_PAGE, BrowseFilters, BrowseListMode, BrowseSort, CastPairing, Character,
    CharacterAppearanceItem, CharacterDetailData, CustomList, DensityChoice, DetailCastItem,
    DetailRelationItem, DetailStaffItem, EditEntryDraft, FAVS_PER_PAGE, FeedItem, FeedKind,
    FeedTab, LIST_PER_PAGE, ListSort, ListStatus, MAX_TOASTS, Media, MediaDetailData, MediaFormat,
    MediaListEntry, MediaRelation, MediaSeason, MediaStats, MediaStatus, MediaTag, MediaTitle,
    MediaType, NextAiring, NoticeTone, Overlay, PageInfo, RECS_PER_PAGE, ReviewItem,
    STUDIO_PER_PAGE, ScheduleSlot, ScoreBucket, ScoreFormat, Settings, SettingsTab, SimpleDate,
    Staff, StaffCredit, StaffDetailData, StaffMediaCreditItem, StaffVoicedItem, Studio,
    StudioDetailData, StudioSort, ThemeChoice, TitleLang, ToastItem, UndoAction, WeekdayKey,
    paginate_slice,
};
pub use router::{DetailTab, HistoryEntry, NavStack, Route};
pub use state::AppState;
