//! AniList GraphQL v2 client built strictly on first-party `rune-http` + `rune-json`.
//!
//! Zero `reqwest`, zero `tokio`, zero `serde`. TLS is plugged in through `rune_http::TlsConnector`
//! implemented by the sibling `animo-tls` crate (OpenSSL `dlopen` on Unix).

pub mod auth;
pub mod mutations;
pub mod parser;
pub mod queries;

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use rune_http::{Client, ClientConfig, Request, TlsConnector};
use rune_json::JsonWriter;

use self::auth::SecretToken;
use self::parser::ViewerInfo;
use crate::model::{
    BrowseFilters, BrowseSort, Media, MediaFormat, MediaSeason, MediaStatus, MediaType, PageInfo,
};

/// Safety cap for a single cover image download (4 MiB).
pub const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;

/// Canonical AniList GraphQL v2 endpoint.
pub const ANILIST_GRAPHQL_ENDPOINT: &str = "https://graphql.anilist.co";

/// Safety cap for a single GraphQL JSON response body (8 MiB).
pub const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// Rate-limit snapshot read from AniList HTTP response headers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RateLimitState {
    pub limit: u32,
    pub remaining: u32,
    pub retry_after_secs: Option<u64>,
}

impl Default for RateLimitState {
    fn default() -> Self {
        Self {
            limit: 90,
            remaining: 90,
            retry_after_secs: None,
        }
    }
}

/// Errors emitted by [`AniListClient`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiError {
    OfflineReadOnly,
    InsecureEndpoint,
    Unauthorized,
    RateLimited { retry_after_secs: u64 },
    HttpStatus { status: u16, body_preview: String },
    Transport(String),
    Json(String),
    GraphQl(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OfflineReadOnly => f.write_str("Offline Read-Only mode is enabled."),
            Self::InsecureEndpoint => {
                f.write_str("Refused plaintext HTTP connection to non-loopback host.")
            }
            Self::Unauthorized => {
                f.write_str("AniList rejected the access token (expired or revoked). Please sign in again.")
            }
            Self::RateLimited { retry_after_secs } => {
                write!(f, "Rate limited by AniList. Retry after {retry_after_secs}s.")
            }
            Self::HttpStatus { status, body_preview } => {
                write!(f, "AniList HTTP {status}: {body_preview}")
            }
            Self::Transport(msg) => write!(f, "Network error: {msg}"),
            Self::Json(msg) => write!(f, "JSON error: {msg}"),
            Self::GraphQl(msg) => write!(f, "AniList error: {msg}"),
        }
    }
}

impl std::error::Error for ApiError {}

/// Response returned by a GraphQL execution along with updated rate-limit headers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphQlResponse {
    pub body: String,
    pub rate_limit: RateLimitState,
}

/// Blocking AniList GraphQL v2 client (run off-UI via `rune::task::spawn` or `rune::Latest`).
pub struct AniListClient {
    http: Client,
    endpoint: String,
    bearer_token: Option<SecretToken>,
    rate_limit: RateLimitState,
}

/// Validates that `url` is strictly `https://` with a non-empty host, no userinfo (`@` in
/// authority), and no ASCII control chars or whitespace.
pub fn is_safe_https_url(url: &str) -> bool {
    if url.bytes().any(|b| b <= 0x20 || b == 0x7F) {
        return false;
    }
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    // Reject empty host before port like `https://:443/`
    let host = if let Some(after_bracket) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = after_bracket.split_once(']') else {
            return false;
        };
        if ipv6.is_empty() {
            return false;
        }
        if !tail.is_empty() {
            let Some(port) = tail.strip_prefix(':') else {
                return false;
            };
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return false;
            }
        }
        ipv6
    } else if let Some((h, port)) = authority.rsplit_once(':') {
        if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        h
    } else {
        authority
    };
    !host.is_empty()
}

