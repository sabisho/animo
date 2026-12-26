//! Parsers for rich AniList `Media`, `Character`, and `Staff` dossiers.

use crate::model::{
    CharacterAppearanceItem, CharacterDetailData, DetailCastItem, DetailRelationItem,
    DetailStaffItem, MediaDetailData, MediaTag, ReviewItem, StaffDetailData, StaffMediaCreditItem,
    StaffVoicedItem,
};

use super::{
    clean_str, humanize_enum, parse_birthday_date, parse_fuzzy_date, parse_image_url,
    parse_media_node, safe_url_str,
};

/// Parses `{ "data": { "Media": { ... } } }` returned by [`super::queries::MEDIA_DETAIL_QUERY`].
pub fn parse_media_detail_response(raw: &str) -> Result<MediaDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let m = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Media"))
        .ok_or_else(|| "Missing Media object in AniList detail response.".to_owned())?;
    let media_id = m
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Media.id in AniList detail response.".to_owned())? as i32;

    let start_date = m.get("startDate").and_then(parse_fuzzy_date);
    let end_date = m.get("endDate").and_then(parse_fuzzy_date);
    let hashtag = clean_str(m.get("hashtag"))
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let mean_score = m
        .get("meanScore")
        .and_then(|v| v.as_i64())
        .or_else(|| m.get("averageScore").and_then(|v| v.as_i64()))
        .unwrap_or(0) as i32;

    let synonyms = m
        .get("synonyms")
        .and_then(|v| v.iter_array())
        .map(|it| {
            it.filter_map(|x| clean_str(Some(x)))
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let studio_edges = m.get("studios").and_then(|s| s.get("edges"));
    let (main_studio_id, main_studio_name) = studio_edges
        .and_then(|e| e.iter_array())
        .and_then(|it| {
            for edge in it {
                if !edge.get("isMain").and_then(|v| v.as_bool()).unwrap_or(false) {
                    continue;
                }
                if let Some(node) = edge.get("node") {
                    let id = node.get("id").and_then(|v| v.as_i64()).map(|v| v as i32)?;
                    let name = clean_str(node.get("name"));
                    return Some((Some(id), name));
                }
            }
            None
        })
        .unwrap_or((None, None));

    let producers = studio_edges
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter(|edge| !edge.get("isMain").and_then(|v| v.as_bool()).unwrap_or(false))
                .filter_map(|edge| clean_str(edge.get("node").and_then(|n| n.get("name"))))
                .take(4)
                .collect()
        })
        .unwrap_or_default();

    let tags = m
        .get("tags")
        .and_then(|v| v.iter_array())
        .map(|it| {
            it.filter_map(|tg| {
                let name = clean_str(tg.get("name"))?.trim().to_owned();
                if name.is_empty() {
                    return None;
                }
                let is_spoiler = tg
                    .get("isMediaSpoiler")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                Some(MediaTag {
                    name,
                    is_spoiler,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let cast = m
        .get("characters")
        .and_then(|c| c.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let node = edge.get("node")?;
                let character_id = node.get("id")?.as_i64()? as i32;
                let name_obj = node.get("name");
                let character_name = clean_str(name_obj.and_then(|n| n.get("full")))
                    .unwrap_or_else(|| "Unknown".to_owned());
                let character_native =
                    clean_str(name_obj.and_then(|n| n.get("native"))).unwrap_or_default();
                let character_image_url = node
                    .get("image")
                    .and_then(|im| im.get("large"))
                    .and_then(safe_url_str);
                let role = edge
                    .get("role")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Role".to_owned());
                let va = edge
                    .get("voiceActors")
                    .and_then(|v| v.iter_array())
                    .and_then(|mut arr| arr.next());
                let (va_staff_id, va_name, va_native, va_language, va_image_url) = match va {
                    Some(v) => (
                        v.get("id").and_then(|x| x.as_i64()).map(|x| x as i32),
                        clean_str(v.get("name").and_then(|n| n.get("full"))),
                        clean_str(v.get("name").and_then(|n| n.get("native"))),
                        clean_str(v.get("languageV2")),
                        v.get("image")
                            .and_then(|im| im.get("large"))
                            .and_then(safe_url_str),
                    ),
                    None => (None, None, None, None, None),
                };
                Some(DetailCastItem {
                    character_id,
                    character_name,
                    character_native,
                    character_image_url,
                    role,
                    va_staff_id,
                    va_name,
                    va_native,
                    va_language,
                    va_image_url,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let staff = m
        .get("staff")
        .and_then(|s| s.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let node = edge.get("node")?;
                let staff_id = node.get("id")?.as_i64()? as i32;
                let name = clean_str(node.get("name").and_then(|n| n.get("full")))
                    .unwrap_or_else(|| "Unknown".to_owned());
                let native_name =
                    clean_str(node.get("name").and_then(|n| n.get("native"))).unwrap_or_default();
                let role = clean_str(edge.get("role")).unwrap_or_else(|| "Staff".to_owned());
                let image_url = node
                    .get("image")
                    .and_then(|im| im.get("large"))
                    .and_then(safe_url_str);
                Some(DetailStaffItem {
                    staff_id,
                    name,
                    native_name,
                    role,
                    image_url,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let relations = m
        .get("relations")
        .and_then(|r| r.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let rel_type = edge
                    .get("relationType")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Related".to_owned());
                let node = edge.get("node")?;
                let media = parse_media_node(node)?;
                Some(DetailRelationItem {
                    media_id: media.id,
                    relation_label: rel_type,
                    media,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let recommendations = m
        .get("recommendations")
        .and_then(|r| r.get("nodes"))
        .and_then(|n| n.iter_array())
        .map(|it| {
            it.filter_map(|node| {
                let rec = node.get("mediaRecommendation")?;
                parse_media_node(rec)
            })
            .collect()
        })
        .unwrap_or_default();

    let reviews = m
        .get("reviews")
        .and_then(|r| r.get("nodes"))
        .and_then(|n| n.iter_array())
        .map(|it| {
            it.filter_map(|rev| {
                let id = rev.get("id")?.as_i64()? as i32;
                let summary =
                    clean_str(rev.get("summary")).unwrap_or_else(|| "Review".to_owned());
                let body = clean_str(rev.get("body")).unwrap_or_default();
                let helpful_count = rev.get("rating").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let score = rev.get("score").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let author = clean_str(rev.get("user").and_then(|u| u.get("name")))
                    .unwrap_or_else(|| "AniList user".to_owned());
                let has_spoiler = body.contains("~!");
                Some(ReviewItem {
                    id,
                    author,
                    score,
                    helpful_count,
                    summary,
                    body,
                    has_spoiler,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    let mut status_counts = [0u32; 5];
    if let Some(arr) = m
        .get("stats")
        .and_then(|s| s.get("statusDistribution"))
        .and_then(|v| v.iter_array())
    {
        for item in arr {
            let amt = item.get("amount").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32;
            match item.get("status").and_then(|v| v.as_str()).unwrap_or("") {
                "CURRENT" => status_counts[0] = amt,
                "PLANNING" => status_counts[1] = amt,
                "COMPLETED" => status_counts[2] = amt,
                "PAUSED" => status_counts[3] = amt,
                "DROPPED" => status_counts[4] = amt,
                _ => {}
            }
        }
    }

    let mut score_buckets: Vec<(i32, u32)> = Vec::new();
    if let Some(arr) = m
        .get("stats")
        .and_then(|s| s.get("scoreDistribution"))
        .and_then(|v| v.iter_array())
    {
        for item in arr {
            if let (Some(sc), Some(amt)) = (
                item.get("score").and_then(|v| v.as_i64()),
                item.get("amount").and_then(|v| v.as_i64()),
            ) {
                score_buckets.push((sc as i32, amt.max(0) as u32));
            }
        }
    }
    score_buckets.sort_by_key(|(sc, _)| *sc);
    let score_buckets = score_buckets
        .into_iter()
        .map(|(sc, amt)| (sc.to_string(), amt))
        .collect();

    Ok(MediaDetailData {
        media_id,
        start_date,
        end_date,
        hashtag,
        synonyms,
        main_studio_id,
        main_studio_name,
        producers,
        tags,
        cast,
        staff,
        relations,
        reviews,
        recommendations,
        status_counts,
        score_buckets,
        mean_score,
    })
}

/// Parses `{ "data": { "Character": { ... } } }` returned by `CHARACTER_DETAIL_QUERY`.
pub fn parse_character_detail_response(raw: &str) -> Result<CharacterDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let c = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Character"))
        .ok_or_else(|| "Missing Character object in AniList response.".to_owned())?;
    let id = c
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Character.id.".to_owned())? as i32;
    let name_obj = c.get("name");
    let name = clean_str(name_obj.and_then(|n| n.get("full")))
        .unwrap_or_else(|| "Unknown".to_owned());
    let native_name = clean_str(name_obj.and_then(|n| n.get("native"))).unwrap_or_default();
    let appearances = c
        .get("media")
        .and_then(|m| m.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let media = parse_media_node(edge.get("node")?)?;
                let role = edge
                    .get("characterRole")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Role".to_owned());
                let va = edge
                    .get("voiceActors")
                    .and_then(|v| v.iter_array())
                    .and_then(|mut a| a.next());
                let (va_staff_id, va_name, va_language) = match va {
                    Some(v) => (
                        v.get("id").and_then(|x| x.as_i64()).map(|x| x as i32),
                        clean_str(v.get("name").and_then(|n| n.get("full"))),
                        clean_str(v.get("languageV2")),
                    ),
                    None => (None, None, None),
                };
                Some(CharacterAppearanceItem {
                    media,
                    role,
                    va_staff_id,
                    va_name,
                    va_language,
                })
            })
            .collect()
        })
        .unwrap_or_default();

    Ok(CharacterDetailData {
        id,
        name,
        native_name,
        image_url: parse_image_url(c),
        description: clean_str(c.get("description")).unwrap_or_default(),
        gender: clean_str(c.get("gender")),
        age: clean_str(c.get("age")),
        birthday: c.get("dateOfBirth").and_then(parse_birthday_date),
        favourites: c.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        is_favourite: c
            .get("isFavourite")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        appearances,
    })
}

/// Parses `{ "data": { "Staff": { ... } } }` returned by `STAFF_DETAIL_QUERY`.
pub fn parse_staff_detail_response(raw: &str) -> Result<StaffDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let s = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Staff"))
        .ok_or_else(|| "Missing Staff object in AniList response.".to_owned())?;
    let id = s
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Staff.id.".to_owned())? as i32;
    let name_obj = s.get("name");
    let name = clean_str(name_obj.and_then(|n| n.get("full")))
        .unwrap_or_else(|| "Unknown".to_owned());
    let native_name = clean_str(name_obj.and_then(|n| n.get("native"))).unwrap_or_default();
    let occupations = s
        .get("primaryOccupations")
        .and_then(|v| v.iter_array())
        .map(|it| {
            it.filter_map(|x| clean_str(Some(x)))
                .map(|x| x.trim().to_owned())
                .filter(|x| !x.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let years_active = s
        .get("yearsActive")
        .and_then(|v| v.iter_array())
        .map(|it| it.filter_map(|x| x.as_i64().map(|y| y as i32)).collect())
        .unwrap_or_default();
    let voiced_characters = s
        .get("characterMedia")
        .and_then(|m| m.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let media = parse_media_node(edge.get("node")?)?;
                let role = edge
                    .get("characterRole")
                    .and_then(|v| v.as_str())
                    .map(humanize_enum)
                    .unwrap_or_else(|| "Role".to_owned());
                let ch = edge
                    .get("characters")
                    .and_then(|v| v.iter_array())
                    .and_then(|mut a| a.next())?;
                let character_id = ch.get("id")?.as_i64()? as i32;
                let character_name = clean_str(ch.get("name").and_then(|n| n.get("full")))
                    .unwrap_or_else(|| "Character".to_owned());
                Some(StaffVoicedItem {
                    character_id,
                    character_name,
                    role,
                    media,
                })
            })
            .collect()
        })
        .unwrap_or_default();
    let production_credits = s
        .get("staffMedia")
        .and_then(|m| m.get("edges"))
        .and_then(|e| e.iter_array())
        .map(|it| {
            it.filter_map(|edge| {
                let media = parse_media_node(edge.get("node")?)?;
                let role = clean_str(edge.get("staffRole")).unwrap_or_else(|| "Staff".to_owned());
                Some(StaffMediaCreditItem { role, media })
            })
            .collect()
        })
        .unwrap_or_default();

    Ok(StaffDetailData {
        id,
        name,
        native_name,
        image_url: parse_image_url(s),
        language: clean_str(s.get("languageV2")),
        occupations,
        hometown: clean_str(s.get("homeTown"))
            .map(|x| x.trim().to_owned())
            .filter(|x| !x.is_empty()),
        birthday: s.get("dateOfBirth").and_then(parse_birthday_date),
        years_active,
        description: clean_str(s.get("description")).unwrap_or_default(),
        favourites: s.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        is_favourite: s
            .get("isFavourite")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        voiced_characters,
        production_credits,
    })
}

