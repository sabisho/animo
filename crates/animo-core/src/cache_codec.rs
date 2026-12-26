//! Compact `rune_json` codecs for disk-cached `Browse`, `Detail`, `Character`, `Staff`,
//! `Studio`, and `Feed` payloads stored inside versioned cache envelopes.

use rune_json::{JsonError, JsonWriter, Node};

use crate::codec::{parse_media_obj, parse_simple_date, write_media_obj, write_simple_date_obj};
use crate::model::{
    CharacterAppearanceItem, CharacterDetailData, DetailCastItem, DetailRelationItem,
    DetailStaffItem, FeedItem, FeedKind, Media, MediaDetailData, MediaTag, PageInfo, ReviewItem,
    StaffDetailData, StaffMediaCreditItem, StaffVoicedItem, StudioDetailData,
};

fn write_opt_str(w: &mut JsonWriter<'_, String>, key: &str, val: Option<&str>) -> Result<(), JsonError> {
    if let Some(s) = val {
        w.field_str(key, s)?;
    }
    Ok(())
}

fn write_opt_i32(w: &mut JsonWriter<'_, String>, key: &str, val: Option<i32>) -> Result<(), JsonError> {
    if let Some(v) = val {
        w.field_i64(key, v as i64)?;
    }
    Ok(())
}

fn write_page_info(w: &mut JsonWriter<'_, String>, pi: PageInfo) -> Result<(), JsonError> {
    w.begin_object()?;
    w.field_i64("current_page", pi.current_page as i64)?;
    w.field_i64("last_page", pi.last_page as i64)?;
    w.field_bool("has_next_page", pi.has_next_page)?;
    w.field_i64("total", pi.total as i64)?;
    w.end_object()
}

fn parse_page_info(n: Node<'_>) -> PageInfo {
    PageInfo {
        current_page: n.get("current_page").and_then(|v| v.as_i64()).unwrap_or(1).max(1) as u32,
        last_page: n.get("last_page").and_then(|v| v.as_i64()).unwrap_or(1).max(1) as u32,
        has_next_page: n.get("has_next_page").and_then(|v| v.as_bool()).unwrap_or(false),
        total: n.get("total").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32,
    }
}

pub fn write_browse_page(
    w: &mut JsonWriter<'_, String>,
    items: &[Media],
    info: PageInfo,
) -> Result<(), JsonError> {
    w.begin_object()?;
    w.key("page_info")?;
    write_page_info(w, info)?;
    w.key("items")?;
    w.begin_array()?;
    for m in items {
        write_media_obj(w, m)?;
    }
    w.end_array()?;
    w.end_object()
}

pub fn parse_browse_page_node(root: Node<'_>) -> (Vec<Media>, PageInfo) {
    let info = root.get("page_info").map(parse_page_info).unwrap_or_default();
    let mut items = Vec::new();
    if let Some(arr) = root.get("items").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(m) = parse_media_obj(n) {
                items.push(m);
            }
        }
    }
    (items, info)
}

pub fn browse_page_to_json(items: &[Media], info: PageInfo) -> Result<String, JsonError> {
    let mut out = String::with_capacity(items.len() * 256 + 64);
    let mut w = JsonWriter::compact(&mut out);
    write_browse_page(&mut w, items, info)?;
    w.finish()?;
    Ok(out)
}

pub fn browse_page_from_json(raw: &str) -> Result<(Vec<Media>, PageInfo), JsonError> {
    let doc = rune_json::parse(raw)?;
    Ok(parse_browse_page_node(doc.root()))
}

