//! Isolated OS-native `rune_http::TlsConnector` adapted from `anomalyco/rune`'s
//! `crates/rune-update/src/transport/tls/` (`fe9b5cf`).
//!
//! Enforces TLS 1.2+, system CA trust verification (`SSL_VERIFY_PEER`), strict hostname/IP checks
//! (no partial wildcards), SNI, and peer-certificate presence checks. Zero `rustls`/`ring`.

use std::fmt;
#[cfg(all(unix, not(target_vendor = "apple")))]
use std::io;
#[cfg(all(unix, not(target_vendor = "apple")))]
use std::net::IpAddr;

use rune_http::{IoStream, TlsConnector};

#[cfg(all(unix, not(target_vendor = "apple")))]
mod unix;

#[cfg(all(unix, not(target_vendor = "apple")))]
use unix::{NativeStream, handshake};

/// Error marker stored inside `io::Error` for post-handshake TLS-layer failures.
#[derive(Debug)]
pub struct TlsError(pub(crate) String);

impl fmt::Display for TlsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TlsError {}

#[cfg(all(unix, not(target_vendor = "apple")))]
pub(crate) fn tls_error(msg: impl Into<String>) -> rune_http::Error {
    rune_http::Error::Tls(msg.into())
}

#[cfg(all(unix, not(target_vendor = "apple")))]
pub(crate) fn io_to_http_error(err: io::Error) -> rune_http::Error {
    if err.get_ref().is_some_and(|e| e.is::<TlsError>()) {
        return rune_http::Error::Tls(err.to_string());
    }
    rune_http::Error::from(err)
}

#[cfg(all(unix, not(target_vendor = "apple")))]
pub(crate) fn is_ip_literal(host: &str) -> bool {
    host.parse::<IpAddr>().is_ok()
}

/// `rune-http` TLS connector using the host OS's native TLS stack.
#[derive(Debug, Default)]
pub struct NativeTlsConnector;

#[cfg(all(unix, not(target_vendor = "apple")))]
impl TlsConnector for NativeTlsConnector {
    fn connect(&self, host: &str, stream: Box<dyn IoStream>) -> rune_http::Result<Box<dyn IoStream>> {
        let bare = host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(host);
        if bare.is_empty() {
            return Err(rune_http::Error::Tls("Empty host for TLS".to_owned()));
        }
        let upgraded: NativeStream = handshake(bare, stream)?;
        Ok(Box::new(upgraded))
    }
}

#[cfg(not(all(unix, not(target_vendor = "apple"))))]
impl TlsConnector for NativeTlsConnector {
    fn connect(
        &self,
        _host: &str,
        _stream: Box<dyn IoStream>,
    ) -> rune_http::Result<Box<dyn IoStream>> {
        Err(rune_http::Error::Tls(
            "OS-native TLS backend not yet ported for this target (see rune-update/src/transport/tls/)".to_owned(),
        ))
    }
}
