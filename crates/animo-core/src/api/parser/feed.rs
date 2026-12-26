//! Parsers for AniList `Studio` catalogs and authenticated `Feed` / notifications.

use crate::model::{FeedItem, FeedKind, PageInfo, StudioDetailData, TitleLang};

use super::{
    FEED_NS_AIRING, FEED_NS_LIST_ACTIVITY, FEED_NS_MENTION, FEED_NS_TEXT_ACTIVITY, clean_str,
    humanize_enum, parse_media_node, parse_title_label, safe_url_str,
};

fn format_relative_unix(created_at: i64) -> String {
    if created_at <= 0 {
        return "Recently".to_owned();
    }
    let now = rune_time::SystemTime::now()
        .duration_since(rune_time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(created_at);
    let diff = (now - created_at).max(0);
    if diff < 3600 {
        format!("{}m ago", (diff / 60).max(1))
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86_400)
    }
}

/// Parses `{ "data": { "Studio": { ... } } }` returned by `STUDIO_DETAIL_QUERY`.
pub fn parse_studio_detail_response(raw: &str) -> Result<StudioDetailData, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let s = doc
        .root()
        .get("data")
        .and_then(|d| d.get("Studio"))
        .ok_or_else(|| "Missing Studio object in AniList response.".to_owned())?;
    let id = s
        .get("id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| "Missing Studio.id.".to_owned())? as i32;
    let name = clean_str(s.get("name")).unwrap_or_else(|| "Unknown Studio".to_owned());
    let is_animation_studio = s
        .get("isAnimationStudio")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let site_url = s.get("siteUrl").and_then(safe_url_str);
    let favourites = s.get("favourites").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let is_favourite = s
        .get("isFavourite")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let media_obj = s.get("media");
    let page_info = media_obj
        .and_then(|m| m.get("pageInfo"))
        .map(|pi| PageInfo {
            current_page: pi
                .get("currentPage")
                .and_then(|v| v.as_i64())
                .unwrap_or(1)
                .max(1) as u32,
            last_page: pi
                .get("lastPage")
                .and_then(|v| v.as_i64())
                .unwrap_or(1)
                .max(1) as u32,
            has_next_page: pi
                .get("hasNextPage")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            total: pi
                .get("total")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                .max(0) as u32,
        })
        .unwrap_or_default();
    let media = media_obj
        .and_then(|m| m.get("nodes"))
        .and_then(|n| n.iter_array())
        .map(|it| it.filter_map(parse_media_node).collect())
        .unwrap_or_default();
    Ok(StudioDetailData {
        id,
        name,
        is_animation_studio,
        site_url,
        favourites,
        is_favourite,
        media,
        page_info,
    })
}