pub fn write_media_detail(w: &mut JsonWriter<'_, String>, d: &MediaDetailData) -> Result<(), JsonError> {
    w.begin_object()?;
    w.field_i64("media_id", d.media_id as i64)?;
    if let Some(sd) = d.start_date {
        w.key("start_date")?;
        write_simple_date_obj(w, sd)?;
    }
    if let Some(ed) = d.end_date {
        w.key("end_date")?;
        write_simple_date_obj(w, ed)?;
    }
    write_opt_str(w, "hashtag", d.hashtag.as_deref())?;
    write_opt_i32(w, "main_studio_id", d.main_studio_id)?;
    write_opt_str(w, "main_studio_name", d.main_studio_name.as_deref())?;

    w.key("synonyms")?;
    w.begin_array()?;
    for s in &d.synonyms {
        w.str(s)?;
    }
    w.end_array()?;

    w.key("producers")?;
    w.begin_array()?;
    for p in &d.producers {
        w.str(p)?;
    }
    w.end_array()?;

    w.key("tags")?;
    w.begin_array()?;
    for tag in &d.tags {
        w.begin_object()?;
        w.field_str("name", &tag.name)?;
        w.field_bool("is_spoiler", tag.is_spoiler)?;
        w.end_object()?;
    }
    w.end_array()?;

    w.key("cast")?;
    w.begin_array()?;
    for c in &d.cast {
        w.begin_object()?;
        w.field_i64("character_id", c.character_id as i64)?;
        w.field_str("character_name", &c.character_name)?;
        w.field_str("character_native", &c.character_native)?;
        write_opt_str(w, "character_image_url", c.character_image_url.as_deref())?;
        w.field_str("role", &c.role)?;
        write_opt_i32(w, "va_staff_id", c.va_staff_id)?;
        write_opt_str(w, "va_name", c.va_name.as_deref())?;
        write_opt_str(w, "va_native", c.va_native.as_deref())?;
        write_opt_str(w, "va_language", c.va_language.as_deref())?;
        write_opt_str(w, "va_image_url", c.va_image_url.as_deref())?;
        w.end_object()?;
    }
    w.end_array()?;

    w.key("staff")?;
    w.begin_array()?;
    for st in &d.staff {
        w.begin_object()?;
        w.field_i64("staff_id", st.staff_id as i64)?;
        w.field_str("name", &st.name)?;
        w.field_str("native_name", &st.native_name)?;
        w.field_str("role", &st.role)?;
        write_opt_str(w, "image_url", st.image_url.as_deref())?;
        w.end_object()?;
    }
    w.end_array()?;

    w.key("relations")?;
    w.begin_array()?;
    for r in &d.relations {
        w.begin_object()?;
        w.field_i64("media_id", r.media_id as i64)?;
        w.field_str("relation_label", &r.relation_label)?;
        w.key("media")?;
        write_media_obj(w, &r.media)?;
        w.end_object()?;
    }
    w.end_array()?;

    w.key("reviews")?;
    w.begin_array()?;
    for rv in &d.reviews {
        w.begin_object()?;
        w.field_i64("id", rv.id as i64)?;
        w.field_str("author", &rv.author)?;
        w.field_i64("score", rv.score as i64)?;
        w.field_i64("helpful_count", rv.helpful_count as i64)?;
        w.field_str("summary", &rv.summary)?;
        w.field_str("body", &rv.body)?;
        w.field_bool("has_spoiler", rv.has_spoiler)?;
        w.end_object()?;
    }
    w.end_array()?;

    w.key("recommendations")?;
    w.begin_array()?;
    for rec in &d.recommendations {
        write_media_obj(w, rec)?;
    }
    w.end_array()?;

    w.key("status_counts")?;
    w.begin_array()?;
    for cnt in d.status_counts {
        w.i64(cnt as i64)?;
    }
    w.end_array()?;

    w.key("score_buckets")?;
    w.begin_array()?;
    for (lbl, cnt) in &d.score_buckets {
        w.begin_object()?;
        w.field_str("label", lbl)?;
        w.field_i64("count", *cnt as i64)?;
        w.end_object()?;
    }
    w.end_array()?;

    w.end_object()
}

pub fn media_detail_to_json(d: &MediaDetailData) -> Result<String, JsonError> {
    let mut out = String::with_capacity(1024);
    let mut w = JsonWriter::compact(&mut out);
    write_media_detail(&mut w, d)?;
    w.finish()?;
    Ok(out)
}

