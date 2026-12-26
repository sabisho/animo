use super::*;
    use crate::actions::{AppAction, AppEffect, dispatch};
    use crate::model::{MediaFormat, MediaSeason, ScoreFormat};
    use crate::router::Route;

    #[test]
    fn dispatch_handles_navigation_overlay_and_back_scroll_restore() {
        let mut s = AppState::default();

        let fx = dispatch(
            &mut s,
            AppAction::OpenDossier {
                route: Route::Detail { media_id: 101 },
                current_scroll_y: 320.0,
            },
        );
        assert_eq!(fx, vec![AppEffect::ScrollToY(0.0)]);
        assert_eq!(s.nav.current, Route::Detail { media_id: 101 });
        assert_eq!(s.nav.origin_top_level, Route::MyList);

        dispatch(
            &mut s,
            AppAction::OpenOverlay {
                overlay: Overlay::CatalogSearch,
                return_focus: Some(FocusSlot::CatalogSearchTrigger),
            },
        );
        let fx_close = dispatch(&mut s, AppAction::CloseOverlay);
        assert_eq!(
            fx_close,
            vec![AppEffect::RestoreFocus(FocusSlot::CatalogSearchTrigger)]
        );
        assert!(s.overlay.is_none());

        let fx_back = dispatch(&mut s, AppAction::GoBack);
        assert_eq!(fx_back, vec![AppEffect::ScrollToY(320.0)]);
        assert_eq!(s.nav.current, Route::MyList);
        assert_eq!(dispatch(&mut s, AppAction::GoBack), vec![]);
    }

    #[test]
    fn toast_queue_is_capped_at_three() {
        let mut s = AppState::default();
        for i in 1..=5 {
            dispatch(
                &mut s,
                AppAction::PushToast {
                    title: format!("T{i}"),
                    message: format!("Message {i}"),
                    tone: NoticeTone::Success,
                    undo: None,
                },
            );
        }
        assert_eq!(s.toasts.len(), 3);
        assert_eq!(s.toasts[0].title, "T3");
        assert_eq!(s.toasts[2].title, "T5");
    }

    #[test]
    fn increment_start_plan_and_undo_preserve_defaults_and_history() {
        let mut s = AppState::default();
        s.settings.default_private = true;

        // Add unowned Movie #104 to Planning -> respects default_private!
        dispatch(&mut s, AppAction::AddToPlanning { media_id: 104 });
        let e104 = s.find_media(104).unwrap().list_entry.clone().unwrap();
        assert_eq!(e104.status, ListStatus::Planning);
        assert!(e104.private);
        let undo_id = s.toasts.last().unwrap().id;
        dispatch(&mut s, AppAction::UndoToast { id: undo_id });
        assert!(s.find_media(104).unwrap().list_entry.is_none());

        // Start Planning Movie #103 -> Watching
        dispatch(&mut s, AppAction::StartEntry { media_id: 103 });
        assert_eq!(
            s.find_media(103).unwrap().list_entry.as_ref().unwrap().status,
            ListStatus::Current
        );

        // Increment Orbital Drift (8 -> 9) and undo back to 8
        dispatch(&mut s, AppAction::IncrementProgress { media_id: 101 });
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );
        let inc_toast_id = s.toasts.last().unwrap().id;
        dispatch(&mut s, AppAction::UndoToast { id: inc_toast_id });
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );

        // Edit Entry save + score update
        dispatch(
            &mut s,
            AppAction::OpenEditEntry {
                media_id: 101,
                return_focus: None,
            },
        );
        let mut draft = s.edit_draft.clone().unwrap();
        draft.score = 95;
        draft.progress = 12; // auto_complete -> Completed!
        dispatch(&mut s, AppAction::UpdateEditDraft(draft));
        dispatch(&mut s, AppAction::SaveEditEntry);
        let updated = s.find_media(101).unwrap().list_entry.as_ref().unwrap();
        assert_eq!(updated.status, ListStatus::Completed);
        assert_eq!(updated.score, 95);
        assert!(s.overlay.is_none());
        assert_eq!(
            crate::helpers::format_score(updated.score, ScoreFormat::Point10Decimal),
            "9.5"
        );
    }

    #[test]
    fn browse_filters_narrow_and_clear_cleanly() {
        let mut s = AppState::default();
        assert_eq!(s.browse_filters.status, Some(MediaStatus::Releasing));
        assert_eq!(s.browse_filters.season, Some(s.today.current_season()));
        assert_eq!(s.browse_filters.year, Some(s.today.year));

        dispatch(&mut s, AppAction::ClearBrowseFilters);
        assert!(s.filtered_browse().len() >= 6);

        dispatch(
            &mut s,
            AppAction::SetBrowseFormat(Some(MediaFormat::Ona)),
        );
        dispatch(
            &mut s,
            AppAction::SetBrowseSeason(Some(MediaSeason::Summer)),
        );
        let filtered = s.filtered_browse();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, 106);

        dispatch(&mut s, AppAction::ClearBrowseFilters);
        assert!(s.filtered_browse().len() >= 6);
    }

    #[test]
    fn feed_and_custom_list_validation_and_confirm_delete_work() {
        let mut s = AppState::default();
        assert_eq!(s.unread_feed_count(), 2);

        dispatch(&mut s, AppAction::PostActivity { text: "   ".to_owned() });
        assert!(s.feed_error.is_some());

        dispatch(
            &mut s,
            AppAction::PostActivity {
                text: "Watching Orbital Drift tonight!".to_owned(),
            },
        );
        assert!(s.feed_error.is_none());
        assert_eq!(s.feed.len(), 4);

        dispatch(&mut s, AppAction::MarkAllFeedRead);
        assert_eq!(s.unread_feed_count(), 0);

        let before = s.custom_lists.len();
        dispatch(&mut s, AppAction::AddCustomList { name: "".to_owned() });
        assert!(s.custom_list_error.is_some());
        dispatch(
            &mut s,
            AppAction::AddCustomList {
                name: "Weekend Picks".to_owned(),
            },
        );
        assert_eq!(s.custom_lists.len(), before + 1);
        dispatch(&mut s, AppAction::ConfirmDeleteCustomList { index: 0 });
        assert_eq!(s.custom_lists.len(), before);
    }

    #[test]
    fn list_pagination_slices_large_libraries_and_resets_on_filter_change() {
        let mut s = AppState::default();
        let template = s.media[0].clone();
        s.media.clear();
        for i in 0..331 {
            let mut m = template.clone();
            m.id = 10_000 + i;
            if let Some(e) = &mut m.list_entry {
                e.status = ListStatus::Planning;
                e.progress = 0;
            }
            s.media.push(m);
        }
        s.list_status = ListStatus::Planning;

        let (p1, info1) = s.current_list_page_items();
        assert_eq!(p1.len(), LIST_PER_PAGE as usize);
        assert_eq!(info1.total, 331);
        assert_eq!(info1.current_page, 1);
        assert_eq!(info1.last_page, 14);
        assert!(info1.has_next_page);

        let fx = dispatch(&mut s, AppAction::SetListPage(999));
        assert!(fx.contains(&AppEffect::ScrollToY(0.0)));
        let (last, info_last) = s.current_list_page_items();
        assert_eq!(info_last.current_page, 14);
        assert_eq!(last.len(), 331 - 13 * 24);
        assert!(!info_last.has_next_page);

        dispatch(&mut s, AppAction::SetListQuery("orbital".to_owned()));
        assert_eq!(s.list_page, 1);
        dispatch(&mut s, AppAction::SetListPage(3));
        dispatch(&mut s, AppAction::SetListSort(ListSort::Title));
        assert_eq!(s.list_page, 1);
    }

    #[test]
    fn signed_in_mutations_queue_offline_guard_rollback_retry_and_toast_expiry() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::RemoteMutation;

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 99,
                avatar_url: None,
            },
            host_online: true,
            ..AppState::default()
        };

        // 1. Online IncrementProgress emits ExecuteMutation(SaveEntry)
        let fx = dispatch(&mut s, AppAction::IncrementProgress { media_id: 101 });
        let save_mut = fx
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected ExecuteMutation(SaveEntry)");
        assert!(matches!(save_mut, RemoteMutation::SaveEntry { media_id: 101, .. }));
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );

        // 2. MutationFailed rolls back optimistic state and attaches Retry toast
        dispatch(
            &mut s,
            AppAction::MutationFailed {
                mutation: save_mut,
                message: "timeout".to_owned(),
                unauthorized: false,
            },
        );
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );
        let retry_toast_id = s.toasts.last().unwrap().id;
        assert!(s.toasts.last().unwrap().retry.is_some());

        // 3. Offline guard rejects retry and keeps state rolled back
        dispatch(&mut s, AppAction::SetHostOnline(false));
        let fx_off = dispatch(&mut s, AppAction::RetryToast { id: retry_toast_id });
        assert!(!fx_off.iter().any(|e| matches!(e, AppEffect::ExecuteMutation(_))));
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            8
        );
        let retry_toast_id_2 = s.toasts.last().unwrap().id;

        // 4. Going back online and retrying re-applies optimistically and emits ExecuteMutation
        dispatch(&mut s, AppAction::SetHostOnline(true));
        let fx_retry = dispatch(&mut s, AppAction::RetryToast { id: retry_toast_id_2 });
        assert!(fx_retry.iter().any(|e| matches!(e, AppEffect::ExecuteMutation(_))));
        assert_eq!(
            s.find_media(101).unwrap().list_entry.as_ref().unwrap().progress,
            9
        );

        // 5. Toast auto-dismiss expires after remaining_secs
        assert!(!s.toasts.is_empty());
        dispatch(&mut s, AppAction::TickToasts { dt_secs: 5.0 });
        assert!(s.toasts.is_empty());
    }

    #[test]
    fn browse_cache_evicts_least_recently_used_at_cap() {
        let mut s = AppState::default();
        for i in 0..(BROWSE_CACHE_MAX_ENTRIES + 5) {
            s.browse_cache_insert(format!("k{i}"), Vec::new(), PageInfo::default());
        }
        assert_eq!(s.browse_cache.len(), BROWSE_CACHE_MAX_ENTRIES);
        assert!(!s.browse_cache.contains_key("k0"));
        assert!(!s.browse_cache.contains_key("k4"));
        assert!(s.browse_cache.contains_key("k5"));

        // Touch k5 so k6 becomes the LRU entry to evict next.
        assert!(s.browse_cache_get("k5").is_some());
        s.browse_cache_insert("k_new".to_owned(), Vec::new(), PageInfo::default());
        assert_eq!(s.browse_cache.len(), BROWSE_CACHE_MAX_ENTRIES);
        assert!(s.browse_cache.contains_key("k5"));
        assert!(!s.browse_cache.contains_key("k6"));
    }

    #[test]
    fn live_browse_media_mutations_sync_across_caches_and_rollback() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::{MutationResult, RemoteMutation};

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 42,
                avatar_url: None,
            },
            ..Default::default()
        };
        let mut live_item = s.media[0].clone();
        live_item.id = 99_999;
        live_item.list_entry = None;
        live_item.is_favourite = false;
        live_item.favourites = 100;

        let ck = s.browse_cache_key(1);
        s.browse_live_items = vec![live_item.clone()];
        s.browse_live_active = true;
        s.browse_cache_insert(ck.clone(), vec![live_item.clone()], PageInfo::default());
        let mut det = MediaDetailData::default();
        det.recommendations.push(live_item.clone());
        s.detail_cache_insert(101, det);

        // 1. AddToPlanning works on a live Browse title NOT in `state.media`
        let fx = dispatch(&mut s, AppAction::AddToPlanning { media_id: 99_999 });
        let save_mut = fx
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected ExecuteMutation(SaveEntry)");
        assert!(matches!(save_mut, RemoteMutation::SaveEntry { media_id: 99_999, .. }));
        assert_eq!(
            s.media.iter().find(|m| m.id == 99_999).unwrap().list_entry.as_ref().unwrap().status,
            ListStatus::Planning
        );
        assert_eq!(
            s.browse_live_items[0].list_entry.as_ref().unwrap().status,
            ListStatus::Planning
        );
        assert_eq!(
            s.browse_cache.get(&ck).unwrap().0[0].list_entry.as_ref().unwrap().status,
            ListStatus::Planning
        );
        assert_eq!(
            s.detail_cache.get(&101).unwrap().recommendations[0]
                .list_entry
                .as_ref()
                .unwrap()
                .status,
            ListStatus::Planning
        );

        // 2. EntrySaved stamps entry id across all caches
        dispatch(
            &mut s,
            AppAction::MutationSucceeded(MutationResult::EntrySaved {
                media_id: 99_999,
                entry_id: Some(777),
                rate_limit: RateLimitState::default(),
            }),
        );
        assert_eq!(
            s.browse_live_items[0].list_entry.as_ref().unwrap().id,
            Some(777)
        );
        assert_eq!(
            s.browse_cache.get(&ck).unwrap().0[0].list_entry.as_ref().unwrap().id,
            Some(777)
        );

        // 3. ToggleFavouriteMedia works and rolls back across caches
        let fx_fav = dispatch(&mut s, AppAction::ToggleFavouriteMedia { media_id: 99_999 });
        let fav_mut = fx_fav
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected ToggleFavouriteMedia mutation");
        assert!(s.browse_live_items[0].is_favourite);
        assert_eq!(s.browse_live_items[0].favourites, 101);
        dispatch(
            &mut s,
            AppAction::MutationFailed {
                mutation: fav_mut,
                message: "boom".to_owned(),
                unauthorized: false,
            },
        );
        assert!(!s.browse_live_items[0].is_favourite);
        assert_eq!(s.browse_live_items[0].favourites, 100);

        // 4. RemoveEntry clears list_entry across all caches
        dispatch(&mut s, AppAction::RemoveEntry { media_id: 99_999 });
        assert!(s.media.iter().find(|m| m.id == 99_999).unwrap().list_entry.is_none());
        assert!(s.browse_live_items[0].list_entry.is_none());
        assert!(s.browse_cache.get(&ck).unwrap().0[0].list_entry.is_none());
        assert!(s.detail_cache.get(&101).unwrap().recommendations[0].list_entry.is_none());
    }

    #[test]
    fn browse_min_score_jump_filters_and_adult_toggle_trigger_fetch() {
        let mut s = AppState {
            browse_page: 3,
            ..Default::default()
        };
        s.nav.current = Route::Browse;

        let fx_score = dispatch(&mut s, AppAction::SetBrowseMinScore(80));
        assert_eq!(s.browse_page, 1);
        assert!(fx_score.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));

        s.browse_page = 2;
        let fx_genre = dispatch(
            &mut s,
            AppAction::JumpToBrowseGenre {
                media_type: MediaType::Anime,
                genre: "Action".to_owned(),
            },
        );
        assert_eq!(s.browse_page, 1);
        assert!(fx_genre.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));

        s.browse_page = 2;
        let fx_adult = dispatch(&mut s, AppAction::ToggleShowAdultContent);
        assert_eq!(s.browse_page, 1);
        assert!(s.settings.show_adult_content);
        assert!(fx_adult.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));
    }

    #[test]
    fn custom_lists_persist_sync_rollback_and_retry() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::RemoteMutation;

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 42,
                avatar_url: None,
            },
            ..Default::default()
        };
        let initial_len = s.custom_lists.len();

        // 1. AddCustomList persists locally + emits UpdateCustomLists mutation.
        let fx_add = dispatch(
            &mut s,
            AppAction::AddCustomList {
                name: "Weekend Picks".to_owned(),
            },
        );
        assert!(fx_add.contains(&AppEffect::PersistSettings));
        let add_mut = fx_add
            .iter()
            .find_map(|e| match e {
                AppEffect::ExecuteMutation(m) => Some(m.clone()),
                _ => None,
            })
            .expect("expected UpdateCustomLists mutation on add");
        assert!(matches!(add_mut, RemoteMutation::UpdateCustomLists { .. }));
        assert_eq!(s.custom_lists.len(), initial_len + 1);
        assert_eq!(
            s.settings.custom_lists.as_ref().map(Vec::len),
            Some(initial_len + 1)
        );

        // 2. MutationFailed rolls back both `custom_lists` and `settings.custom_lists`.
        let fx_fail = dispatch(
            &mut s,
            AppAction::MutationFailed {
                mutation: add_mut,
                message: "server error".to_owned(),
                unauthorized: false,
            },
        );
        assert!(fx_fail.contains(&AppEffect::PersistSettings));
        assert_eq!(s.custom_lists.len(), initial_len);
        assert_eq!(
            s.settings.custom_lists.as_ref().map(Vec::len),
            Some(initial_len)
        );
        let retry_id = s.toasts.last().unwrap().id;
        let fx_retry = dispatch(&mut s, AppAction::RetryToast { id: retry_id });
        assert!(fx_retry.iter().any(|e| matches!(
            e,
            AppEffect::ExecuteMutation(RemoteMutation::UpdateCustomLists { .. })
        )));
        assert_eq!(s.custom_lists.len(), initial_len + 1);

        // 3. ToggleCustomListPublic persists locally without sending an unnecessary UpdateCustomLists.
        let idx = s.custom_lists.len() - 1;
        let was_public = s.custom_lists[idx].is_public;
        let fx_toggle = dispatch(&mut s, AppAction::ToggleCustomListPublic { index: idx });
        assert!(fx_toggle.contains(&AppEffect::PersistSettings));
        assert!(!fx_toggle.iter().any(|e| matches!(
            e,
            AppEffect::ExecuteMutation(RemoteMutation::UpdateCustomLists { .. })
        )));
        assert_eq!(s.custom_lists[idx].is_public, !was_public);

        dispatch(&mut s, AppAction::SetHostOnline(false));
        let fx_off = dispatch(&mut s, AppAction::ConfirmDeleteCustomList { index: idx });
        assert!(!fx_off.iter().any(|e| matches!(e, AppEffect::ExecuteMutation(_))));
        assert!(!fx_off.contains(&AppEffect::PersistSettings));
        assert_eq!(s.custom_lists.len(), initial_len + 1);
    }

    #[test]
    fn entry_deleted_persists_only_changed_media_type() {
        use crate::api::mutations::MutationResult;

        let mut s = AppState::default();
        let fx = dispatch(
            &mut s,
            AppAction::MutationSucceeded(MutationResult::EntryDeleted {
                media_type: MediaType::Manga,
                rate_limit: RateLimitState::default(),
            }),
        );
        let persisted: Vec<MediaType> = fx
            .into_iter()
            .filter_map(|e| match e {
                AppEffect::PersistSyncedList { media_type, .. } => Some(media_type),
                _ => None,
            })
            .collect();
        assert_eq!(persisted, vec![MediaType::Manga]);
    }

    #[test]
    fn clear_cache_resets_all_in_memory_caches() {
        let mut s = AppState::default();
        s.browse_cache_insert("b1".to_owned(), Vec::new(), PageInfo::default());
        s.browse_live_items.push(s.media[0].clone());
        s.browse_live_active = true;
        s.detail_cache_insert(101, MediaDetailData::default());
        s.character_cache_insert(301, CharacterDetailData::default());
        s.staff_cache_insert(401, StaffDetailData::default());
        s.studio_cache_insert("s1".to_owned(), StudioDetailData::default());

        let fx = dispatch(&mut s, AppAction::ClearCache);
        assert!(fx.contains(&AppEffect::ClearCache));
        assert!(s.browse_cache.is_empty());
        assert!(s.browse_cache_order.is_empty());
        assert!(s.browse_live_items.is_empty());
        assert!(!s.browse_live_active);
        assert!(s.detail_cache.is_empty());
        assert!(s.character_cache.is_empty());
        assert!(s.staff_cache.is_empty());
        assert!(s.studio_cache.is_empty());
    }

    #[test]
    fn sign_out_emits_disk_wipe_and_clears_personal_state() {
        use crate::api::auth::AuthStatus;

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 42,
                avatar_url: None,
            },
            ..Default::default()
        };
        s.detail_cache_insert(101, MediaDetailData::default());
        s.browse_cache_insert("b1".to_owned(), Vec::new(), PageInfo::default());
        s.feed_live_loaded = true;
        assert!(s.media.iter().any(|m| m.list_entry.is_some()));

        let fx = dispatch(&mut s, AppAction::SignOut);
        let idx_wipe = fx
            .iter()
            .position(|e| matches!(e, AppEffect::DeleteSyncedLists))
            .expect("DeleteSyncedLists");
        let idx_tok = fx
            .iter()
            .position(|e| matches!(e, AppEffect::DeleteStoredToken))
            .expect("DeleteStoredToken");
        assert!(
            idx_wipe < idx_tok,
            "DeleteSyncedLists must run before DeleteStoredToken so epoch matches delete worker"
        );
        assert_eq!(s.auth_status, AuthStatus::SignedOut);
        assert!(s.media.iter().all(|m| m.list_entry.is_none() && !m.is_favourite));
        assert!(s.feed.is_empty());
        assert!(!s.feed_live_loaded);
        assert!(s.detail_cache.is_empty());
        assert!(s.browse_cache.is_empty());

        // Unauthorized sync failure must follow the exact same safe ordering & wipe.
        s.auth_status = AuthStatus::SignedIn {
            username: "tester".to_owned(),
            viewer_id: 42,
            avatar_url: None,
        };
        let fx_unauth = dispatch(
            &mut s,
            AppAction::SyncFailed {
                message: "expired".to_owned(),
                unauthorized: true,
            },
        );
        let uwipe = fx_unauth
            .iter()
            .position(|e| matches!(e, AppEffect::DeleteSyncedLists))
            .expect("DeleteSyncedLists on unauthorized");
        let utok = fx_unauth
            .iter()
            .position(|e| matches!(e, AppEffect::DeleteStoredToken))
            .expect("DeleteStoredToken on unauthorized");
        assert!(uwipe < utok);
        assert_eq!(s.auth_status, AuthStatus::SignedOut);
    }

    #[test]
    fn in_flight_request_deduplication_prevents_duplicate_fetches() {
        let mut s = AppState::default();
        let fx1 = dispatch(&mut s, AppAction::FetchMediaDetail { media_id: 101 });
        assert_eq!(fx1, vec![AppEffect::FetchMediaDetail { media_id: 101 }]);

        // Second identical request while in-flight is deduplicated cleanly.
        let fx2 = dispatch(&mut s, AppAction::FetchMediaDetail { media_id: 101 });
        assert!(fx2.is_empty());

        // Completing or failing clears the in-flight marker so retries work.
        dispatch(
            &mut s,
            AppAction::MediaDetailFailed {
                media_id: 101,
                message: "timeout".to_owned(),
            },
        );
        let fx3 = dispatch(&mut s, AppAction::FetchMediaDetail { media_id: 101 });
        assert_eq!(fx3, vec![AppEffect::FetchMediaDetail { media_id: 101 }]);
    }

    #[test]
    fn toggle_feed_like_sends_unoffset_server_id_and_skips_items_without_one() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::{RemoteMutation, encode_toggle_like_vars};

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 1,
                avatar_url: None,
            },
            feed: vec![
                FeedItem {
                    id: 3_000_088,
                    server_id: Some(88),
                    kind: FeedKind::Activity,
                    author: "tester".to_owned(),
                    message: "Watched ep 5".to_owned(),
                    time_label: "1m ago".to_owned(),
                    media_id: Some(21),
                    unread: false,
                    like_count: 1,
                    is_liked: false,
                },
                FeedItem {
                    id: 1_000_012,
                    server_id: None,
                    kind: FeedKind::Airing,
                    author: "AniList".to_owned(),
                    message: "Ep 5 aired".to_owned(),
                    time_label: "2m ago".to_owned(),
                    media_id: Some(21),
                    unread: false,
                    like_count: 0,
                    is_liked: false,
                },
            ],
            ..Default::default()
        };

        let fx = dispatch(&mut s, AppAction::ToggleFeedLike { id: 3_000_088 });
        let mut sent = None;
        for f in fx {
            if let AppEffect::ExecuteMutation(RemoteMutation::ToggleLike { id, server_id, .. }) = f {
                assert_eq!(id, 3_000_088);
                assert_eq!(server_id, 88);
                sent = Some(server_id);
            }
        }
        let vars = encode_toggle_like_vars(sent.expect("ToggleLike effect")).expect("vars");
        let doc = rune_json::parse(&vars).expect("json");
        assert_eq!(doc.root().get("id").and_then(|v| v.as_i64()), Some(88));

        let fx_no_server = dispatch(&mut s, AppAction::ToggleFeedLike { id: 1_000_012 });
        assert!(fx_no_server.is_empty());
    }

    #[test]
    fn browse_cache_key_includes_show_adult_content() {
        let mut s = AppState::default();
        s.settings.show_adult_content = false;
        let k_off = s.browse_cache_key(1);
        s.settings.show_adult_content = true;
        let k_on = s.browse_cache_key(1);
        assert_ne!(k_off, k_on);
    }

    #[test]
    fn browse_in_flight_supersedes_stale_key_and_ignores_stale_failure() {
        let mut s = AppState::default();
        let fx_a = dispatch(&mut s, AppAction::SetBrowseQuery("a".to_owned()));
        assert!(fx_a.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));
        let key_a = s.browse_cache_key(1);

        let fx_ab = dispatch(&mut s, AppAction::SetBrowseQuery("ab".to_owned()));
        assert!(fx_ab.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));
        let key_ab = s.browse_cache_key(1);
        assert!(!s.is_in_flight(&format!("browse|{key_a}")));
        assert!(s.is_in_flight(&format!("browse|{key_ab}")));

        // Returning to "a" re-emits FetchBrowsePage cleanly without leaking.
        let fx_a2 = dispatch(&mut s, AppAction::SetBrowseQuery("a".to_owned()));
        assert!(fx_a2.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));
        assert!(s.browse_loading);

        // Stale failure for "ab" must not stop active loading state for "a".
        dispatch(
            &mut s,
            AppAction::BrowseFetchFailed {
                cache_key: key_ab,
                message: "cancelled".to_owned(),
            },
        );
        assert!(s.browse_loading);
    }

    #[test]
    fn studio_actions_respect_in_flight_guard() {
        use crate::router::Route;
        let mut s = AppState::default();
        s.nav.current = Route::Studio { id: 9999 };
        let fx1 = dispatch(&mut s, AppAction::SetStudioPage(2));
        assert_eq!(fx1.iter().filter(|e| matches!(e, AppEffect::FetchStudioDetail { .. })).count(), 1);
        let fx2 = dispatch(&mut s, AppAction::SetStudioPage(2));
        assert_eq!(fx2.iter().filter(|e| matches!(e, AppEffect::FetchStudioDetail { .. })).count(), 0);

        let fx3 = dispatch(&mut s, AppAction::SetStudioSort(StudioSort::Popularity));
        assert_eq!(fx3.iter().filter(|e| matches!(e, AppEffect::FetchStudioDetail { .. })).count(), 1);
        let fx4 = dispatch(&mut s, AppAction::SetStudioSort(StudioSort::Popularity));
        assert_eq!(fx4.iter().filter(|e| matches!(e, AppEffect::FetchStudioDetail { .. })).count(), 0);

        let fx5 = dispatch(&mut s, AppAction::ToggleStudioMainOnly);
        assert_eq!(fx5.iter().filter(|e| matches!(e, AppEffect::FetchStudioDetail { .. })).count(), 1);
        // Toggling twice back to the same still-in-flight key is guarded.
        let _ = dispatch(&mut s, AppAction::ToggleStudioMainOnly);
        let fx6 = dispatch(&mut s, AppAction::ToggleStudioMainOnly);
        assert_eq!(fx6.iter().filter(|e| matches!(e, AppEffect::FetchStudioDetail { .. })).count(), 0);
    }

    #[test]
    fn set_browse_list_mode_resets_page_and_fetches() {
        use crate::router::Route;
        let mut s = AppState::default();
        s.nav.current = Route::Browse;
        s.browse_page = 2;
        let fx = dispatch(&mut s, AppAction::SetBrowseListMode(BrowseListMode::HideOnList));
        assert_eq!(s.browse_page, 1);
        assert!(fx.iter().any(|e| matches!(e, AppEffect::FetchBrowsePage { .. })));
    }

    #[test]
    fn pending_delete_after_save_deletes_orphaned_entry_and_cancels_on_readd() {
        use crate::api::auth::AuthStatus;
        use crate::api::mutations::{MutationResult, RemoteMutation};

        let mut s = AppState {
            auth_status: AuthStatus::SignedIn {
                username: "tester".to_owned(),
                viewer_id: 1,
                avatar_url: None,
            },
            ..Default::default()
        };
        let target_id = s
            .media
            .iter()
            .find(|m| m.list_entry.is_none())
            .expect("untracked fixture")
            .id;

        dispatch(&mut s, AppAction::AddToPlanning { media_id: target_id });
        // Update the unsaved optimistic entry with non-default fields before removing.
        if let Some(e) = s
            .media
            .iter_mut()
            .find(|m| m.id == target_id)
            .and_then(|m| m.list_entry.as_mut())
        {
            e.status = ListStatus::Current;
            e.progress = 3;
            e.score = 85;
            e.notes = "great pilot".to_owned();
        }
        dispatch(&mut s, AppAction::RemoveEntry { media_id: target_id });
        assert!(s.find_media(target_id).unwrap().list_entry.is_none());
        assert!(s.pending_delete_after_save.contains_key(&target_id));

        // Offline guard prevents emitting live DeleteEntry and rolls back cleanly.
        s.settings.offline_read_only = true;
        let fx_offline = dispatch(
            &mut s,
            AppAction::MutationSucceeded(MutationResult::EntrySaved {
                media_id: target_id,
                entry_id: Some(55),
                rate_limit: RateLimitState::default(),
            }),
        );
        assert!(!fx_offline.iter().any(|e| matches!(
            e,
            AppEffect::ExecuteMutation(RemoteMutation::DeleteEntry { .. })
        )));
        let restored = s.find_media(target_id).unwrap().list_entry.as_ref().expect("rolled back");
        assert_eq!(restored.id, Some(55));
        assert_eq!(restored.status, ListStatus::Current);
        assert_eq!(restored.progress, 3);
        assert_eq!(restored.score, 85);
        assert_eq!(restored.notes, "great pilot");

        // Online path emits DeleteEntry carrying the real removed MediaListEntry as rollback.
        s.settings.offline_read_only = false;
        if let Some(e) = s
            .media
            .iter_mut()
            .find(|m| m.id == target_id)
            .and_then(|m| m.list_entry.as_mut())
        {
            e.id = None;
        }
        dispatch(&mut s, AppAction::RemoveEntry { media_id: target_id });
        assert!(s.pending_delete_after_save.contains_key(&target_id));
        let fx = dispatch(
            &mut s,
            AppAction::MutationSucceeded(MutationResult::EntrySaved {
                media_id: target_id,
                entry_id: Some(56),
                rate_limit: RateLimitState::default(),
            }),
        );
        assert!(!s.pending_delete_after_save.contains_key(&target_id));
        let mut saw_real_rollback = false;
        for eff in fx {
            if let AppEffect::ExecuteMutation(RemoteMutation::DeleteEntry {
                media_id,
                entry_id,
                rollback,
                ..
            }) = eff
                && media_id == target_id
                && entry_id == 56
            {
                assert_eq!(rollback.id, Some(56));
                assert_eq!(rollback.status, ListStatus::Current);
                assert_eq!(rollback.progress, 3);
                assert_eq!(rollback.score, 85);
                assert_eq!(rollback.notes, "great pilot");
                saw_real_rollback = true;
            }
        }
        assert!(saw_real_rollback);

        // Re-adding before save arrives cancels the pending delete.
        dispatch(&mut s, AppAction::AddToPlanning { media_id: target_id });
        let toast_id2 = s.toasts.last().expect("toast").id;
        dispatch(&mut s, AppAction::UndoToast { id: toast_id2 });
        assert!(s.pending_delete_after_save.contains_key(&target_id));
        dispatch(&mut s, AppAction::AddToPlanning { media_id: target_id });
        assert!(!s.pending_delete_after_save.contains_key(&target_id));
        let fx2 = dispatch(
            &mut s,
            AppAction::MutationSucceeded(MutationResult::EntrySaved {
                media_id: target_id,
                entry_id: Some(66),
                rate_limit: RateLimitState::default(),
            }),
        );
        assert!(!fx2.iter().any(|e| matches!(
            e,
            AppEffect::ExecuteMutation(RemoteMutation::DeleteEntry { .. })
        )));
    }

    #[test]
    fn apply_synced_list_mirrors_add_update_and_remove_across_caches() {
        let mut s = AppState::default();
        let tracked = s
            .media
            .iter()
            .find(|m| m.media_type == MediaType::Anime && m.list_entry.is_some())
            .expect("tracked anime")
            .clone();
        let updated_src = s
            .media
            .iter()
            .find(|m| m.media_type == MediaType::Anime && m.id != tracked.id)
            .expect("second anime")
            .clone();
        let mut updated = updated_src.clone();
        let mut new_entry = tracked.list_entry.clone().unwrap();
        new_entry.progress = 77;
        updated.list_entry = Some(new_entry);

        s.browse_live_items = vec![tracked.clone(), updated_src.clone()];
        s.browse_cache_insert(
            "k1".to_owned(),
            vec![tracked.clone(), updated_src.clone()],
            PageInfo::default(),
        );
        s.detail_cache_insert(
            999,
            MediaDetailData {
                media_id: 999,
                recommendations: vec![tracked.clone(), updated_src.clone()],
                ..Default::default()
            },
        );

        // Sync contains `updated` (progress=77) and omits `tracked` (should be cleared to None).
        dispatch(
            &mut s,
            AppAction::ApplySyncedList {
                media_type: MediaType::Anime,
                items: vec![updated],
                custom_list_names: Vec::new(),
                rate_limit: RateLimitState::default(),
                from_cache: true,
            },
        );

        assert!(s.browse_live_items[0].list_entry.is_none());
        assert_eq!(
            s.browse_live_items[1].list_entry.as_ref().unwrap().progress,
            77
        );
        let cached_items = &s.browse_cache.get("k1").unwrap().0;
        assert!(cached_items[0].list_entry.is_none());
        assert_eq!(cached_items[1].list_entry.as_ref().unwrap().progress, 77);
        let recs = &s.detail_cache.get(&999).unwrap().recommendations;
        assert!(recs[0].list_entry.is_none());
        assert_eq!(recs[1].list_entry.as_ref().unwrap().progress, 77);
    }
