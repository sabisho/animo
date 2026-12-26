use super::*;
use animo_core::{
    CharacterDetailData, LocalStore, MediaDetailData, MediaType, MutationResult, PageInfo,
    RateLimitState, RemoteMutation, Settings, StaffDetailData, StudioDetailData, ThemeChoice,
};
use neo_brutalism_rune::resolve_breakpoint;
use rune::{Env, Mods, Runtime};

    fn state_for_size(w: f32, dark: bool) -> AppHostState {
        let mut core = AppState::default();
        if dark {
            core.settings.theme = ThemeChoice::Dark;
        }
        AppHostState {
            core,
            ui: UiState {
                bp_state: BreakpointState::new(w),
                choreography: NavChoreography::from_width(w),
                ..UiState::default()
            },
        }
    }

    #[test]
    fn header_seam_matches_across_all_seven_viewports_and_modes() {
        for &(w, h, brand_key) in &[
            (1920.0, 1080.0, Some("nav-brand")),
            (1280.0, 800.0, Some("nav-brand")),
            (1024.0, 768.0, Some("nav-rail-brand")),
            (768.0, 1024.0, Some("nav-rail-brand")),
            (360.0, 780.0, None),
            (320.0, 700.0, None),
            (844.0, 390.0, Some("nav-rail-brand")),
        ] {
            for dark in [false, true] {
                let mut rt = Runtime::new(
                    state_for_size(w, dark),
                    view,
                    (w, h),
                    Env {
                        system_dark: dark,
                        scale: 1.0,
                    },
                );
                rt.frame(0.0);

                let tb = rt
                    .elements()
                    .into_iter()
                    .find(|e| e.key.as_deref() == Some("animo-topbar"))
                    .expect("animo-topbar")
                    .rect;
                let expected = topbar_h_dp(h, resolve_breakpoint(w));
                assert!(
                    (tb[3] - expected).abs() < 0.5,
                    "{w}x{h} dark={dark}: topbar h={} expected={expected}",
                    tb[3]
                );

                if let Some(bk) = brand_key {
                    let br = rt
                        .elements()
                        .into_iter()
                        .find(|e| e.key.as_deref() == Some(bk))
                        .expect(bk)
                        .rect;
                    assert!(
                        (br[3] - tb[3]).abs() < 0.5,
                        "{w}x{h} dark={dark}: {bk} h={} topbar h={}",
                        br[3],
                        tb[3]
                    );
                }
            }
        }
    }

    #[test]
    fn opening_dossier_overlay_and_escape_dispatch_through_core() {
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.frame(0.0);

        // My List shows fixture Orbital Drift (#101): click +1 EP -> 9, Undo -> 8.
        let (ix, iy) = rt.find("inc-card-101").expect("inc-card-101");
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );

        let (ux, uy) = rt.find("toast-undo-0").expect("toast-undo-0");
        rt.pointer_down(ux, uy);
        rt.pointer_up(ux, uy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );

        // Click poster title to open Detail dossier, then open CatalogSearch overlay.
        let (dx, dy) = rt.find("poster-title-101").expect("poster-title-101");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });
        assert!(rt.find("topbar-search").is_some());

        let (sx, sy) = rt.find("topbar-search").expect("topbar-search");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.overlay, Some(Overlay::CatalogSearch));

        // Pressing Escape unwinds overlay first, then dossier back stack.
        let esc = KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        };
        assert_eq!(esc.key, Key::Escape);
        rt.update(|st, tx| {
            assert!(st.handle_escape(tx));
        });
        rt.frame(0.0);
        assert!(rt.state.core.overlay.is_none());
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });

        rt.update(|st, tx| {
            assert!(st.handle_escape(tx));
        });
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::MyList);
    }

    #[test]
    fn browse_and_plan_to_watch_work_end_to_end() {
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.frame(0.0);

        let (bx, by) = rt.find("nav-browse").expect("nav-browse");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Browse);

        // Browse defaults to currently airing anime of the active season.
        assert_eq!(
            rt.state.core.browse_filters.status,
            Some(animo_core::MediaStatus::Releasing)
        );
        assert!(rt.find("chip-status").is_some());
        assert!(rt.find("chip-season").is_some());
        assert!(rt.find("chip-year").is_some());

        // Clear defaults to browse all fixture entries, then add Movie #104 to Planning.
        let (cx, cy) = rt.find("browse-clear-all").expect("browse-clear-all");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.0);

        rt.update(|_, tx| tx.scroll_into_view("plan-card-104"));
        rt.frame(0.0);
        let (px, py) = rt.find("plan-card-104").expect("plan-card-104");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(0.0);
        assert!(rt.state.core.find_media(104).unwrap().list_entry.is_some());
    }

    #[test]
    fn dossier_chain_detail_cast_character_staff_and_back_works() {
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.frame(0.0);

        // Open Media Detail #101.
        let (dx, dy) = rt.find("poster-title-101").expect("poster-title-101");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });

        // Switch to Cast & Staff tab.
        rt.update(|_, tx| tx.scroll_into_view("detail-sub-tabs-1"));
        rt.frame(0.0);
        let (tx_pos, ty_pos) = rt.find("detail-sub-tabs-1").expect("cast tab");
        rt.pointer_down(tx_pos, ty_pos);
        rt.pointer_up(tx_pos, ty_pos);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.nav.detail_tab,
            animo_core::DetailTab::CharactersStaff
        );

        // Open Character #301 -> open VA Staff #401 -> Escape unwinds twice!
        rt.update(|_, tx| tx.scroll_into_view("cast-301-char"));
        rt.frame(0.0);
        let (cx, cy) = rt.find("cast-301-char").expect("cast-301-char");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Character { id: 301 });

        rt.update(|_, tx| tx.scroll_into_view("char-app-101-va"));
        rt.frame(0.0);
        let (vx, vy) = rt.find("char-app-101-va").expect("char-app-101-va");
        rt.pointer_down(vx, vy);
        rt.pointer_up(vx, vy);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Staff { id: 401 });

        rt.update(|st, tx| assert!(st.handle_escape(tx)));
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Character { id: 301 });

        rt.update(|st, tx| assert!(st.handle_escape(tx)));
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 101 });
        assert_eq!(
            rt.state.core.nav.detail_tab,
            animo_core::DetailTab::CharactersStaff
        );
    }

    #[test]
    fn compact_medium_and_landscape_render_correct_nav_surfaces() {
        for &(w, h, expected_key, forbidden_key) in &[
            (360.0, 780.0, "nav-bottom-bar", Some("nav-sidebar")),
            (320.0, 700.0, "nav-bottom-bar", Some("nav-sidebar")),
            (768.0, 1024.0, "nav-rail", Some("nav-bottom-bar")),
            (844.0, 390.0, "nav-rail", Some("nav-bottom-bar")),
        ] {
            let mut rt = Runtime::new(
                AppHostState::default(),
                view,
                (w, h),
                Env::default(),
            );
            rt.frame(0.0);
            let nav = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(expected_key))
                .unwrap_or_else(|| panic!("{w}x{h}: missing {expected_key}"));
            assert!(
                nav.rect[2] > 0.0 && nav.rect[3] > 0.0,
                "{w}x{h}: {expected_key} collapsed to {:?}",
                nav.rect
            );
            if let Some(fb) = forbidden_key {
                assert!(
                    rt.find(fb).is_none(),
                    "{w}x{h}: unexpected {fb} still visible"
                );
            }
        }
    }

    #[test]
    fn all_ten_routes_render_cleanly_in_light_and_dark_modes() {
        let routes = [
            Route::MyList,
            Route::Browse,
            Route::Schedule,
            Route::Stats,
            Route::Feed,
            Route::Settings,
            Route::Detail { media_id: 101 },
            Route::Character { id: 301 },
            Route::Staff { id: 401 },
            Route::Studio { id: 1 },
        ];
        for dark in [false, true] {
            for &route in &routes {
                let mut st = state_for_size(1280.0, dark);
                st.core.nav.current = route;
                if !route.is_dossier() {
                    st.core.nav.origin_top_level = route;
                }
                let mut rt = Runtime::new(
                    st,
                    view,
                    (1280.0, 800.0),
                    Env {
                        system_dark: dark,
                        scale: 1.0,
                    },
                );
                rt.frame(0.0);
                assert!(
                    rt.find("animo-topbar").is_some(),
                    "missing topbar on {route:?} dark={dark}"
                );
            }
        }
    }

    #[test]
    fn live_browse_plan_to_watch_works_on_card_and_detail() {
        let mut st = state_for_size(1280.0, false);
        let mut live = st.core.media[0].clone();
        live.id = 99_999;
        live.list_entry = None;
        live.title.english = Some("Live Test Show".to_owned());
        st.core.browse_live_items = vec![live];
        st.core.browse_live_active = true;
        st.core.browse_page_info = PageInfo {
            current_page: 1,
            last_page: 1,
            has_next_page: false,
            total: 1,
        };
        st.core.nav.current = Route::Browse;
        st.core.nav.origin_top_level = Route::Browse;

        let mut rt = Runtime::new(st, view, (1280.0, 800.0), Env::default());
        rt.frame(0.0);

        // 1. Click yellow + Plan to Watch button on live Browse card.
        let (px, py) = rt.find("plan-card-99999").expect("plan-card-99999");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(99_999).unwrap().list_entry.as_ref().unwrap().status,
            animo_core::ListStatus::Planning
        );
        assert!(rt.find("browse-status-99999").is_some());

        // 2. Undo reverts Browse card back to + Plan to Watch.
        let (ux, uy) = rt.find("toast-undo-0").expect("toast-undo-0");
        rt.pointer_down(ux, uy);
        rt.pointer_up(ux, uy);
        rt.frame(0.0);
        assert!(rt.state.core.find_media(99_999).unwrap().list_entry.is_none());
        assert!(rt.find("plan-card-99999").is_some());

        // 3. Open Detail page and click yellow + Plan to Watch there.
        let (tx, ty) = rt.find("poster-title-99999").expect("poster-title-99999");
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.0);
        assert_eq!(rt.state.core.nav.current, Route::Detail { media_id: 99_999 });

        let (dx, dy) = rt.find("detail-plan-btn").expect("detail-plan-btn");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.0);
        assert_eq!(
            rt.state.core.find_media(99_999).unwrap().list_entry.as_ref().unwrap().status,
            animo_core::ListStatus::Planning
        );
        assert!(rt.find("detail-status-dd").is_some());
    }

    #[test]
    fn disk_io_queue_coalesces_dirty_writes_and_flushes_on_deadline() {
        let mut q = DiskIoQueue::default();
        let core = AppState::default();

        // Rapid mutations within the 2.0s quiet window coalesce into 1 Anime write + 1 Settings write.
        q.mark_list_dirty(MediaType::Anime, 1.0);
        q.mark_list_dirty(MediaType::Anime, 1.5);
        q.mark_settings_dirty(animo_core::Settings::default(), 2.0);
        assert!(q.has_dirty());
        assert!(!q.flush_if_due(&core, 3.5)); // deadline = 4.0
        assert_eq!(q.flushed_jobs_count, 0);

        assert!(q.flush_if_due(&core, 4.1));
        assert!(!q.has_dirty());
        assert_eq!(q.flushed_jobs_count, 2); // 1 settings + 1 anime (coalesced)

        // Clearing cache drops pending dirty list writes so deleted files are never resurrected.
        q.mark_list_dirty(MediaType::Manga, 5.0);
        q.clear_cache();
        assert!(!q.has_dirty());
        assert_eq!(q.flushed_jobs_count, 3); // only ClearCache
    }

    #[test]
    fn lru_cache_evicts_least_recently_used_and_respects_touch() {
        let mut cache = LruCache::new(3);
        assert_eq!(cache.insert(1, "a"), None);
        assert_eq!(cache.insert(2, "b"), None);
        assert_eq!(cache.insert(3, "c"), None);
        assert_eq!(cache.len(), 3);

        // Touch 1 so 2 becomes least-recently-used.
        cache.touch(&1);
        assert_eq!(cache.insert(4, "d"), Some(2));
        assert!(!cache.contains_key(&2));
        assert!(cache.contains_key(&1));
        assert!(cache.contains_key(&3));
        assert!(cache.contains_key(&4));
        assert_eq!(cache.len(), 3);

        cache.clear();
        assert!(cache.is_empty());
    }

    #[test]
    fn bg_event_matches_epoch_rejects_stale_events_after_invalidation() {
        let rl = RateLimitState::default();
        let cache_events = vec![
            BgEvent::AvatarBytesReady {
                epoch: 1,
                bytes: Vec::new(),
            },
            BgEvent::AvatarFailed { epoch: 1 },
            BgEvent::ListSynced {
                epoch: 1,
                media_type: MediaType::Anime,
                items: Vec::new(),
                custom_list_names: Vec::new(),
                rate_limit: rl,
                from_cache: false,
            },
            BgEvent::BrowseCached {
                epoch: 1,
                cache_key: "k".to_owned(),
                items: Vec::new(),
                page_info: PageInfo::default(),
            },
            BgEvent::MediaDetailLoaded {
                epoch: 1,
                media_id: 101,
                data: MediaDetailData::default(),
                rate_limit: rl,
            },
            BgEvent::MediaDetailFailed {
                epoch: 1,
                media_id: 101,
                message: "err".to_owned(),
            },
            BgEvent::CharacterDetailLoaded {
                epoch: 1,
                id: 1,
                data: CharacterDetailData::default(),
                rate_limit: rl,
            },
            BgEvent::CharacterDetailFailed {
                epoch: 1,
                id: 1,
                message: "err".to_owned(),
            },
            BgEvent::StaffDetailLoaded {
                epoch: 1,
                id: 1,
                data: StaffDetailData::default(),
                rate_limit: rl,
            },
            BgEvent::StaffDetailFailed {
                epoch: 1,
                id: 1,
                message: "err".to_owned(),
            },
            BgEvent::StudioDetailLoaded {
                epoch: 1,
                cache_key: "s".to_owned(),
                id: 1,
                data: StudioDetailData::default(),
                rate_limit: rl,
            },
            BgEvent::StudioDetailFailed {
                epoch: 1,
                id: 1,
                cache_key: "s".to_owned(),
                message: "err".to_owned(),
            },
            BgEvent::FeedLoaded {
                epoch: 1,
                items: Vec::new(),
                rate_limit: rl,
            },
            BgEvent::FeedFailed {
                epoch: 1,
                message: "err".to_owned(),
            },
        ];

        for ev in &cache_events {
            assert!(bg_event_matches_epoch(ev, 1, 10));
            assert!(!bg_event_matches_epoch(ev, 2, 10));
        }

        let session_events = vec![
            BgEvent::SyncFailed {
                session_epoch: 10,
                message: "unauth".to_owned(),
                unauthorized: true,
            },
            BgEvent::SyncFinished { session_epoch: 10 },
            BgEvent::MutationSucceeded {
                session_epoch: 10,
                result: MutationResult::NotificationsRead { rate_limit: rl },
            },
            BgEvent::MutationFailed {
                session_epoch: 10,
                mutation: RemoteMutation::MarkNotificationsRead {
                    rollback_unread_ids: Vec::new(),
                },
                message: "unauth".to_owned(),
                unauthorized: true,
            },
        ];
        for ev in &session_events {
            assert!(bg_event_matches_epoch(ev, 1, 10));
            // ClearCache (cache_epoch bump only) must NOT drop active session/mutation events.
            assert!(bg_event_matches_epoch(ev, 2, 10));
            // SignOut (session_epoch bump) MUST drop stale session/mutation events.
            assert!(!bg_event_matches_epoch(ev, 2, 11));
        }

        // Verify BrowseFetchOutcome epoch gating.
        let loaded = BrowseFetchOutcome::Loaded {
            epoch: 1,
            cache_key: "k".to_owned(),
            items: Vec::new(),
            page_info: PageInfo::default(),
            rate_limit: rl,
        };
        let failed = BrowseFetchOutcome::Failed {
            epoch: 1,
            cache_key: "k".to_owned(),
            message: "err".to_owned(),
        };
        assert!(browse_outcome_matches_epoch(&loaded, 1));
        assert!(!browse_outcome_matches_epoch(&loaded, 2));
        assert!(browse_outcome_matches_epoch(&failed, 1));
        assert!(!browse_outcome_matches_epoch(&failed, 2));

        // Verify ClearCache bumps ONLY cache_epoch (and clears loading flags), while SignOut bumps BOTH.
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.state.ui.cache_epoch.store(1, Ordering::Relaxed);
        rt.state.ui.session_epoch.store(10, Ordering::Relaxed);
        rt.state.core.browse_loading = true;
        rt.state.core.feed_loading = true;
        rt.state.ui.syncing = true;
        rt.update(|s, tx| s.dispatch_action(AppAction::ClearCache, tx));
        assert_eq!(rt.state.ui.cache_epoch.load(Ordering::Relaxed), 2);
        assert_eq!(rt.state.ui.session_epoch.load(Ordering::Relaxed), 10);
        assert!(!rt.state.core.browse_loading);
        assert!(!rt.state.core.feed_loading);
        rt.update(|s, tx| s.dispatch_action(AppAction::SignOut, tx));
        assert_eq!(rt.state.ui.cache_epoch.load(Ordering::Relaxed), 3);
        // DeleteSyncedLists and DeleteStoredToken each bump session_epoch (10 -> 12).
        assert_eq!(rt.state.ui.session_epoch.load(Ordering::Relaxed), 12);
        assert!(!rt.state.ui.syncing);
    }

    #[test]
    fn disk_io_queue_drains_debounced_writes_on_drop_to_isolated_root() {
        let root = std::env::temp_dir().join(format!("animo-disk-drain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);

        let custom = Settings {
            anilist_client_id: "424242".to_owned(),
            ..Settings::default()
        };
        let core = AppState::default();

        {
            let mut q = DiskIoQueue::rooted(root.clone());
            q.mark_settings_dirty(custom.clone(), 0.0);
            q.mark_list_dirty(MediaType::Anime, 0.0);
            q.flush_now(&core);
            // Dropping `q` must drain the worker before returning.
        }

        let store = LocalStore::rooted(&root);
        let reloaded = store.load_settings();
        assert_eq!(reloaded.anilist_client_id, "424242");
        assert!(store.load_synced_list(MediaType::Anime).is_some());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn disk_io_queue_persists_distinct_anime_and_manga_custom_lists() {
        let root = std::env::temp_dir().join(format!("animo-cl-split-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);

        let core = AppState {
            anime_custom_lists: Some(vec!["Anime Rewatch".to_owned()]),
            manga_custom_lists: Some(vec!["Manga Shelf".to_owned()]),
            ..AppState::default()
        };

        {
            let mut q = DiskIoQueue::rooted(root.clone());
            q.mark_list_dirty(MediaType::Anime, 0.0);
            q.mark_list_dirty(MediaType::Manga, 0.0);
            q.flush_now(&core);
        }

        let store = LocalStore::rooted(&root);
        let (_, anime_names) = store.load_synced_list(MediaType::Anime).expect("anime list");
        let (_, manga_names) = store.load_synced_list(MediaType::Manga).expect("manga list");
        assert_eq!(anime_names, vec!["Anime Rewatch".to_owned()]);
        assert_eq!(manga_names, vec!["Manga Shelf".to_owned()]);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn jump_to_browse_clears_stale_search_edit_buffer() {
        let mut rt = Runtime::new(
            state_for_size(1280.0, false),
            view,
            (1280.0, 800.0),
            Env::default(),
        );
        rt.state.ui.browse_search_edit = TextEdit::new("old stale query");
        rt.state.core.browse_filters.query = "old stale query".to_owned();
        rt.update(|s, tx| {
            s.dispatch_action(
                AppAction::JumpToBrowseGenre {
                    media_type: MediaType::Anime,
                    genre: "Sci-Fi".to_owned(),
                },
                tx,
            );
            assert_eq!(s.ui.browse_search_edit.text, "");
            assert_eq!(s.core.browse_filters.query, "");
            poll(s, 0.0, tx);
        });
        assert_eq!(rt.state.core.browse_filters.query, "");
    }