pub fn parse_media_detail_node(r: Node<'_>) -> MediaDetailData {
    let mut d = MediaDetailData {
        media_id: r.get("media_id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        start_date: r.get("start_date").and_then(parse_simple_date),
        end_date: r.get("end_date").and_then(parse_simple_date),
        hashtag: r.get("hashtag").and_then(|v| v.as_str()).map(str::to_owned),
        main_studio_id: r.get("main_studio_id").and_then(|v| v.as_i64()).map(|v| v as i32),
        main_studio_name: r
            .get("main_studio_name")
            .and_then(|v| v.as_str())
            .map(str::to_owned),
        ..Default::default()
    };
    if let Some(arr) = r.get("synonyms").and_then(|n| n.iter_array()) {
        d.synonyms = arr.filter_map(|x| x.as_str().map(str::to_owned)).collect();
    }
    if let Some(arr) = r.get("producers").and_then(|n| n.iter_array()) {
        d.producers = arr.filter_map(|x| x.as_str().map(str::to_owned)).collect();
    }
    if let Some(arr) = r.get("tags").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(name) = n.get("name").and_then(|v| v.as_str()) {
                d.tags.push(MediaTag {
                    name: name.to_owned(),
                    is_spoiler: n.get("is_spoiler").and_then(|v| v.as_bool()).unwrap_or(false),
                });
            }
        }
    }
    if let Some(arr) = r.get("cast").and_then(|n| n.iter_array()) {
        for n in arr {
            let Some(character_id) = n.get("character_id").and_then(|v| v.as_i64()).map(|v| v as i32) else {
                continue;
            };
            d.cast.push(DetailCastItem {
                character_id,
                character_name: n.get("character_name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                character_native: n.get("character_native").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                character_image_url: n.get("character_image_url").and_then(|v| v.as_str()).map(str::to_owned),
                role: n.get("role").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                va_staff_id: n.get("va_staff_id").and_then(|v| v.as_i64()).map(|v| v as i32),
                va_name: n.get("va_name").and_then(|v| v.as_str()).map(str::to_owned),
                va_native: n.get("va_native").and_then(|v| v.as_str()).map(str::to_owned),
                va_language: n.get("va_language").and_then(|v| v.as_str()).map(str::to_owned),
                va_image_url: n.get("va_image_url").and_then(|v| v.as_str()).map(str::to_owned),
            });
        }
    }
    if let Some(arr) = r.get("staff").and_then(|n| n.iter_array()) {
        for n in arr {
            let Some(staff_id) = n.get("staff_id").and_then(|v| v.as_i64()).map(|v| v as i32) else {
                continue;
            };
            d.staff.push(DetailStaffItem {
                staff_id,
                name: n.get("name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                native_name: n.get("native_name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                role: n.get("role").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                image_url: n.get("image_url").and_then(|v| v.as_str()).map(str::to_owned),
            });
        }
    }
    if let Some(arr) = r.get("relations").and_then(|n| n.iter_array()) {
        for n in arr {
            if let (Some(media_id), Some(m_node)) = (
                n.get("media_id").and_then(|v| v.as_i64()).map(|v| v as i32),
                n.get("media"),
            ) && let Some(media) = parse_media_obj(m_node)
            {
                d.relations.push(DetailRelationItem {
                    media_id,
                    relation_label: n.get("relation_label").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                    media,
                });
            }
        }
    }
    if let Some(arr) = r.get("reviews").and_then(|n| n.iter_array()) {
        for n in arr {
            let Some(id) = n.get("id").and_then(|v| v.as_i64()).map(|v| v as i32) else {
                continue;
            };
            d.reviews.push(ReviewItem {
                id,
                author: n.get("author").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                score: n.get("score").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                helpful_count: n.get("helpful_count").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                summary: n.get("summary").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                body: n.get("body").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                has_spoiler: n.get("has_spoiler").and_then(|v| v.as_bool()).unwrap_or(false),
            });
        }
    }
    if let Some(arr) = r.get("recommendations").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(m) = parse_media_obj(n) {
                d.recommendations.push(m);
            }
        }
    }
    if let Some(arr) = r.get("status_counts").and_then(|n| n.iter_array()) {
        for (i, v) in arr.take(5).enumerate() {
            d.status_counts[i] = v.as_i64().unwrap_or(0).max(0) as u32;
        }
    }
    if let Some(arr) = r.get("score_buckets").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(lbl) = n.get("label").and_then(|v| v.as_str()) {
                let cnt = n.get("count").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32;
                d.score_buckets.push((lbl.to_owned(), cnt));
            }
        }
    }
    d
}

