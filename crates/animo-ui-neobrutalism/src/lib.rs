//! `animo-ui-neobrutalism` — Swappable Neo-Brutalism v3.2 design-language crate for Animo.
//!
//! Consumes `animo-core` strictly through [`AppState`](animo_core::AppState),
//! [`AppAction`](animo_core::AppAction), and [`dispatch`](animo_core::dispatch).
//! All shell state, layout rules, animations, icons, and tokens live exclusively inside this crate.

#![forbid(unsafe_code)]

pub mod components;
pub mod oauth_server;
pub mod shell;
pub mod theme;
pub mod views;

use std::sync::OnceLock;

use animo_core::{AppAction, ThemeChoice, TitleLang};
use neo_brutalism_rune::configure_app_fonts_with_fallbacks;
use rune::AppSpec;

pub use shell::{AppHostState, CONTENT_SCROLL_KEY, UiState, on_key_capture, poll, view};

const SYSTEM_CJK_FONT_CANDIDATES: &[&str] = &[
    "/run/current-system/sw/share/X11/fonts/NotoSansCJK-VF.otf.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansJP-Regular.otf",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/opentype/unifont/unifont.otf",
    "/System/Library/Fonts/Hiragino Sans GB.ttc",
    "/System/Library/Fonts/AppleSDGothicNeo.ttc",
    "C:\\Windows\\Fonts\\msgothic.ttc",
];

const MAX_CJK_FONT_BYTES: u64 = 64 * 1024 * 1024;

fn is_valid_font_magic(bytes: &[u8]) -> bool {
    bytes.len() >= 4
        && (bytes.starts_with(b"\x00\x01\x00\x00")
            || bytes.starts_with(b"OTTO")
            || bytes.starts_with(b"ttcf")
            || bytes.starts_with(b"true"))
}

fn read_validated_font(path: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_CJK_FONT_BYTES {
        return None;
    }
    let mut bytes = Vec::with_capacity((meta.len() as usize).min(16 * 1024 * 1024));
    file.take(MAX_CJK_FONT_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.is_empty() || bytes.len() as u64 > MAX_CJK_FONT_BYTES || !is_valid_font_magic(&bytes) {
        return None;
    }
    Some(bytes)
}

/// Loads an optional CJK fallback font once (checking `ANIMO_CJK_FONT`, then well-known system
/// Noto Sans CJK / Unifont paths) so Japanese, Korean, and Chinese titles render real glyphs even
/// under `RUNE_SYSTEM_FONTS=off` / headless `--snap`.
pub fn cjk_fallback_fonts() -> &'static [&'static [u8]] {
    static FALLBACKS: OnceLock<&'static [&'static [u8]]> = OnceLock::new();
    FALLBACKS.get_or_init(|| {
        let mut loaded: Vec<&'static [u8]> = Vec::new();
        let env_path = std::env::var_os("ANIMO_CJK_FONT");
        let candidates = env_path
            .iter()
            .map(std::path::PathBuf::from)
            .chain(SYSTEM_CJK_FONT_CANDIDATES.iter().map(std::path::PathBuf::from));
        for path in candidates {
            if let Some(bytes) = read_validated_font(&path) {
                let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
                loaded.push(leaked);
                break;
            }
        }
        Box::leak(loaded.into_boxed_slice())
    })
}