fn is_allowed_endpoint(url: &str) -> bool {
    if is_safe_https_url(url) {
        return true;
    }
    if url.bytes().any(|b| b <= 0x20 || b == 0x7F) {
        return false;
    }
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return false;
    }
    for prefix in ["127.0.0.1:", "localhost:", "[::1]:"] {
        if let Some(port) = authority.strip_prefix(prefix) {
            return !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit());
        }
    }
    false
}

/// Checks whether `bytes` start with a valid raster image signature (PNG, JPEG, WEBP, or GIF).
pub fn has_valid_image_magic(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || bytes.starts_with(b"\xFF\xD8\xFF")
        || (bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
        || bytes.starts_with(b"GIF87a")
        || bytes.starts_with(b"GIF89a")
}

impl AniListClient {
    /// Builds a client targeting [`ANILIST_GRAPHQL_ENDPOINT`].
    pub fn new(tls: Option<Arc<dyn TlsConnector>>) -> Self {
        Self::with_endpoint(ANILIST_GRAPHQL_ENDPOINT, tls)
    }

    /// Builds a client targeting a custom endpoint (only HTTPS or local loopback HTTP allowed).
    pub fn with_endpoint(
        endpoint: impl Into<String>,
        tls: Option<Arc<dyn TlsConnector>>,
    ) -> Self {
        let cfg = ClientConfig::new()
            .connect_timeout(Some(Duration::from_secs(10)))
            .header_timeout(Some(Duration::from_secs(20)))
            .timeout(Some(Duration::from_secs(30)))
            .user_agent("Animo/0.1 (Rune-Native)");
        let mut http = Client::with_config(cfg);
        if let Some(connector) = tls {
            http = http.with_tls(connector);
        }
        Self {
            http,
            endpoint: endpoint.into(),
            bearer_token: None,
            rate_limit: RateLimitState::default(),
        }
    }

    pub fn set_bearer_token(&mut self, token: Option<SecretToken>) {
        self.bearer_token = token;
    }

    /// Verifies the configured Bearer token against `Viewer { id name }`.
    pub fn fetch_viewer(&mut self, offline_read_only: bool) -> Result<ViewerInfo, ApiError> {
        let resp = self.execute(queries::VIEWER_QUERY, None, offline_read_only)?;
        parser::parse_viewer_response(&resp.body).map_err(ApiError::Json)
    }

    /// Fetches the authenticated user's Anime or Manga `MediaListCollection`.
    pub fn fetch_media_list_collection(
        &mut self,
        viewer_id: i32,
        media_type: MediaType,
        offline_read_only: bool,
    ) -> Result<(Vec<Media>, Vec<String>, RateLimitState), ApiError> {
        let type_str = match media_type {
            MediaType::Anime => "ANIME",
            MediaType::Manga => "MANGA",
        };
        let vars = format!(r#"{{"userId":{viewer_id},"type":"{type_str}"}}"#);
        let resp = self.execute(
            queries::MEDIA_LIST_COLLECTION_QUERY,
            Some(&vars),
            offline_read_only,
        )?;
        let (items, custom_lists) =
            parser::parse_media_list_collection(&resp.body).map_err(ApiError::Json)?;
        Ok((items, custom_lists, resp.rate_limit))
    }

    /// Fetches a single paginated `Browse` page from AniList GraphQL v2 (`perPage` cards max).
    pub fn fetch_browse_page(
        &mut self,
        media_type: MediaType,
        filters: &BrowseFilters,
        page: u32,
        per_page: u32,
        show_adult_content: bool,
        offline_read_only: bool,
    ) -> Result<(Vec<Media>, PageInfo, RateLimitState), ApiError> {
        let vars =
            encode_browse_variables(media_type, filters, page, per_page, show_adult_content)?;
        let resp = self.execute(queries::BROWSE_MEDIA_QUERY, Some(&vars), offline_read_only)?;
        let (items, info) =
            parser::parse_browse_page_response(&resp.body).map_err(ApiError::Json)?;
        Ok((items, info, resp.rate_limit))
    }

    /// Fetches rich `Media Detail` metadata (cast, staff, relations, reviews, tags, dates,
    /// recommendations, and status/score histograms) from AniList GraphQL v2.
    pub fn fetch_media_detail(
        &mut self,
        media_id: i32,
        offline_read_only: bool,
    ) -> Result<(crate::model::MediaDetailData, RateLimitState), ApiError> {
        let vars = format!(r#"{{"id":{media_id}}}"#);
        let resp = self.execute(queries::MEDIA_DETAIL_QUERY, Some(&vars), offline_read_only)?;
        let data = parser::parse_media_detail_response(&resp.body).map_err(ApiError::Json)?;
        Ok((data, resp.rate_limit))
    }

    /// Fetches a live AniList `Character` dossier and its media appearances.
    pub fn fetch_character_detail(
        &mut self,
        id: i32,
        offline_read_only: bool,
    ) -> Result<(crate::model::CharacterDetailData, RateLimitState), ApiError> {
        let vars = format!(r#"{{"id":{id}}}"#);
        let resp = self.execute(queries::CHARACTER_DETAIL_QUERY, Some(&vars), offline_read_only)?;
        let data = parser::parse_character_detail_response(&resp.body).map_err(ApiError::Json)?;
        Ok((data, resp.rate_limit))
    }

    /// Fetches a live AniList `Staff` / voice-actor dossier and credits.
    pub fn fetch_staff_detail(
        &mut self,
        id: i32,
        offline_read_only: bool,
    ) -> Result<(crate::model::StaffDetailData, RateLimitState), ApiError> {
        let vars = format!(r#"{{"id":{id}}}"#);
        let resp = self.execute(queries::STAFF_DETAIL_QUERY, Some(&vars), offline_read_only)?;
        let data = parser::parse_staff_detail_response(&resp.body).map_err(ApiError::Json)?;
        Ok((data, resp.rate_limit))
    }

    /// Fetches a live AniList `Studio` dossier and one paginated catalog slice.
    pub fn fetch_studio_detail(
        &mut self,
        id: i32,
        page: u32,
        per_page: u32,
        sort: crate::model::StudioSort,
        main_only: bool,
        offline_read_only: bool,
    ) -> Result<(crate::model::StudioDetailData, RateLimitState), ApiError> {
        let vars = format!(
            r#"{{"id":{id},"page":{},"perPage":{},"sort":["{}"],"isMain":{}}}"#,
            page.max(1),
            per_page.clamp(1, 50),
            sort.graphql_value(),
            main_only
        );
        let resp = self.execute(queries::STUDIO_DETAIL_QUERY, Some(&vars), offline_read_only)?;
        let data = parser::parse_studio_detail_response(&resp.body).map_err(ApiError::Json)?;
        Ok((data, resp.rate_limit))
    }

    /// Fetches authenticated AniList notifications & account activity feed.
    pub fn fetch_feed(
        &mut self,
        viewer_id: i32,
        title_lang: crate::model::TitleLang,
        offline_read_only: bool,
    ) -> Result<(Vec<crate::model::FeedItem>, RateLimitState), ApiError> {
        let vars = format!(r#"{{"userId":{viewer_id}}}"#);
        let resp = self.execute(queries::FEED_QUERY, Some(&vars), offline_read_only)?;
        let items = parser::parse_feed_response(&resp.body, title_lang).map_err(ApiError::Json)?;
        Ok((items, resp.rate_limit))
    }

    pub fn rate_limit(&self) -> RateLimitState {
        self.rate_limit
    }

    /// Executes a GraphQL v2 query/mutation via `rune_http::Client`, enforcing HTTPS (except
    /// loopback tests), `offline_read_only`, `401 Unauthorized`, `X-RateLimit-*` tracking, and
    /// HTTP `429` with `Retry-After`.
    pub fn execute(
        &mut self,
        query: &str,
        variables_json: Option<&str>,
        offline_read_only: bool,
    ) -> Result<GraphQlResponse, ApiError> {
        if offline_read_only {
            return Err(ApiError::OfflineReadOnly);
        }
        if !is_allowed_endpoint(&self.endpoint) {
            return Err(ApiError::InsecureEndpoint);
        }

        let payload = encode_graphql_body_raw_vars(query, variables_json)?;
        let mut req = Request::post(&self.endpoint)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .body(payload.into_bytes());
        if let Some(token) = &self.bearer_token {
            req = req.header("Authorization", format!("Bearer {}", token.expose()));
        }

        let resp = self.http.send(&req).map_err(|e| {
            let msg = match &self.bearer_token {
                Some(tok) => tok.redact_in(&e.to_string()),
                None => e.to_string(),
            };
            ApiError::Transport(msg)
        })?;

        let status = resp.status();
        if let Some(lim) = resp
            .header("x-ratelimit-limit")
            .and_then(|v| v.trim().parse::<u32>().ok())
        {
            self.rate_limit.limit = lim;
        }
        if let Some(rem) = resp
            .header("x-ratelimit-remaining")
            .and_then(|v| v.trim().parse::<u32>().ok())
        {
            self.rate_limit.remaining = rem;
        }
        let retry_after = resp
            .header("retry-after")
            .and_then(|v| v.trim().parse::<u64>().ok());
        self.rate_limit.retry_after_secs = retry_after;

        let bytes = resp.read_to_end_limited(MAX_RESPONSE_BYTES).map_err(|e| {
            let msg = match &self.bearer_token {
                Some(tok) => tok.redact_in(&e.to_string()),
                None => e.to_string(),
            };
            ApiError::Transport(msg)
        })?;
        let body = String::from_utf8(bytes)
            .map_err(|e| ApiError::Json(format!("invalid UTF-8 response: {e}")))?;

        if status == 401 {
            return Err(ApiError::Unauthorized);
        }
        if status == 429 {
            return Err(ApiError::RateLimited {
                retry_after_secs: retry_after.unwrap_or(60),
            });
        }
        if !(200..300).contains(&status) {
            let preview_raw: String = body.chars().take(200).collect();
            let preview = match &self.bearer_token {
                Some(tok) => tok.redact_in(&preview_raw),
                None => preview_raw,
            };
            return Err(ApiError::HttpStatus {
                status,
                body_preview: preview,
            });
        }

        if let Some(err_msg) = parser::extract_graphql_error(&body) {
            let safe_msg = match &self.bearer_token {
                Some(tok) => tok.redact_in(&err_msg),
                None => err_msg,
            };
            return Err(ApiError::GraphQl(safe_msg));
        }

        Ok(GraphQlResponse {
            body,
            rate_limit: self.rate_limit,
        })
    }
}

/// Reusable keep-alive HTTP client for off-UI image fetching (one per worker thread).
pub struct ImageHttpClient {
    http: Client,
}

impl ImageHttpClient {
    pub fn new(tls: Arc<dyn TlsConnector>) -> Self {
        let cfg = ClientConfig::new()
            .connect_timeout(Some(Duration::from_secs(10)))
            .header_timeout(Some(Duration::from_secs(15)))
            .timeout(Some(Duration::from_secs(20)))
            .user_agent("Animo/0.1 (Rune-Native)");
        Self {
            http: Client::with_config(cfg).with_tls(tls),
        }
    }

    pub fn fetch(&self, url: &str) -> Result<Vec<u8>, ApiError> {
        if !is_safe_https_url(url) {
            return Err(ApiError::InsecureEndpoint);
        }
        let req = Request::get(url).header("Accept", "image/webp,image/png,image/jpeg,image/*");
        let resp = self
            .http
            .send(&req)
            .map_err(|e| ApiError::Transport(e.to_string()))?;
        let status = resp.status();
        if !(200..300).contains(&status) {
            return Err(ApiError::HttpStatus {
                status,
                body_preview: "image fetch failed".to_owned(),
            });
        }
        let bytes = resp
            .read_to_end_limited(MAX_IMAGE_BYTES)
            .map_err(|e| ApiError::Transport(e.to_string()))?;
        if bytes.is_empty() {
            return Err(ApiError::Transport("empty image response".to_owned()));
        }
        if !has_valid_image_magic(&bytes) {
            return Err(ApiError::Transport(
                "response did not contain a valid image header".to_owned(),
            ));
        }
        Ok(bytes)
    }
}

/// Downloads raster image bytes from an HTTPS URL using `rune_http::Client` + OS-native TLS.
pub fn fetch_image_bytes(
    url: &str,
    tls: Arc<dyn TlsConnector>,
) -> Result<Vec<u8>, ApiError> {
    ImageHttpClient::new(tls).fetch(url)
}

/// Encodes GraphQL variables for [`queries::BROWSE_MEDIA_QUERY`] using `rune_json::JsonWriter`.
pub fn encode_browse_variables(
    media_type: MediaType,
    filters: &BrowseFilters,
    page: u32,
    per_page: u32,
    show_adult_content: bool,
) -> Result<String, ApiError> {
    let mut out = String::new();
    let mut w = JsonWriter::compact(&mut out);
    let map_err = |e: rune_json::JsonError| ApiError::Json(e.to_string());
    w.begin_object().map_err(map_err)?;
    w.field_i64("page", i64::from(page.max(1))).map_err(map_err)?;
    w.field_i64("perPage", i64::from(per_page.clamp(1, 50)))
        .map_err(map_err)?;
    w.field_str(
        "type",
        match media_type {
            MediaType::Anime => "ANIME",
            MediaType::Manga => "MANGA",
        },
    )
    .map_err(map_err)?;
    let q = filters.query.trim();
    if !q.is_empty() {
        w.field_str("search", q).map_err(map_err)?;
    }
    if media_type == MediaType::Anime
        && let Some(sn) = filters.season
    {
        let s = match sn {
            MediaSeason::Winter => "WINTER",
            MediaSeason::Spring => "SPRING",
            MediaSeason::Summer => "SUMMER",
            MediaSeason::Fall => "FALL",
        };
        w.field_str("season", s).map_err(map_err)?;
    }
    if let Some(yr) = filters.year {
        w.field_i64("seasonYear", i64::from(yr)).map_err(map_err)?;
    }
    if let Some(fmt) = filters.format {
        let s = match fmt {
            MediaFormat::Tv => "TV",
            MediaFormat::TvShort => "TV_SHORT",
            MediaFormat::Movie => "MOVIE",
            MediaFormat::Special => "SPECIAL",
            MediaFormat::Ova => "OVA",
            MediaFormat::Ona => "ONA",
            MediaFormat::Music => "MUSIC",
            MediaFormat::Manga => "MANGA",
            MediaFormat::Novel => "NOVEL",
            MediaFormat::OneShot => "ONE_SHOT",
        };
        w.field_str("format", s).map_err(map_err)?;
    }
    if let Some(st) = filters.status {
        let s = match st {
            MediaStatus::Releasing => "RELEASING",
            MediaStatus::Finished => "FINISHED",
            MediaStatus::NotYetReleased => "NOT_YET_RELEASED",
            MediaStatus::Hiatus => "HIATUS",
            MediaStatus::Cancelled => "CANCELLED",
        };
        w.field_str("status", s).map_err(map_err)?;
    }
    if let Some(country) = &filters.country {
        w.field_str("countryOfOrigin", country).map_err(map_err)?;
    }
    if let Some(source) = &filters.source {
        w.field_str("source", source).map_err(map_err)?;
    }
    if filters.min_score > 0 {
        w.field_i64("averageScore_greater", i64::from(filters.min_score - 1))
            .map_err(map_err)?;
    }
    match filters.list_mode {
        crate::model::BrowseListMode::All => {}
        crate::model::BrowseListMode::HideOnList => {
            w.field_bool("onList", false).map_err(map_err)?;
        }
        crate::model::BrowseListMode::OnlyOnList => {
            w.field_bool("onList", true).map_err(map_err)?;
        }
    }
    if filters.licensed_only {
        w.field_bool("isLicensed", true).map_err(map_err)?;
    }
    if !show_adult_content {
        w.field_bool("isAdult", false).map_err(map_err)?;
    }
    if !filters.genres.is_empty() {
        w.key("genreIn").map_err(map_err)?;
        w.begin_array().map_err(map_err)?;
        for g in &filters.genres {
            w.str(g).map_err(map_err)?;
        }
        w.end_array().map_err(map_err)?;
    }
    let sort_str = match filters.sort {
        BrowseSort::Trending => "TRENDING_DESC",
        BrowseSort::Popularity => "POPULARITY_DESC",
        BrowseSort::Score => "SCORE_DESC",
        BrowseSort::Favourites => "FAVOURITES_DESC",
        BrowseSort::StartDate => "START_DATE_DESC",
        BrowseSort::TitleRomaji => "TITLE_ROMAJI",
    };
    w.key("sort").map_err(map_err)?;
    w.begin_array().map_err(map_err)?;
    w.str(sort_str).map_err(map_err)?;
    w.end_array().map_err(map_err)?;
    w.end_object().map_err(map_err)?;
    w.finish().map_err(map_err)?;
    Ok(out)
}

/// Fast-path GraphQL body encoder that splices an already-encoded JSON `variables` object
/// directly without re-parsing it through `rune_json::parse`.
fn encode_graphql_body_raw_vars(
    query: &str,
    variables_json: Option<&str>,
) -> Result<String, ApiError> {
    let extra = variables_json.map_or(0, |v| v.len() + 16);
    let mut out = String::with_capacity(query.len() + extra + 32);
    let mut w = JsonWriter::compact(&mut out);
    w.begin_object()
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.field_str("query", query)
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.end_object()
        .map_err(|e| ApiError::Json(e.to_string()))?;
    w.finish().map_err(|e| ApiError::Json(e.to_string()))?;
    if let Some(vars_raw) = variables_json {
        if !out.ends_with('}') {
            return Err(ApiError::Json("unexpected GraphQL JSON envelope".to_owned()));
        }
        // Replace trailing '}' with ',"variables":<vars_raw>}'.
        out.pop();
        out.push_str(r#","variables":"#);
        out.push_str(vars_raw);
        out.push('}');
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn spawn_once_server(status_line: &str, extra_headers: &str, body: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        let resp = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n{body}",
            body.len()
        );
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        });
        format!("http://{addr}/graphql")
    }

    #[test]
    fn encodes_graphql_body_with_native_rune_json() {
        let encoded = encode_graphql_body_raw_vars("query { Viewer { id } }", Some(r#"{"page":1}"#))
            .expect("encode graphql");
        let doc = rune_json::parse(&encoded).expect("valid json");
        let root = doc.root();
        assert_eq!(
            root.get("query").and_then(|n| n.as_str()),
            Some("query { Viewer { id } }")
        );
        assert_eq!(
            root.get("variables")
                .and_then(|v| v.get("page"))
                .and_then(|n| n.as_i64()),
            Some(1)
        );
    }

    #[test]
    fn tracks_rate_limit_headers_handles_429_and_respects_offline_mode() {
        let url_ok = spawn_once_server(
            "200 OK",
            "X-RateLimit-Limit: 90\r\nX-RateLimit-Remaining: 84\r\n",
            r#"{"data":{"Page":{"media":[]}}}"#,
        );
        let mut client = AniListClient::with_endpoint(url_ok, None);
        client.set_bearer_token(Some(
            SecretToken::parse("test-token-0123456789abcdef").expect("valid test token"),
        ));

        let ok = client
            .execute(queries::BROWSE_MEDIA_QUERY, Some(r#"{"page":1,"perPage":2}"#), false)
            .expect("200 ok");
        assert_eq!(ok.rate_limit.limit, 90);
        assert_eq!(ok.rate_limit.remaining, 84);
        assert!(ok.body.contains("media"));

        // Plaintext HTTP to non-loopback host is rejected outright.
        let mut insecure = AniListClient::with_endpoint("http://graphql.anilist.co", None);
        assert_eq!(
            insecure.execute("query { Viewer { id } }", None, false),
            Err(ApiError::InsecureEndpoint)
        );

        // Offline Read-Only blocks outbound request immediately.
        assert_eq!(
            client.execute("query { Viewer { id } }", None, true),
            Err(ApiError::OfflineReadOnly)
        );

        // 401 Unauthorized maps explicitly for automatic stale-token sign-out.
        let url_401 = spawn_once_server(
            "401 Unauthorized",
            "",
            r#"{"errors":[{"message":"Invalid token"}]}"#,
        );
        let mut c401 = AniListClient::with_endpoint(url_401, None);
        assert_eq!(
            c401.execute("query { Viewer { id } }", None, false),
            Err(ApiError::Unauthorized)
        );

        // 429 Retry-After maps cleanly.
        let url_429 = spawn_once_server(
            "429 Too Many Requests",
            "X-RateLimit-Limit: 90\r\nX-RateLimit-Remaining: 0\r\nRetry-After: 42\r\n",
            r#"{"errors":[{"message":"Too Many Requests."}]}"#,
        );
        let mut c429 = AniListClient::with_endpoint(url_429, None);
        assert_eq!(
            c429.execute("query { Viewer { id } }", None, false),
            Err(ApiError::RateLimited { retry_after_secs: 42 })
        );
        assert_eq!(c429.rate_limit().remaining, 0);
    }

    #[test]
    fn url_validation_rejects_userinfo_controls_and_invalid_schemes() {
        assert!(is_safe_https_url("https://graphql.anilist.co"));
        assert!(is_safe_https_url("https://s4.anilist.co/file/cover.jpg"));
        assert!(is_safe_https_url("https://[::1]:8443/api"));
        assert!(!is_safe_https_url("https://user@graphql.anilist.co/"));
        assert!(!is_safe_https_url("https://evil.com:443@graphql.anilist.co/"));
        assert!(!is_safe_https_url("https://graphql.anilist.co/\r\nX-Injected: 1"));
        assert!(!is_safe_https_url("http://graphql.anilist.co"));
        assert!(!is_safe_https_url("https://:443/"));
        assert!(!is_safe_https_url("javascript:alert(1)"));

        assert!(is_allowed_endpoint("http://127.0.0.1:8080/graphql"));
        assert!(is_allowed_endpoint("http://localhost:3000/graphql"));
        assert!(is_allowed_endpoint("http://[::1]:9000/graphql"));
        assert!(!is_allowed_endpoint("http://127.0.0.1@evil.com:80/graphql"));
        assert!(!is_allowed_endpoint("http://127.0.0.1:abc/graphql"));
        assert!(!is_allowed_endpoint("http://127.0.0.1/graphql"));

        assert!(has_valid_image_magic(b"\x89PNG\r\n\x1a\nxxxx"));
        assert!(has_valid_image_magic(b"\xFF\xD8\xFF\xE0xxxx"));
        assert!(has_valid_image_magic(b"RIFF\x00\x00\x00\x00WEBP"));
        assert!(has_valid_image_magic(b"GIF89a"));
        assert!(!has_valid_image_magic(b"<html>not an image</html>"));
        assert!(!has_valid_image_magic(b""));
    }
}