pub fn media_detail_from_json(raw: &str) -> Result<MediaDetailData, JsonError> {
    let doc = rune_json::parse(raw)?;
    Ok(parse_media_detail_node(doc.root()))
}

pub fn write_character_detail(
    w: &mut JsonWriter<'_, String>,
    c: &CharacterDetailData,
) -> Result<(), JsonError> {
    w.begin_object()?;
    w.field_i64("id", c.id as i64)?;
    w.field_str("name", &c.name)?;
    w.field_str("native_name", &c.native_name)?;
    write_opt_str(w, "image_url", c.image_url.as_deref())?;
    w.field_str("description", &c.description)?;
    write_opt_str(w, "gender", c.gender.as_deref())?;
    write_opt_str(w, "age", c.age.as_deref())?;
    if let Some(bd) = c.birthday {
        w.key("birthday")?;
        write_simple_date_obj(w, bd)?;
    }
    w.field_i64("favourites", c.favourites as i64)?;
    w.field_bool("is_favourite", c.is_favourite)?;
    w.key("appearances")?;
    w.begin_array()?;
    for a in &c.appearances {
        w.begin_object()?;
        w.key("media")?;
        write_media_obj(w, &a.media)?;
        w.field_str("role", &a.role)?;
        write_opt_i32(w, "va_staff_id", a.va_staff_id)?;
        write_opt_str(w, "va_name", a.va_name.as_deref())?;
        write_opt_str(w, "va_language", a.va_language.as_deref())?;
        w.end_object()?;
    }
    w.end_array()?;
    w.end_object()
}

pub fn character_detail_to_json(c: &CharacterDetailData) -> Result<String, JsonError> {
    let mut out = String::with_capacity(512);
    let mut w = JsonWriter::compact(&mut out);
    write_character_detail(&mut w, c)?;
    w.finish()?;
    Ok(out)
}

pub fn parse_character_detail_node(r: Node<'_>) -> CharacterDetailData {
    let mut c = CharacterDetailData {
        id: r.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        name: r.get("name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
        native_name: r.get("native_name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
        image_url: r.get("image_url").and_then(|v| v.as_str()).map(str::to_owned),
        description: r.get("description").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
        gender: r.get("gender").and_then(|v| v.as_str()).map(str::to_owned),
        age: r.get("age").and_then(|v| v.as_str()).map(str::to_owned),
        birthday: r.get("birthday").and_then(parse_simple_date),
        favourites: r.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        is_favourite: r.get("is_favourite").and_then(|v| v.as_bool()).unwrap_or(false),
        appearances: Vec::new(),
    };
    if let Some(arr) = r.get("appearances").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(m_node) = n.get("media")
                && let Some(media) = parse_media_obj(m_node)
            {
                c.appearances.push(CharacterAppearanceItem {
                    media,
                    role: n.get("role").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                    va_staff_id: n.get("va_staff_id").and_then(|v| v.as_i64()).map(|v| v as i32),
                    va_name: n.get("va_name").and_then(|v| v.as_str()).map(str::to_owned),
                    va_language: n.get("va_language").and_then(|v| v.as_str()).map(str::to_owned),
                });
            }
        }
    }
    c
}

pub fn character_detail_from_json(raw: &str) -> Result<CharacterDetailData, JsonError> {
    let doc = rune_json::parse(raw)?;
    Ok(parse_character_detail_node(doc.root()))
}

