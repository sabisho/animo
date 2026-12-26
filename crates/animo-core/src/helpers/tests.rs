use super::*;

    fn sample_anime() -> Media {
        crate::fixtures::synthetic_media()
            .into_iter()
            .find(|m| m.id == 101)
            .expect("sample anime fixture")
    }

    fn sample_manga() -> Media {
        crate::fixtures::synthetic_media()
            .into_iter()
            .find(|m| m.id == 202)
            .expect("sample manga fixture")
    }

    #[test]
    fn format_card_meta_matches_finalized_rules() {
        let anime = sample_anime();
        assert_eq!(format_card_meta(&anime, true), "TV · Ep 9 in 1d 4h");

        let mut airing_no_cd = sample_anime();
        airing_no_cd.next_airing = None;
        assert_eq!(format_card_meta(&airing_no_cd, true), "TV · Airing · 2026");

        let mut movie = sample_anime();
        movie.format = MediaFormat::Movie;
        movie.status = MediaStatus::Finished;
        movie.next_airing = None;
        movie.duration = Some(112);
        movie.season_year = Some(2025);
        assert_eq!(format_card_meta(&movie, true), "Movie · 112 min · 2025");
        assert_eq!(format_card_meta(&movie, false), "Movie · Released 2025");

        let mut ova = movie.clone();
        ova.format = MediaFormat::Ova;
        ova.season_year = Some(2026);
        assert_eq!(format_card_meta(&ova, true), "OVA · Finished 2026");

        let mut upcoming = airing_no_cd.clone();
        upcoming.format = MediaFormat::Ona;
        upcoming.status = MediaStatus::NotYetReleased;
        upcoming.season = Some(MediaSeason::Summer);
        assert_eq!(format_card_meta(&upcoming, false), "ONA · Summer 2026");
        upcoming.season = None;
        assert_eq!(format_card_meta(&upcoming, false), "ONA · Upcoming");

        let mut hiatus = airing_no_cd.clone();
        hiatus.status = MediaStatus::Hiatus;
        assert_eq!(format_card_meta(&hiatus, true), "TV · On hiatus");

        let mut cancelled = airing_no_cd;
        cancelled.status = MediaStatus::Cancelled;
        cancelled.season_year = Some(2025);
        assert_eq!(format_card_meta(&cancelled, true), "TV · Cancelled 2025");

        let manga = sample_manga();
        assert_eq!(format_card_meta(&manga, true), "Manga · 6 vol · 2022");

        let mut ongoing_manga = manga.clone();
        ongoing_manga.status = MediaStatus::Releasing;
        ongoing_manga.season_year = Some(2021);
        assert_eq!(
            format_card_meta(&ongoing_manga, true),
            "Manga · Ongoing 2021"
        );

        let mut hiatus_novel = manga.clone();
        hiatus_novel.format = MediaFormat::Novel;
        hiatus_novel.status = MediaStatus::Hiatus;
        hiatus_novel.volumes = Some(4);
        assert_eq!(
            format_card_meta(&hiatus_novel, true),
            "Novel · On hiatus · 4 vol"
        );
        hiatus_novel.volumes = None;
        assert_eq!(format_card_meta(&hiatus_novel, true), "Novel · On hiatus");

        let mut one_shot = manga;
        one_shot.format = MediaFormat::OneShot;
        one_shot.season_year = Some(2025);
        assert_eq!(format_card_meta(&one_shot, false), "One-shot · 2025");
    }

    #[test]
    fn format_score_supports_all_five_formats() {
        assert_eq!(format_score(0, ScoreFormat::Point100), "—");
        assert_eq!(format_score(84, ScoreFormat::Point100), "84");
        assert_eq!(format_score(84, ScoreFormat::Point10Decimal), "8.4");
        assert_eq!(format_score(84, ScoreFormat::Point10), "8");
        assert_eq!(format_score(84, ScoreFormat::Point5), "★★★★");
        assert_eq!(format_score(80, ScoreFormat::Point3), "GOOD");
        assert_eq!(format_score(60, ScoreFormat::Point3), "AVG");
        assert_eq!(format_score(30, ScoreFormat::Point3), "POOR");
    }

    #[test]
    fn matches_media_query_checks_all_fields() {
        let anime = sample_anime();
        assert!(matches_media_query(&anime, "", TitleLang::English));
        assert!(matches_media_query(&anime, "orbital", TitleLang::English));
        assert!(matches_media_query(&anime, "kidou", TitleLang::English));
        assert!(matches_media_query(&anime, "軌道", TitleLang::English));
        assert!(matches_media_query(&anime, "kumo", TitleLang::English));
        assert!(matches_media_query(&anime, "sci-fi", TitleLang::English));
        assert!(matches_media_query(&anime, "space", TitleLang::English));
        assert!(!matches_media_query(&anime, "mecha", TitleLang::English));
    }

    #[test]
    fn normalize_auto_entry_and_default_private_behave_consistently() {
        let today = SimpleDate::new(2026, 12, 26);
        let settings = Settings {
            default_private: true,
            auto_start_date: true,
            auto_complete: true,
            ..Settings::default()
        };

        let mut entry = create_entry_with_defaults(ListStatus::Current, 0, &settings, today, 100);
        assert!(entry.private);
        assert!(entry.started_at.is_none());

        entry.progress = 1;
        assert!(!normalize_auto_entry(
            &mut entry,
            Some(12),
            &settings,
            today,
            101
        ));
        assert_eq!(entry.started_at, Some(today));
        assert_eq!(entry.updated_at, 101);

        entry.progress = 12;
        assert!(normalize_auto_entry(
            &mut entry,
            Some(12),
            &settings,
            today,
            102
        ));
        assert_eq!(entry.status, ListStatus::Completed);
        assert_eq!(entry.completed_at, Some(today));

        let mut manual =
            create_entry_with_defaults(ListStatus::Completed, 3, &settings, today, 200);
        assert!(!normalize_auto_entry(
            &mut manual,
            Some(12),
            &settings,
            today,
            201
        ));
        assert_eq!(manual.progress, 12);
        assert_eq!(manual.completed_at, Some(today));
    }

    #[test]
    fn unit_label_and_total_of_match_media_type() {
        let anime = sample_anime();
        let manga = sample_manga();
        assert_eq!(unit_label(anime.media_type), "EP");
        assert_eq!(total_of(&anime), Some(12));
        assert_eq!(unit_label(manga.media_type), "CH");
        assert_eq!(total_of(&manga), Some(48));
    }

    #[test]
    fn status_text_handles_all_entries_without_leaking_enums() {
        assert_eq!(status_text(ListStatus::All, MediaType::Anime), "All Entries");
        assert_eq!(status_text(ListStatus::All, MediaType::Manga), "All Entries");
        assert_eq!(
            status_text(ListStatus::Current, MediaType::Anime),
            "Watching"
        );
        assert_eq!(
            status_text(ListStatus::Current, MediaType::Manga),
            "Reading"
        );
        assert_eq!(
            status_text(ListStatus::Planning, MediaType::Anime),
            "Plan to Watch"
        );
        assert_eq!(
            status_text(ListStatus::Planning, MediaType::Manga),
            "Plan to Read"
        );
        assert_eq!(
            status_text(ListStatus::Repeating, MediaType::Anime),
            "Rewatching"
        );
        assert_eq!(
            status_text(ListStatus::Repeating, MediaType::Manga),
            "Rereading"
        );
    }

    #[test]
    fn secondary_titles_cycle_positions_across_all_three_languages() {
        let mut media = crate::fixtures::synthetic_media()[0].clone();
        media.title.english = Some("Orbital Drift".to_owned());
        media.title.romaji = "Kidou no Nagare".to_owned();
        media.title.native = "軌道の流れ".to_owned();

        assert_eq!(preferred_title(&media, TitleLang::English), "Orbital Drift");
        assert_eq!(
            secondary_titles(&media, TitleLang::English),
            vec!["Kidou no Nagare", "軌道の流れ"]
        );

        assert_eq!(preferred_title(&media, TitleLang::Romaji), "Kidou no Nagare");
        assert_eq!(
            secondary_titles(&media, TitleLang::Romaji),
            vec!["Orbital Drift", "軌道の流れ"]
        );

        assert_eq!(preferred_title(&media, TitleLang::Native), "軌道の流れ");
        assert_eq!(
            secondary_titles(&media, TitleLang::Native),
            vec!["Orbital Drift", "Kidou no Nagare"]
        );

        // Deduplicates when English equals Romaji.
        media.title.english = Some("ONE PIECE".to_owned());
        media.title.romaji = "ONE PIECE".to_owned();
        media.title.native = "ワンピース".to_owned();
        assert_eq!(secondary_titles(&media, TitleLang::English), vec!["ワンピース"]);
        assert_eq!(secondary_titles(&media, TitleLang::Native), vec!["ONE PIECE"]);
    }

    #[test]
    fn format_compact_count_formats_counts_without_rank_prefix() {
        assert_eq!(format_compact_count(-5), "0");
        assert_eq!(format_compact_count(14), "14");
        assert_eq!(format_compact_count(842), "842");
        assert_eq!(format_compact_count(1_250), "1.2k");
        assert_eq!(format_compact_count(41_200), "41.2k");
        assert_eq!(format_compact_count(120_450), "120k");
        assert_eq!(format_compact_count(1_300_000), "1.3M");
    }

    #[test]
    fn parse_rich_review_strips_html_embeds_dividers_and_keeps_bold() {
        let raw = "<center><a>Considerations</a></center>\n===★===\n═══★═══\n<center>━━━✦━━━</center>\n<b>Great</b> show!\nimg420(https://media1.tenor.com/m/abc.gif)\n**Must watch** ~!secret!~";
        let paras = parse_rich_review(raw);
        let joined = paras
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!joined.contains("<center>"));
        assert!(!joined.contains("<a>"));
        assert!(!joined.contains("img420("));
        assert!(!joined.contains("tenor.com"));
        assert!(!joined.contains("~!"));
        assert!(!joined.contains('═'));
        assert!(!joined.contains('━'));
        assert!(!joined.contains('★'));
        assert!(joined.contains("Considerations"));
        assert!(joined.contains("Great show!"));
        assert!(joined.contains("Must watch"));
    }

    #[test]
    fn parse_rich_synopsis_strips_br_decodes_entities_and_keeps_bold_italic() {
        let raw = "Hello <b>world</b> &amp; <i>friends</i>!<br><br>(Source: &#39;Crunchyroll&#39;)";
        let paras = parse_rich_synopsis(raw);
        assert_eq!(paras.len(), 2);
        assert_eq!(paras[0].text, "Hello world & friends!");
        assert!(paras[0].spans.iter().any(|s| s.bold && &paras[0].text[s.start..s.end] == "world"));
        assert!(paras[0].spans.iter().any(|s| s.italic && &paras[0].text[s.start..s.end] == "friends"));
        assert_eq!(paras[1].text, "(Source: 'Crunchyroll')");
    }

    #[test]
    fn format_airing_readable_handles_multibyte_utf8_without_panicking() {
        assert_eq!(format_airing_readable(1, "約2日"), "Ep 1 in 約2日");
        assert_eq!(format_airing_readable(1, "é1d"), "Ep 1 in é1d");
        assert_eq!(format_airing_readable(9, "In 01d 04h"), "Ep 9 in 1d 4h");
    }

    #[test]
    fn parse_rich_review_preserves_plain_text_lines() {
        let paras = parse_rich_review("Simple plain text line.\n\nSecond paragraph.");
        assert_eq!(paras.len(), 2);
        assert_eq!(paras[0].text, "Simple plain text line.");
        assert_eq!(paras[1].text, "Second paragraph.");
    }

    #[test]
    fn sanitize_display_text_and_synopsis_strip_control_and_bidi_chars() {
        let raw = "Hello &#x202E;world&#x1b;test&#0;! \u{2066}rtl\u{2069}\u{0085}ok";
        let paras = parse_rich_synopsis(raw);
        assert_eq!(paras.len(), 1);
        assert!(!paras[0].text.contains('\u{202E}'));
        assert!(!paras[0].text.contains('\u{001B}'));
        assert!(!paras[0].text.contains('\0'));
        assert!(!paras[0].text.contains('\u{2066}'));
        assert!(!paras[0].text.contains('\u{2069}'));
        assert!(!paras[0].text.contains('\u{0085}'));
        assert_eq!(paras[0].text, "Hello worldtest! rtlok");

        // Unclosed `<` runs must finish linearly without skipping past 128 bytes.
        let unclosed = format!("{}<b>bold</b>", "<".repeat(200));
        let p2 = parse_rich_synopsis(&unclosed);
        assert_eq!(p2.len(), 1);
        assert!(p2[0].text.contains("bold"));
    }