/// Parses authenticated `FEED_QUERY` notifications and account activities into [`FeedItem`]s.
pub fn parse_feed_response(raw: &str, title_lang: TitleLang) -> Result<Vec<FeedItem>, String> {
    let doc = rune_json::parse(raw).map_err(|e| e.to_string())?;
    let data = doc
        .root()
        .get("data")
        .ok_or_else(|| "Missing data object in AniList feed response.".to_owned())?;
    let mut items: Vec<(i64, FeedItem)> = Vec::new();

    if let Some(arr) = data
        .get("notifPage")
        .and_then(|p| p.get("notifications"))
        .and_then(|v| v.iter_array())
    {
        for n in arr {
            let kind_name = n.get("__typename").and_then(|v| v.as_str()).unwrap_or("");
            let id = n.get("id").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u64;
            let created_at = n.get("createdAt").and_then(|v| v.as_i64()).unwrap_or(0);
            let time_label = format_relative_unix(created_at);
            match kind_name {
                "AiringNotification" => {
                    let ep = n.get("episode").and_then(|v| v.as_i64()).unwrap_or(0);
                    let media_node = n.get("media");
                    let media_id = media_node
                        .and_then(|m| m.get("id"))
                        .and_then(|v| v.as_i64())
                        .map(|x| x as i32);
                    let title = media_node
                        .and_then(|m| m.get("title"))
                        .map(|t| parse_title_label(t, title_lang))
                        .unwrap_or_else(|| "Series".to_owned());
                    items.push((
                        created_at,
                        FeedItem {
                            id: FEED_NS_AIRING | id,
                            server_id: None,
                            kind: FeedKind::Airing,
                            author: "AniList".to_owned(),
                            message: format!("Episode {ep} of {title} aired."),
                            time_label,
                            media_id,
                            unread: false,
                            like_count: 0,
                            is_liked: false,
                        },
                    ));
                }
                "ActivityMentionNotification"
                | "ActivityLikeNotification"
                | "ActivityReplyNotification" => {
                    let author = clean_str(n.get("user").and_then(|u| u.get("name")))
                        .unwrap_or_else(|| "AniList user".to_owned());
                    let ctx_txt = clean_str(n.get("context"))
                        .unwrap_or_else(|| "interacted with your activity.".to_owned());
                    items.push((
                        created_at,
                        FeedItem {
                            id: FEED_NS_MENTION | id,
                            server_id: None,
                            kind: FeedKind::Mention,
                            author,
                            message: ctx_txt.trim().to_owned(),
                            time_label,
                            media_id: None,
                            unread: false,
                            like_count: 0,
                            is_liked: false,
                        },
                    ));
                }
                _ => {}
            }
        }
    }

    if let Some(arr) = data
        .get("actPage")
        .and_then(|p| p.get("activities"))
        .and_then(|v| v.iter_array())
    {
        for a in arr {
            let kind_name = a.get("__typename").and_then(|v| v.as_str()).unwrap_or("");
            let id = a.get("id").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u64;
            let created_at = a.get("createdAt").and_then(|v| v.as_i64()).unwrap_or(0);
            let time_label = format_relative_unix(created_at);
            let like_count = a.get("likeCount").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as u32;
            let is_liked = a.get("isLiked").and_then(|v| v.as_bool()).unwrap_or(false);
            let author = clean_str(a.get("user").and_then(|u| u.get("name")))
                .unwrap_or_else(|| "You".to_owned());
            match kind_name {
                "ListActivity" => {
                    let status = a
                        .get("status")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Updated");
                    let progress = clean_str(a.get("progress")).unwrap_or_default();
                    let media_node = a.get("media");
                    let media_id = media_node
                        .and_then(|m| m.get("id"))
                        .and_then(|v| v.as_i64())
                        .map(|x| x as i32);
                    let title = media_node
                        .and_then(|m| m.get("title"))
                        .map(|t| parse_title_label(t, title_lang))
                        .unwrap_or_else(|| "a title".to_owned());
                    let msg = if progress.is_empty() {
                        format!("{} {title}", humanize_enum(status))
                    } else {
                        format!("{} {progress} of {title}", humanize_enum(status))
                    };
                    items.push((
                        created_at,
                        FeedItem {
                            id: FEED_NS_LIST_ACTIVITY | id,
                            server_id: (id > 0).then_some(id),
                            kind: FeedKind::Activity,
                            author,
                            message: msg,
                            time_label,
                            media_id,
                            unread: false,
                            like_count,
                            is_liked,
                        },
                    ));
                }
                "TextActivity" => {
                    let raw_text = a.get("text").and_then(|v| v.as_str()).unwrap_or("");
                    let clean_text = crate::helpers::parse_rich_review(raw_text)
                        .into_iter()
                        .map(|p| p.text)
                        .collect::<Vec<_>>()
                        .join("\n\n");
                    items.push((
                        created_at,
                        FeedItem {
                            id: FEED_NS_TEXT_ACTIVITY | id,
                            server_id: (id > 0).then_some(id),
                            kind: FeedKind::Activity,
                            author,
                            message: clean_text,
                            time_label,
                            media_id: None,
                            unread: false,
                            like_count,
                            is_liked,
                        },
                    ));
                }
                _ => {}
            }
        }
    }

    items.sort_by(|(a_ts, _), (b_ts, _)| b_ts.cmp(a_ts));
    Ok(items.into_iter().map(|(_, item)| item).collect())
}