pub fn write_staff_detail(
    w: &mut JsonWriter<'_, String>,
    s: &StaffDetailData,
) -> Result<(), JsonError> {
    w.begin_object()?;
    w.field_i64("id", s.id as i64)?;
    w.field_str("name", &s.name)?;
    w.field_str("native_name", &s.native_name)?;
    write_opt_str(w, "image_url", s.image_url.as_deref())?;
    write_opt_str(w, "language", s.language.as_deref())?;
    write_opt_str(w, "hometown", s.hometown.as_deref())?;
    if let Some(bd) = s.birthday {
        w.key("birthday")?;
        write_simple_date_obj(w, bd)?;
    }
    w.key("occupations")?;
    w.begin_array()?;
    for o in &s.occupations {
        w.str(o)?;
    }
    w.end_array()?;
    w.key("years_active")?;
    w.begin_array()?;
    for y in &s.years_active {
        w.i64(*y as i64)?;
    }
    w.end_array()?;
    w.field_str("description", &s.description)?;
    w.field_i64("favourites", s.favourites as i64)?;
    w.field_bool("is_favourite", s.is_favourite)?;
    w.key("voiced_characters")?;
    w.begin_array()?;
    for vc in &s.voiced_characters {
        w.begin_object()?;
        w.field_i64("character_id", vc.character_id as i64)?;
        w.field_str("character_name", &vc.character_name)?;
        w.field_str("role", &vc.role)?;
        w.key("media")?;
        write_media_obj(w, &vc.media)?;
        w.end_object()?;
    }
    w.end_array()?;
    w.key("production_credits")?;
    w.begin_array()?;
    for pc in &s.production_credits {
        w.begin_object()?;
        w.field_str("role", &pc.role)?;
        w.key("media")?;
        write_media_obj(w, &pc.media)?;
        w.end_object()?;
    }
    w.end_array()?;
    w.end_object()
}

pub fn staff_detail_to_json(s: &StaffDetailData) -> Result<String, JsonError> {
    let mut out = String::with_capacity(512);
    let mut w = JsonWriter::compact(&mut out);
    write_staff_detail(&mut w, s)?;
    w.finish()?;
    Ok(out)
}

