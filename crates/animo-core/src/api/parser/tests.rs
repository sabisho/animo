use crate::model::{FeedKind, SimpleDate, TitleLang};
use super::*;

    #[test]
    fn parses_media_detail_response_with_cast_staff_relations_reviews_and_stats() {
        let sample = r##"{
            "data": {
                "Media": {
                    "id": 21,
                    "startDate": { "year": 1999, "month": 10, "day": 20 },
                    "endDate": { "year": null, "month": null, "day": null },
                    "hashtag": "#ONEPIECE",
                    "synonyms": ["OP"],
                    "meanScore": 87,
                    "tags": [{ "name": "Pirates", "isMediaSpoiler": false }],
                    "studios": { "edges": [{ "isMain": false, "node": { "id": 9, "name": "Fuji TV" } }] },
                    "characters": {
                        "edges": [{
                            "role": "MAIN",
                            "node": { "id": 40, "name": { "full": "Monkey D. Luffy", "native": "モンキー・D・ルフィ" } },
                            "voiceActors": [{ "id": 95, "name": { "full": "Mayumi Tanaka", "native": "田中真弓" }, "languageV2": "Japanese" }]
                        }]
                    },
                    "staff": {
                        "edges": [{ "role": "Original Creator", "node": { "id": 1881, "name": { "full": "Eiichiro Oda", "native": "尾田栄一郎" } } }]
                    },
                    "relations": {
                        "edges": [{
                            "relationType": "ADAPTATION",
                            "node": {
                                "id": 30013,
                                "type": "MANGA",
                                "format": "MANGA",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" },
                                "coverImage": { "large": "https://s4.anilist.co/file/op.jpg" }
                            }
                        }]
                    },
                    "recommendations": { "nodes": [] },
                    "reviews": {
                        "nodes": [{
                            "id": 77,
                            "summary": "Timeless adventure",
                            "body": "Great worldbuilding.",
                            "rating": 120,
                            "score": 95,
                            "user": { "name": "nakama" }
                        }]
                    },
                    "stats": {
                        "statusDistribution": [
                            { "status": "CURRENT", "amount": 1000 },
                            { "status": "COMPLETED", "amount": 200 }
                        ],
                        "scoreDistribution": [
                            { "score": 90, "amount": 500 },
                            { "score": 80, "amount": 300 }
                        ]
                    }
                }
            }
        }"##;
        let d = parse_media_detail_response(sample).expect("parse detail");
        assert_eq!(d.media_id, 21);
        assert_eq!(d.start_date, Some(SimpleDate::new(1999, 10, 20)));
        assert_eq!(d.end_date, None);
        assert_eq!(d.hashtag.as_deref(), Some("#ONEPIECE"));
        assert_eq!(d.main_studio_id, None);
        assert_eq!(d.main_studio_name, None);
        assert_eq!(d.producers, vec!["Fuji TV"]);
        assert_eq!(d.cast.len(), 1);
        assert_eq!(d.cast[0].role, "Main");
        assert_eq!(d.cast[0].va_name.as_deref(), Some("Mayumi Tanaka"));
        assert_eq!(d.staff.len(), 1);
        assert_eq!(d.staff[0].name, "Eiichiro Oda");
        assert_eq!(d.relations.len(), 1);
        assert_eq!(d.relations[0].relation_label, "Adaptation");
        assert_eq!(d.reviews.len(), 1);
        assert_eq!(d.reviews[0].author, "nakama");
        assert_eq!(d.status_counts, [1000, 0, 200, 0, 0]);
        assert_eq!(d.score_buckets, vec![("80".to_owned(), 300), ("90".to_owned(), 500)]);
    }

    #[test]
    fn parses_anilist_browse_response_with_rune_json() {
        let sample = r##"{
            "data": {
                "Page": {
                    "media": [{
                        "id": 999,
                        "type": "ANIME",
                        "format": "TV",
                        "status": "RELEASING",
                        "isLicensed": true,
                        "title": { "romaji": "Hoshi no Kiroku", "english": "Star Log", "native": "星の記録" },
                        "episodes": 12,
                        "season": "FALL",
                        "seasonYear": 2026,
                        "averageScore": 86,
                        "popularity": 12000,
                        "genres": ["Sci-Fi", "Drama"],
                        "studios": { "nodes": [{ "id": 1, "name": "Studio Kumo" }] },
                        "nextAiringEpisode": { "episode": 4, "timeUntilAiring": 97200 },
                        "mediaListEntry": {
                            "status": "CURRENT",
                            "progress": 3,
                            "score": 85,
                            "private": false,
                            "startedAt": { "year": 2026, "month": 10, "day": 2 },
                            "updatedAt": 1766700000
                        }
                    }]
                }
            }
        }"##;

        let (items, _) = parse_browse_page_response(sample).expect("parse browse");
        assert_eq!(items.len(), 1);
        let m = &items[0];
        assert_eq!(m.id, 999);
        assert_eq!(m.title.english.as_deref(), Some("Star Log"));
        assert_eq!(m.studio, "Studio Kumo");
        assert_eq!(m.next_airing.as_ref().unwrap().label, "1d 3h");
        assert_eq!(m.list_entry.as_ref().unwrap().progress, 3);
        assert_eq!(
            m.list_entry.as_ref().unwrap().started_at,
            Some(SimpleDate::new(2026, 10, 2))
        );
    }

    #[test]
    fn parses_viewer_and_media_list_collection() {
        let viewer_json = r#"{"data":{"Viewer":{"id":42,"name":"sabisho"}}}"#;
        let v = parse_viewer_response(viewer_json).expect("viewer");
        assert_eq!(v.id, 42);
        assert_eq!(v.name, "sabisho");

        let list_json = r#"{
            "data": {
                "MediaListCollection": {
                    "lists": [{
                        "name": "Favorites",
                        "isCustomList": true,
                        "status": null,
                        "entries": [{
                            "status": "CURRENT",
                            "progress": 5,
                            "score": 90,
                            "private": true,
                            "notes": "Great",
                            "updatedAt": 1766700001,
                            "media": {
                                "id": 777,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "Test", "english": "Test Show", "native": "テスト" },
                                "episodes": 12,
                                "genres": ["Sci-Fi"],
                                "studios": { "nodes": [{ "id": 1, "name": "Studio X" }] }
                            }
                        }]
                    }]
                }
            }
        }"#;
        let (items, customs) = parse_media_list_collection(list_json).expect("list collection");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, 777);
        assert_eq!(items[0].list_entry.as_ref().unwrap().progress, 5);
        assert!(items[0].list_entry.as_ref().unwrap().private);
        assert_eq!(customs, vec!["Favorites".to_owned()]);
    }

    #[test]
    fn parses_character_staff_and_feed_responses() {
        let char_json = r#"{
            "data": {
                "Character": {
                    "id": 40,
                    "name": { "full": "Monkey D. Luffy", "native": "モンキー・D・ルフィ" },
                    "image": { "large": "https://s4.anilist.co/file/luffy.jpg" },
                    "description": "Captain of the Straw Hat Pirates.",
                    "gender": "Male",
                    "age": "19",
                    "dateOfBirth": { "year": null, "month": 5, "day": 5 },
                    "favourites": 140000,
                    "isFavourite": true,
                    "media": {
                        "edges": [{
                            "characterRole": "MAIN",
                            "node": {
                                "id": 21,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" },
                                "coverImage": { "large": "https://s4.anilist.co/file/op.jpg" }
                            },
                            "voiceActors": [{
                                "id": 95,
                                "name": { "full": "Mayumi Tanaka" },
                                "languageV2": "Japanese"
                            }]
                        }]
                    }
                }
            }
        }"#;
        let ch = parse_character_detail_response(char_json).expect("character parse");
        assert_eq!(ch.id, 40);
        assert_eq!(ch.name, "Monkey D. Luffy");
        assert_eq!(ch.birthday, Some(SimpleDate::new(0, 5, 5)));
        assert_eq!(ch.image_url.as_deref(), Some("https://s4.anilist.co/file/luffy.jpg"));
        assert_eq!(ch.appearances.len(), 1);
        assert_eq!(ch.appearances[0].va_staff_id, Some(95));

        let staff_json = r#"{
            "data": {
                "Staff": {
                    "id": 95,
                    "name": { "full": "Mayumi Tanaka", "native": "田中真弓" },
                    "image": { "large": "https://s4.anilist.co/file/tanaka.jpg" },
                    "languageV2": "Japanese",
                    "primaryOccupations": ["Voice Actor"],
                    "homeTown": "Tokyo, Japan",
                    "dateOfBirth": { "year": 1955, "month": 1, "day": 15 },
                    "yearsActive": [1978],
                    "description": "Veteran voice actress.",
                    "favourites": 8200,
                    "isFavourite": false,
                    "characterMedia": {
                        "edges": [{
                            "characterRole": "MAIN",
                            "node": {
                                "id": 21,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" }
                            },
                            "characters": [{
                                "id": 40,
                                "name": { "full": "Monkey D. Luffy" }
                            }]
                        }]
                    },
                    "staffMedia": {
                        "edges": [{
                            "staffRole": "Theme Song Performance",
                            "node": {
                                "id": 21,
                                "type": "ANIME",
                                "format": "TV",
                                "status": "RELEASING",
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" }
                            }
                        }]
                    }
                }
            }
        }"#;
        let st = parse_staff_detail_response(staff_json).expect("staff parse");
        assert_eq!(st.id, 95);
        assert_eq!(st.language.as_deref(), Some("Japanese"));
        assert_eq!(st.voiced_characters.len(), 1);
        assert_eq!(st.voiced_characters[0].character_id, 40);
        assert_eq!(st.production_credits.len(), 1);

        let feed_json = r#"{
            "data": {
                "notifPage": {
                    "notifications": [{
                        "__typename": "AiringNotification",
                        "id": 12,
                        "episode": 5,
                        "createdAt": 1766700000,
                        "media": {
                            "id": 21,
                            "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" }
                        }
                    }]
                },
                "actPage": {
                    "activities": [
                        {
                            "__typename": "TextActivity",
                            "id": 77,
                            "text": "<b>Great</b> episode!<br>img420(https://example.com/a.gif)",
                            "likeCount": 4,
                            "isLiked": true,
                            "createdAt": 1766700010,
                            "user": { "name": "sabisho" }
                        },
                        {
                            "__typename": "ListActivity",
                            "id": 88,
                            "status": "watched episode",
                            "progress": "5",
                            "likeCount": 1,
                            "isLiked": false,
                            "createdAt": 1766700005,
                            "user": { "name": "sabisho" },
                            "media": {
                                "id": 21,
                                "title": { "romaji": "ONE PIECE", "english": "One Piece", "native": "ワンピース" }
                            }
                        }
                    ]
                }
            }
        }"#;
        let feed = parse_feed_response(feed_json, TitleLang::English).expect("feed parse");
        assert_eq!(feed.len(), 3);
        assert_eq!(feed[0].kind, FeedKind::Activity);
        assert_eq!(feed[0].id, FEED_NS_TEXT_ACTIVITY | 77);
        assert_eq!(feed[0].server_id, Some(77));
        assert_eq!(feed[0].author, "sabisho");
        assert!(!feed[0].message.contains("<b>"));
        assert!(!feed[0].message.contains("img420("));
        assert_eq!(feed[1].kind, FeedKind::Activity);
        assert_eq!(feed[1].id, FEED_NS_LIST_ACTIVITY | 88);
        assert_eq!(feed[1].server_id, Some(88));
        assert_eq!(feed[2].kind, FeedKind::Airing);
        assert_eq!(feed[2].server_id, None);
        assert_eq!(feed[2].media_id, Some(21));

        let studio_json = r#"{
            "data": {
                "Studio": {
                    "id": 21,
                    "name": "MAPPA",
                    "isAnimationStudio": true,
                    "siteUrl": "https://anilist.co/studio/21",
                    "favourites": 42000,
                    "isFavourite": true,
                    "media": {
                        "pageInfo": { "currentPage": 1, "lastPage": 4, "hasNextPage": true, "total": 90 },
                        "nodes": [{
                            "id": 113415,
                            "type": "ANIME",
                            "format": "TV",
                            "status": "FINISHED",
                            "title": { "romaji": "Jujutsu Kaisen", "english": "JUJUTSU KAISEN", "native": "呪術廻戦" },
                            "episodes": 24,
                            "season": "FALL",
                            "seasonYear": 2020,
                            "averageScore": 86,
                            "popularity": 700000,
                            "coverImage": { "large": "https://s4.anilist.co/file/jjk.jpg" }
                        }]
                    }
                }
            }
        }"#;
        let studio = parse_studio_detail_response(studio_json).expect("studio parse");
        assert_eq!(studio.id, 21);
        assert_eq!(studio.name, "MAPPA");
        assert!(studio.is_animation_studio);
        assert_eq!(studio.site_url.as_deref(), Some("https://anilist.co/studio/21"));
        assert_eq!(studio.page_info.last_page, 4);
        assert_eq!(studio.page_info.total, 90);
        assert_eq!(studio.media.len(), 1);
        assert_eq!(studio.media[0].id, 113415);
    }

    #[test]
    fn extract_graphql_error_fast_paths_and_reports_errors() {
        assert_eq!(extract_graphql_error(r#"{"data":{"Viewer":{"id":1}}}"#), None);
        assert_eq!(
            extract_graphql_error(r#"{"errors":[{"message":"Unauthorized"}]}"#),
            Some("Unauthorized".to_owned())
        );
    }
