//! AniList OAuth2 Implicit Grant (public/zero-secret) & `SecretToken` security primitives.
//!
//! Built strictly on first-party Rune crates (`rune-url`, `rune-time`). Zero `client_secret`
//! is ever embedded or requested because AniList API v2 does not support PKCE and public native
//! clients must use `response_type=token` (Auth PIN: `https://anilist.co/api/v2/oauth/pin`).
//!
//! All tokens are wrapped in [`SecretToken`], which:
//! - Redacts `Debug` and `Display` output unconditionally (`"[REDACTED]"`).
//! - Rejects whitespace, control chars, CRLF, and non-printable ASCII (prevents header injection).
//! - Overwrites its backing bytes with zeros on `Drop` using `std::hint::black_box`.

use std::fmt;
use std::hint::black_box;

use rune_url::Url;

/// AniList OAuth2 authorization endpoint (HTTPS-only).
pub const ANILIST_AUTH_URL: &str = "https://anilist.co/api/v2/oauth/authorize";

/// Default public AniList OAuth2 Client ID for one-click sign-in (public, NOT a secret).
pub const DEFAULT_CLIENT_ID: &str = "61581";

/// Loopback bind address used by the one-click desktop OAuth2 callback server.
pub const LOOPBACK_BIND_ADDR: &str = "127.0.0.1:19876";

/// Redirect URL to configure on `https://anilist.co/settings/developer` for one-click sign-in.
pub const LOOPBACK_REDIRECT_URI: &str = "http://127.0.0.1:19876/callback";

/// Official AniList Auth PIN redirect URL fallback (no open ports).
pub const ANILIST_PIN_REDIRECT_URI: &str = "https://anilist.co/api/v2/oauth/pin";

/// OS credential-store service identifier used with `rune::credentials::Credentials::system()`.
pub const CREDENTIAL_SERVICE: &str = "dev.sabisho.animo.anilist";

/// OS credential-store account key holding the verified AniList Bearer token.
pub const CREDENTIAL_ACCOUNT: &str = "oauth-bearer";

const MIN_TOKEN_LEN: usize = 20;
const MAX_TOKEN_LEN: usize = 4096;

/// Current authentication state shown in `Settings → Account`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AuthStatus {
    #[default]
    SignedOut,
    Authorizing,
    Verifying,
    SignedIn {
        username: String,
        viewer_id: i32,
        avatar_url: Option<String>,
    },
}

/// Redacted, validated Bearer token that zeroes its memory on drop (zero `unsafe`).
#[derive(Clone, PartialEq, Eq)]
pub struct SecretToken(String);

impl SecretToken {
    /// Parses and validates a pasted token, consuming and zeroizing the temporary `String`.
    pub fn parse_owned(mut raw: String) -> Result<Self, String> {
        let result = Self::parse(&raw);
        zeroize_string(&mut raw);
        result
    }

    /// Parses and validates raw UTF-8 secret bytes returned from `Credentials::system()`.
    pub fn from_secret_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut raw = String::from_utf8(bytes.to_vec())
            .map_err(|_| "Stored credential is not valid UTF-8.".to_owned())?;
        let result = Self::parse(&raw);
        zeroize_string(&mut raw);
        result
    }

    /// Parses and validates a pasted token, optional `"Bearer "` prefix, or OAuth `#access_token=`
    /// fragment/URL. Never echoes the rejected token inside error messages.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("Paste the access token from AniList first.".to_owned());
        }
        let candidate = if trimmed.contains("access_token=")
            || trimmed.contains("error=")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("http://")
            || trimmed.contains('#')
        {
            extract_token_from_fragment(trimmed)?
        } else if let Some(rest) = trimmed
            .strip_prefix("Bearer ")
            .or_else(|| trimmed.strip_prefix("bearer "))
        {
            rest.trim().to_owned()
        } else {
            trimmed.to_owned()
        };
        Self::validate(candidate)
    }

    /// Validates raw token bytes strictly to prevent HTTP header injection and garbage input.
    fn validate(token: String) -> Result<Self, String> {
        if token.len() < MIN_TOKEN_LEN {
            return Err("That does not look like a full AniList access token.".to_owned());
        }
        if token.len() > MAX_TOKEN_LEN {
            return Err("Access token exceeds maximum allowed length.".to_owned());
        }
        if !token.bytes().all(|b| (0x21..=0x7E).contains(&b)) {
            return Err(
                "Access token contains invalid whitespace or non-ASCII characters.".to_owned(),
            );
        }
        Ok(Self(token))
    }

    /// Returns the raw Bearer token strictly for constructing HTTPS `Authorization` headers or
    /// writing into `rune::credentials::Credentials::system()`.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Replaces any accidental occurrence of this token inside untrusted error text.
    pub fn redact_in(&self, text: &str) -> String {
        if self.0.is_empty() || !text.contains(&self.0) {
            text.to_owned()
        } else {
            text.replace(&self.0, "[REDACTED]")
        }
    }
}