/// Launches Animo using the Neo-Brutalism v3.2 skin with native Rune `Prefs` persistence.
pub fn run() {
    let spec = configure_app_fonts_with_fallbacks(
        AppSpec::<AppHostState> {
        scenes: &[
            ("light", |s| {
                s.core.settings.theme = ThemeChoice::Light;
            }),
            ("dark", |s| {
                s.core.settings.theme = ThemeChoice::Dark;
            }),
            ("medium", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.snap_breakpoint(768.0);
            }),
            ("compact", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.snap_breakpoint(360.0);
            }),
            ("browse", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Browse;
                s.core.nav.origin_top_level = animo_core::Route::Browse;
            }),
            ("detail", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Detail { media_id: 101 };
            }),
            ("native-title", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.settings.title_lang = TitleLang::Native;
                s.core.nav.current = animo_core::Route::Detail { media_id: 101 };
            }),
            ("stats", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Stats;
                s.core.nav.origin_top_level = animo_core::Route::Stats;
            }),
            ("stats-dark", |s| {
                s.core.settings.theme = ThemeChoice::Dark;
                s.core.nav.current = animo_core::Route::Stats;
                s.core.nav.origin_top_level = animo_core::Route::Stats;
            }),
            ("settings", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Settings;
                s.core.nav.origin_top_level = animo_core::Route::Settings;
            }),
            ("settings-dark", |s| {
                s.core.settings.theme = ThemeChoice::Dark;
                s.core.nav.current = animo_core::Route::Settings;
                s.core.nav.origin_top_level = animo_core::Route::Settings;
            }),
            ("settings-signed-in", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Settings;
                s.core.nav.origin_top_level = animo_core::Route::Settings;
                s.core.auth_status = animo_core::AuthStatus::SignedIn {
                    username: "sabisho".to_owned(),
                    viewer_id: 61581,
                    avatar_url: None,
                };
            }),
            ("lightbox", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Detail { media_id: 101 };
                s.core.overlay = Some(animo_core::Overlay::CoverLightbox { media_id: 101 });
            }),
            ("character", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Character { id: 301 };
            }),
            ("staff", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Staff { id: 401 };
            }),
            ("studio", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Studio { id: 1 };
            }),
            ("studio-live", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Studio { id: 21 };
                let sample = animo_core::fixtures::synthetic_media();
                let mut m1 = sample[0].clone();
                m1.id = 1001;
                m1.season_year = Some(2026);
                let mut m2 = sample[1].clone();
                m2.id = 1002;
                m2.season_year = Some(2026);
                let mut m3 = sample[2].clone();
                m3.id = 1003;
                m3.season_year = Some(2025);
                let mut m4 = sample[3].clone();
                m4.id = 1004;
                m4.season_year = Some(2023);
                let key = s.core.studio_cache_key(21, 1);
                s.core.studio_cache_insert(
                    key,
                    animo_core::StudioDetailData {
                        id: 21,
                        name: "MAPPA".to_owned(),
                        is_animation_studio: true,
                        site_url: Some("https://anilist.co/studio/21".to_owned()),
                        favourites: 42_500,
                        is_favourite: true,
                        media: vec![m1, m2, m3, m4],
                        page_info: animo_core::PageInfo {
                            current_page: 1,
                            last_page: 4,
                            has_next_page: true,
                            total: 90,
                        },
                    },
                );
            }),
            ("feed-signed-in", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Feed;
                s.core.nav.origin_top_level = animo_core::Route::Feed;
                s.core.auth_status = animo_core::AuthStatus::SignedIn {
                    username: "sabisho".to_owned(),
                    viewer_id: 61581,
                    avatar_url: None,
                };
            }),
            ("detail-stress-reviews", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Detail { media_id: 101 };
                s.core.nav.detail_tab = animo_core::DetailTab::ReviewsStats;
                s.core.detail_cache_insert(
                    101,
                    animo_core::MediaDetailData {
                        media_id: 101,
                        producers: vec![
                            "NBCUniversal Entertainment Japan".to_owned(),
                            "Avex Pictures".to_owned(),
                            "Kodansha".to_owned(),
                            "JR Higashi Nihon Kikaku".to_owned(),
                        ],
                        status_counts: [130, 300, 540, 20, 10],
                        score_buckets: vec![
                            ("60".to_owned(), 400),
                            ("70".to_owned(), 2600),
                            ("80".to_owned(), 7000),
                            ("90".to_owned(), 8200),
                            ("100".to_owned(), 4800),
                        ],
                        reviews: vec![animo_core::ReviewItem {
                            id: 1,
                            author: "Benkei".to_owned(),
                            score: 87,
                            helpful_count: 48,
                            summary: "Spoiler-free Review of Grand Blues S2. I waited years for this comedy.".to_owned(),
                            body: "<center>═══★═══</center>\n<b>Considerations</b>\n<center>═══★═══</center>\nThis is a spoiler-free review with zero decorative lines.".to_owned(),
                            has_spoiler: false,
                        }],
                        ..animo_core::MediaDetailData::default()
                    },
                );
            }),
            ("detail-stress-overview", |s| {
                s.core.settings.theme = ThemeChoice::Light;
                s.core.nav.current = animo_core::Route::Detail { media_id: 101 };
                s.core.nav.detail_tab = animo_core::DetailTab::Overview;
                s.core.detail_cache_insert(
                    101,
                    animo_core::MediaDetailData {
                        media_id: 101,
                        producers: vec![
                            "NBCUniversal Entertainment Japan".to_owned(),
                            "Avex Pictures".to_owned(),
                            "Kodansha".to_owned(),
                            "JR Higashi Nihon Kikaku".to_owned(),
                        ],
                        hashtag: Some("#ぐらんぶる".to_owned()),
                        ..animo_core::MediaDetailData::default()
                    },
                );
            }),
        ],
        setup: Some(shell::setup),
        poll: Some(poll),
        ..AppSpec::new(
            "Animo",
            (1280.0, 800.0),
            || {
                let mut host = AppHostState::default();
                if let Some(store) = animo_core::LocalStore::open_default() {
                    host.core.settings = store.load_settings();
                    if let Some(saved_lists) = &host.core.settings.custom_lists {
                        host.core.custom_lists = saved_lists.clone();
                    }
                }
                // Non-blocking off-UI cache restore, poster LRU sweep, & session restore (skip during `--snap`).
                let is_snap = std::env::args().any(|a| a.starts_with("--snap"));
                if !is_snap {
                    let _ = rune::task::spawn("animo-poster-sweep", || {
                        if let Some(store) = animo_core::LocalStore::open_cache_default() {
                            let _ = store.sweep_poster_cache();
                            let _ = store.sweep_metadata_caches();
                        }
                    });
                    let sender_cache = host.ui.bg.clone();
                    let cache_epoch = host
                        .ui
                        .cache_epoch
                        .load(std::sync::atomic::Ordering::Relaxed);
                    let _ = rune::task::spawn("animo-load-cached-lists", move || {
                        let Some(store) = animo_core::LocalStore::open_cache_default() else {
                            return;
                        };
                        for mt in [animo_core::MediaType::Anime, animo_core::MediaType::Manga] {
                            if let Some((items, custom_list_names, fetched_at)) =
                                store.load_synced_list_with_meta(mt)
                            {
                                let _ = fetched_at;
                                sender_cache.send(shell::BgEvent::ListSynced {
                                    epoch: cache_epoch,
                                    media_type: mt,
                                    items,
                                    custom_list_names,
                                    rate_limit: animo_core::RateLimitState::default(),
                                    from_cache: true,
                                });
                            }
                        }
                    });
                }
                if !is_snap && !host.core.settings.offline_read_only {
                    let sender = host.ui.bg.clone();
                    let token_cache = host.ui.token_cache.clone();
                    let cred_lock = host.ui.cred_lock.clone();
                    let session_epoch_ref = host.ui.session_epoch.clone();
                    let session_epoch =
                        session_epoch_ref.load(std::sync::atomic::Ordering::Acquire);
                    let _ = rune::task::spawn("animo-restore-session", move || {
                        let creds = rune::credentials::Credentials::system();
                        let Ok(Some(cred)) = creds.read_account(
                            animo_core::CREDENTIAL_SERVICE,
                            animo_core::CREDENTIAL_ACCOUNT,
                        ) else {
                            return;
                        };
                        let Ok(secret) = animo_core::SecretToken::from_secret_bytes(cred.secret()) else {
                            let _cred_guard =
                                cred_lock.lock().unwrap_or_else(|e| e.into_inner());
                            if session_epoch_ref.load(std::sync::atomic::Ordering::Acquire)
                                == session_epoch
                            {
                                let _ = creds.delete_account(
                                    animo_core::CREDENTIAL_SERVICE,
                                    animo_core::CREDENTIAL_ACCOUNT,
                                );
                            }
                            return;
                        };
                        let mut client = animo_core::AniListClient::new(Some(
                            std::sync::Arc::new(animo_tls::NativeTlsConnector),
                        ));
                        client.set_bearer_token(Some(secret.clone()));
                        match client.fetch_viewer(false) {
                            Ok(viewer) => {
                                let _cred_guard =
                                cred_lock.lock().unwrap_or_else(|e| e.into_inner());
                                if session_epoch_ref.load(std::sync::atomic::Ordering::Acquire)
                                    != session_epoch
                                {
                                    return;
                                }
                                if let Ok(mut guard) = token_cache.lock() {
                                    *guard = Some(secret);
                                }
                                drop(_cred_guard);
                                sender.send(shell::BgEvent::AuthVerified {
                                    session_epoch,
                                    username: viewer.name,
                                    viewer_id: viewer.id,
                                    avatar_url: viewer.avatar_url,
                                    from_restore: true,
                                });
                            }
                            Err(animo_core::ApiError::Unauthorized) => {
                                let _cred_guard =
                                cred_lock.lock().unwrap_or_else(|e| e.into_inner());
                                if session_epoch_ref.load(std::sync::atomic::Ordering::Acquire)
                                    != session_epoch
                                {
                                    return;
                                }
                                if let Ok(mut guard) = token_cache.lock() {
                                    *guard = None;
                                }
                                let _ = creds.delete_account(
                                    animo_core::CREDENTIAL_SERVICE,
                                    animo_core::CREDENTIAL_ACCOUNT,
                                );
                                drop(_cred_guard);
                                sender.send(shell::BgEvent::AuthFailed {
                                    session_epoch,
                                    message: "Saved AniList session expired. Please sign in again."
                                        .to_owned(),
                                });
                            }
                            Err(_) => {
                                let _cred_guard =
                                cred_lock.lock().unwrap_or_else(|e| e.into_inner());
                                if session_epoch_ref.load(std::sync::atomic::Ordering::Acquire)
                                    != session_epoch
                                {
                                    return;
                                }
                                // Still cache the token locally so retries avoid hitting D-Bus.
                                if let Ok(mut guard) = token_cache.lock() {
                                    *guard = Some(secret);
                                }
                            }
                        }
                    });
                }
                host
            },
            view,
        )
        },
        cjk_fallback_fonts(),
    );
    rune::App::new(spec)
        .on_key_capture(on_key_capture)
        .on_network_change(|st, status, tx| {
            st.dispatch_action(AppAction::SetHostOnline(status.is_online()), tx);
        })
        .run();
}