pub fn parse_staff_detail_node(r: Node<'_>) -> StaffDetailData {
    let mut s = StaffDetailData {
        id: r.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        name: r.get("name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
        native_name: r.get("native_name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
        image_url: r.get("image_url").and_then(|v| v.as_str()).map(str::to_owned),
        language: r.get("language").and_then(|v| v.as_str()).map(str::to_owned),
        hometown: r.get("hometown").and_then(|v| v.as_str()).map(str::to_owned),
        birthday: r.get("birthday").and_then(parse_simple_date),
        description: r.get("description").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
        favourites: r.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        is_favourite: r.get("is_favourite").and_then(|v| v.as_bool()).unwrap_or(false),
        ..Default::default()
    };
    if let Some(arr) = r.get("occupations").and_then(|n| n.iter_array()) {
        s.occupations = arr.filter_map(|x| x.as_str().map(str::to_owned)).collect();
    }
    if let Some(arr) = r.get("years_active").and_then(|n| n.iter_array()) {
        s.years_active = arr.filter_map(|x| x.as_i64().map(|y| y as i32)).collect();
    }
    if let Some(arr) = r.get("voiced_characters").and_then(|n| n.iter_array()) {
        for n in arr {
            if let (Some(character_id), Some(m_node)) = (
                n.get("character_id").and_then(|v| v.as_i64()).map(|v| v as i32),
                n.get("media"),
            ) && let Some(media) = parse_media_obj(m_node)
            {
                s.voiced_characters.push(StaffVoicedItem {
                    character_id,
                    character_name: n.get("character_name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                    role: n.get("role").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                    media,
                });
            }
        }
    }
    if let Some(arr) = r.get("production_credits").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(m_node) = n.get("media")
                && let Some(media) = parse_media_obj(m_node)
            {
                s.production_credits.push(StaffMediaCreditItem {
                    role: n.get("role").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                    media,
                });
            }
        }
    }
    s
}

pub fn staff_detail_from_json(raw: &str) -> Result<StaffDetailData, JsonError> {
    let doc = rune_json::parse(raw)?;
    Ok(parse_staff_detail_node(doc.root()))
}

pub fn write_studio_detail(
    w: &mut JsonWriter<'_, String>,
    st: &StudioDetailData,
) -> Result<(), JsonError> {
    w.begin_object()?;
    w.field_i64("id", st.id as i64)?;
    w.field_str("name", &st.name)?;
    w.field_bool("is_animation_studio", st.is_animation_studio)?;
    write_opt_str(w, "site_url", st.site_url.as_deref())?;
    w.field_i64("favourites", st.favourites as i64)?;
    w.field_bool("is_favourite", st.is_favourite)?;
    w.key("page_info")?;
    write_page_info(w, st.page_info)?;
    w.key("media")?;
    w.begin_array()?;
    for m in &st.media {
        write_media_obj(w, m)?;
    }
    w.end_array()?;
    w.end_object()
}

pub fn studio_detail_to_json(st: &StudioDetailData) -> Result<String, JsonError> {
    let mut out = String::with_capacity(st.media.len() * 256 + 128);
    let mut w = JsonWriter::compact(&mut out);
    write_studio_detail(&mut w, st)?;
    w.finish()?;
    Ok(out)
}

pub fn parse_studio_detail_node(r: Node<'_>) -> StudioDetailData {
    let mut st = StudioDetailData {
        id: r.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        name: r.get("name").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
        is_animation_studio: r.get("is_animation_studio").and_then(|v| v.as_bool()).unwrap_or(true),
        site_url: r.get("site_url").and_then(|v| v.as_str()).map(str::to_owned),
        favourites: r.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        is_favourite: r.get("is_favourite").and_then(|v| v.as_bool()).unwrap_or(false),
        page_info: r.get("page_info").map(parse_page_info).unwrap_or_default(),
        media: Vec::new(),
    };
    if let Some(arr) = r.get("media").and_then(|n| n.iter_array()) {
        for n in arr {
            if let Some(m) = parse_media_obj(n) {
                st.media.push(m);
            }
        }
    }
    st
}

pub fn studio_detail_from_json(raw: &str) -> Result<StudioDetailData, JsonError> {
    let doc = rune_json::parse(raw)?;
    Ok(parse_studio_detail_node(doc.root()))
}

pub fn write_feed(w: &mut JsonWriter<'_, String>, items: &[FeedItem]) -> Result<(), JsonError> {
    w.begin_array()?;
    for it in items {
        w.begin_object()?;
        w.field_i64("id", it.id as i64)?;
        let kind_s = match it.kind {
            FeedKind::Airing => "AIRING",
            FeedKind::Activity => "ACTIVITY",
            FeedKind::Mention => "MENTION",
        };
        w.field_str("kind", kind_s)?;
        w.field_str("author", &it.author)?;
        w.field_str("message", &it.message)?;
        w.field_str("time_label", &it.time_label)?;
        write_opt_i32(w, "media_id", it.media_id)?;
        w.field_bool("unread", it.unread)?;
        w.field_i64("like_count", it.like_count as i64)?;
        w.field_bool("is_liked", it.is_liked)?;
        w.end_object()?;
    }
    w.end_array()
}

pub fn feed_to_json(items: &[FeedItem]) -> Result<String, JsonError> {
    let mut out = String::with_capacity(items.len() * 128 + 16);
    let mut w = JsonWriter::compact(&mut out);
    write_feed(&mut w, items)?;
    w.finish()?;
    Ok(out)
}

pub fn parse_feed_node(root: Node<'_>) -> Vec<FeedItem> {
    let mut items = Vec::new();
    if let Some(arr) = root.iter_array() {
        for n in arr {
            let Some(id) = n.get("id").and_then(|v| v.as_i64()).map(|v| v.max(0) as u64) else {
                continue;
            };
            let kind = match n.get("kind").and_then(|v| v.as_str()).unwrap_or("ACTIVITY") {
                "AIRING" => FeedKind::Airing,
                "MENTION" => FeedKind::Mention,
                _ => FeedKind::Activity,
            };
            items.push(FeedItem {
                id,
                kind,
                author: n.get("author").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                message: n.get("message").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                time_label: n.get("time_label").and_then(|v| v.as_str()).unwrap_or("").to_owned(),
                media_id: n.get("media_id").and_then(|v| v.as_i64()).map(|v| v as i32),
                unread: n.get("unread").and_then(|v| v.as_bool()).unwrap_or(false),
                like_count: n.get("like_count").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32,
                is_liked: n.get("is_liked").and_then(|v| v.as_bool()).unwrap_or(false),
            });
        }
    }
    items
}

pub fn feed_from_json(raw: &str) -> Result<Vec<FeedItem>, JsonError> {
    let doc = rune_json::parse(raw)?;
    Ok(parse_feed_node(doc.root()))
}