impl fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretToken([REDACTED])")
    }
}

impl fmt::Display for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Best-effort zeroization compatible with `#![forbid(unsafe_code)]`.
fn zeroize_string(s: &mut String) {
    let mut buf = std::mem::take(s).into_bytes();
    for byte in &mut buf {
        *byte = 0;
        black_box(&*byte);
    }
    black_box(&buf);
}

impl Drop for SecretToken {
    fn drop(&mut self) {
        zeroize_string(&mut self.0);
    }
}

/// Validates an AniList public numeric `client_id` (digits only, 1–16 chars).
pub fn validate_client_id(raw: &str) -> Result<&str, String> {
    let id = raw.trim();
    if id.is_empty() {
        return Err("Enter your AniList Client ID first.".to_owned());
    }
    if id.len() > 16 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("AniList Client ID must contain digits only.".to_owned());
    }
    Ok(id)
}

/// Builds the HTTPS AniList Implicit Grant authorization URL (`response_type=token`).
/// Never includes a `client_secret`.
pub fn build_implicit_authorize_url(client_id: &str) -> Result<String, String> {
    let id = validate_client_id(client_id)?;
    let url = Url::parse_with_params(
        ANILIST_AUTH_URL,
        [("client_id", id), ("response_type", "token")],
    )
    .map_err(|e| e.to_string())?;
    Ok(url.into_string())
}

/// Builds the HTTPS AniList Implicit Grant URL with an explicit `redirect_uri` (used by the
/// one-click localhost loopback callback server). Never includes a `client_secret`.
pub fn build_implicit_authorize_url_with_redirect(
    client_id: &str,
    redirect_uri: &str,
) -> Result<String, String> {
    let id = validate_client_id(client_id)?;
    let url = Url::parse_with_params(
        ANILIST_AUTH_URL,
        [
            ("client_id", id),
            ("redirect_uri", redirect_uri),
            ("response_type", "token"),
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(url.into_string())
}

/// Extracts `access_token` from an OAuth2 Implicit Grant redirect URL or fragment string
/// (e.g. `https://anilist.co/api/v2/oauth/pin#access_token=...&token_type=Bearer&expires_in=...`).
pub fn extract_token_from_fragment(raw: &str) -> Result<String, String> {
    let fragment = raw
        .split_once('#')
        .map_or(raw, |(_, f)| f)
        .trim_start_matches('?');
    let mut token: Option<String> = None;
    let mut token_type: Option<String> = None;
    let mut error: Option<String> = None;

    for pair in fragment.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        match k {
            "access_token" => {
                if token.is_some() {
                    return Err("Duplicate access_token parameter in AniList response.".to_owned());
                }
                token = Some(v.to_owned());
            }
            "token_type" => {
                if token_type.is_some() {
                    return Err("Duplicate token_type parameter in AniList response.".to_owned());
                }
                token_type = Some(v.to_owned());
            }
            "error" => {
                let sanitized: String = crate::helpers::sanitize_display_text(v)
                    .chars()
                    .take(64)
                    .collect();
                error = Some(sanitized);
            }
            _ => {}
        }
    }

    if let Some(err) = error {
        return Err(format!("AniList authorization failed: {err}"));
    }
    if let Some(tt) = token_type
        && !tt.eq_ignore_ascii_case("bearer")
    {
        return Err("Unsupported OAuth token type (expected Bearer).".to_owned());
    }
    token
        .filter(|t| !t.is_empty())
        .ok_or_else(|| "No access_token found in AniList response.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_TOKEN: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9.sample_payload_123456";

    #[test]
    fn implicit_authorize_url_uses_https_and_rejects_bad_client_ids() {
        let url = build_implicit_authorize_url("12345").expect("valid client id");
        assert!(url.starts_with("https://anilist.co/api/v2/oauth/authorize?"));
        assert!(url.contains("client_id=12345"));
        assert!(url.contains("response_type=token"));
        assert!(!url.contains("client_secret"));

        assert!(build_implicit_authorize_url("").is_err());
        assert!(build_implicit_authorize_url("123abc").is_err());
        assert!(build_implicit_authorize_url("12345&evil=1").is_err());
    }

    #[test]
    fn secret_token_validates_parses_fragments_and_redacts() {
        let direct = SecretToken::parse(SAMPLE_TOKEN).expect("direct token");
        assert_eq!(direct.expose(), SAMPLE_TOKEN);
        assert_eq!(format!("{direct}"), "[REDACTED]");
        assert_eq!(format!("{direct:?}"), "SecretToken([REDACTED])");
        assert_eq!(
            direct.redact_in(&format!("err with {SAMPLE_TOKEN} inside")),
            "err with [REDACTED] inside"
        );

        let with_bearer = SecretToken::parse(&format!("Bearer {SAMPLE_TOKEN}")).expect("bearer");
        assert_eq!(with_bearer.expose(), SAMPLE_TOKEN);

        let from_pin_url = SecretToken::parse(&format!(
            "https://anilist.co/api/v2/oauth/pin#access_token={SAMPLE_TOKEN}&token_type=Bearer&expires_in=31536000"
        ))
        .expect("pin url");
        assert_eq!(from_pin_url.expose(), SAMPLE_TOKEN);

        // Reject CRLF / header injection, spaces, non-ASCII, and short garbage.
        assert!(SecretToken::parse("too-short").is_err());
        assert!(SecretToken::parse(&format!("{SAMPLE_TOKEN}\r\nX-Evil: 1")).is_err());
        assert!(SecretToken::parse(&format!("{SAMPLE_TOKEN} extra")).is_err());
        assert!(SecretToken::parse("https://anilist.co/api/v2/oauth/pin#error=access_denied").is_err());
        assert!(
            SecretToken::parse(&format!(
                "https://anilist.co/api/v2/oauth/pin#access_token={SAMPLE_TOKEN}&token_type=Basic"
            ))
            .is_err()
        );
        // Reject duplicate access_token / token_type and sanitize oversized/control error text.
        assert!(
            SecretToken::parse(&format!(
                "https://anilist.co/api/v2/oauth/pin#access_token={SAMPLE_TOKEN}&access_token={SAMPLE_TOKEN}"
            ))
            .is_err()
        );
        assert!(
            SecretToken::parse(&format!(
                "https://anilist.co/api/v2/oauth/pin#access_token={SAMPLE_TOKEN}&token_type=Bearer&token_type=Bearer"
            ))
            .is_err()
        );
        let err_msg = extract_token_from_fragment(&format!(
            "error=access\u{202E}denied\u{001B}{}",
            "x".repeat(200)
        ))
        .expect_err("should fail on error param");
        assert!(!err_msg.contains('\u{202E}'));
        assert!(!err_msg.contains('\u{001B}'));
        assert!(err_msg.len() <= "AniList authorization failed: ".len() + 64);
    }
}
