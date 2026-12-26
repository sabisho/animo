//! One-click localhost loopback OAuth2 callback server for AniList Implicit Grant.
//!
//! Security properties:
//! - Binds strictly to `127.0.0.1:19876` (loopback interface only — unreachable from LAN/WAN).
//! - Validates exact `Host: 127.0.0.1:19876` (DNS rebinding defense) and requires exact `Origin`
//!   on `POST /token`.
//! - Rejects `Transfer-Encoding`, duplicate `Content-Length`/`Host`/`Origin`/`X-Animo-Nonce`,
//!   oversized header lines, and slow-loris connections exceeding the per-connection deadline.
//! - Serves strict CSP (`default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'`).
//! - Immediately clears `#access_token=...` from the browser address bar & history via `history.replaceState`.
//! - Protects `POST /token` with a 128-bit CSPRNG CSRF nonce checked in constant time (`rune-sha`).
//! - Zeroizes request buffers before drop and rejects any non-Bearer/malformed token.
//! - Re-checks `cancel` after blocking viewer fetch and gates events with `session_epoch`.

use std::hint::black_box;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use animo_core::{
    AniListClient, CREDENTIAL_ACCOUNT, CREDENTIAL_SERVICE, LOOPBACK_BIND_ADDR,
    LOOPBACK_REDIRECT_URI, SecretToken,
};
use animo_tls::NativeTlsConnector;
use rune_base64::URL_SAFE_NO_PAD;
use rune_sha::constant_time_eq;

use crate::shell::{BgEvent, BgQueue, SessionTokenCache};

const MAX_REQ_BYTES: usize = 16 * 1024;
const MAX_HEADER_LINE_BYTES: usize = 4 * 1024;
const CONN_DEADLINE: Duration = Duration::from_secs(10);
const TIMEOUT: Duration = Duration::from_secs(300);

fn zeroize_bytes(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        *b = 0;
        black_box(&*b);
    }
    black_box(buf);
}

struct ZeroizingBuf(Vec<u8>);

impl Drop for ZeroizingBuf {
    fn drop(&mut self) {
        zeroize_bytes(&mut self.0);
    }
}

fn generate_nonce() -> Result<String, String> {
    let mut bytes = [0u8; 16];
    rune_rand::fill_os_random(&mut bytes).map_err(|e| format!("{e:?}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn callback_html(nonce: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Animo — Connecting to AniList</title>
<style>
  body {{ font-family: monospace; background: #F4F4F0; color: #000; display: grid; place-items: center; min-height: 100vh; margin: 0; }}
  .box {{ background: #FFF; border: 3px solid #000; box-shadow: 6px 6px 0 #000; padding: 28px 36px; max-width: 420px; }}
  h1 {{ margin: 0 0 10px; font-size: 20px; text-transform: uppercase; }}
  p {{ margin: 0; font-size: 14px; line-height: 1.5; }}
</style>
</head>
<body>
<div class="box">
  <h1 id="t">Completing Sign-In...</h1>
  <p id="m">Finishing connection with Animo.</p>
</div>
<script>
(function() {{
  const hash = location.hash || "";
  history.replaceState(null, "", "/done");
  const title = document.getElementById("t");
  const msg = document.getElementById("m");
  fetch("/token", {{
    method: "POST",
    headers: {{
      "Content-Type": "text/plain",
      "X-Animo-Nonce": "{nonce}"
    }},
    body: hash
  }}).then(function(r) {{
    if (r.ok) {{
      title.textContent = "Signed In to Animo";
      msg.textContent = "You can close this tab and return to Animo.";
    }} else {{
      title.textContent = "Sign-In Cancelled";
      msg.textContent = "No access was granted. You can close this tab and try again in Animo.";
    }}
  }}).catch(function() {{
    title.textContent = "Connection Closed";
    msg.textContent = "You can close this tab and return to Animo.";
  }});
}})();
</script>
</body>
</html>"#
    )
}

fn write_http(
    stream: &mut std::net::TcpStream,
    status: &str,
    content_type: &str,
    extra_headers: &str,
    body: &str,
) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n{extra_headers}\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

/// Reads a bounded HTTP/1.1 request from `stream`, enforcing a per-connection deadline,
/// per-header-line length cap, rejecting `Transfer-Encoding` and duplicate `Content-Length`,
/// and zeroizing the raw buffer on drop.
fn read_http_request(stream: &mut std::net::TcpStream) -> Option<ZeroizingBuf> {
    let conn_deadline = Instant::now() + CONN_DEADLINE;
    let mut buf = ZeroizingBuf(Vec::with_capacity(1024));
    let mut chunk = [0u8; 1024];
    let mut header_end: Option<usize> = None;
    let mut expected_len: Option<usize> = None;

    loop {
        if Instant::now() >= conn_deadline {
            return None;
        }
        if let (Some(he), Some(total)) = (header_end, expected_len)
            && buf.0.len() >= he + total
        {
            buf.0.truncate(he + total);
            return Some(buf);
        }
        if buf.0.len() >= MAX_REQ_BYTES {
            return None;
        }
        let max_read = chunk.len().min(MAX_REQ_BYTES - buf.0.len());
        match stream.read(&mut chunk[..max_read]) {
            Ok(0) => {
                let res = match (header_end, expected_len) {
                    (Some(he), Some(total)) if buf.0.len() >= he + total => {
                        buf.0.truncate(he + total);
                        Some(buf)
                    }
                    _ => None,
                };
                zeroize_bytes(&mut chunk);
                return res;
            }
            Ok(n) => {
                buf.0.extend_from_slice(&chunk[..n]);
                zeroize_bytes(&mut chunk[..n]);
                if header_end.is_none()
                    && let Some(pos) = buf.0.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    let he = pos + 4;
                    header_end = Some(he);
                    let head = std::str::from_utf8(&buf.0[..pos]).ok()?;
                    let mut cl: Option<usize> = None;
                    for line in head.split("\r\n").skip(1) {
                        if line.len() > MAX_HEADER_LINE_BYTES {
                            return None;
                        }
                        if let Some((k, v)) = line.split_once(':') {
                            let name = k.trim();
                            if name.eq_ignore_ascii_case("transfer-encoding") {
                                return None;
                            }
                            if name.eq_ignore_ascii_case("content-length") {
                                if cl.is_some() {
                                    // Reject duplicate/conflicting Content-Length headers.
                                    return None;
                                }
                                let parsed = v.trim().parse::<usize>().ok()?;
                                if parsed > MAX_REQ_BYTES.saturating_sub(he) {
                                    return None;
                                }
                                cl = Some(parsed);
                            }
                        }
                    }
                    expected_len = Some(cl.unwrap_or(0));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => {
                zeroize_bytes(&mut chunk);
                return None;
            }
        }
    }
}

/// Validates request headers cleanly without duplicating raw body buffers.
fn parse_unique_header<'a>(lines: impl Iterator<Item = &'a str>, target: &str) -> Result<Option<&'a str>, ()> {
    let mut found: Option<&'a str> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':')
            && k.trim().eq_ignore_ascii_case(target)
        {
            if found.is_some() {
                return Err(());
            }
            found = Some(v.trim());
        }
    }
    Ok(found)
}

/// Starts the single-use loopback listener on `127.0.0.1:19876` on a dedicated `rune::task::serve`
/// thread so it never occupies one of Rune's shared `task::spawn` pool workers while waiting.
pub fn spawn_loopback_listener(
    sender: BgQueue,
    token_cache: SessionTokenCache,
    cred_lock: Arc<Mutex<()>>,
    offline_read_only: bool,
    cancel: Arc<AtomicBool>,
    session_epoch_ref: Arc<AtomicU64>,
    expected_epoch: u64,
) -> Result<(), String> {
    let listener = TcpListener::bind(LOOPBACK_BIND_ADDR).map_err(|e| {
        format!("Could not start local sign-in listener ({LOOPBACK_BIND_ADDR}): {e}")
    })?;
    let nonce = generate_nonce()?;
    let expected_origin = LOOPBACK_REDIRECT_URI
        .trim_end_matches("/callback")
        .to_owned();

    let (trigger_tx, trigger_rx) = std::sync::mpsc::channel::<()>();
    let _ = trigger_tx.send(());
    drop(trigger_tx);

    rune::task::serve("animo-oauth-loopback", trigger_rx, move |()| {
        let _ = listener.set_nonblocking(true);
        let deadline = Instant::now() + TIMEOUT;
        let html = callback_html(&nonce);
        let csp = "Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'\r\n";

        while Instant::now() < deadline {
            if cancel.load(Ordering::Acquire)
                || session_epoch_ref.load(Ordering::Acquire) != expected_epoch
            {
                return std::ops::ControlFlow::Break(());
            }
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                    let Some(buf) = read_http_request(&mut stream) else {
                        continue;
                    };
                    let Some(sep) = buf.0.windows(4).position(|w| w == b"\r\n\r\n") else {
                        write_http(&mut stream, "400 Bad Request", "text/plain", "", "bad request");
                        continue;
                    };
                    let Ok(head) = std::str::from_utf8(&buf.0[..sep]) else {
                        write_http(&mut stream, "400 Bad Request", "text/plain", "", "bad request");
                        continue;
                    };
                    let body_bytes = &buf.0[sep + 4..];
                    let mut lines = head.split("\r\n");
                    let first = lines.next().unwrap_or("");
                    let header_lines: Vec<&str> = lines.collect();
                    let mut parts = first.split_whitespace();
                    let method = parts.next().unwrap_or("");
                    let path = parts.next().unwrap_or("");
                    let path_only = path.split('?').next().unwrap_or(path);

                    let Ok(Some(host)) = parse_unique_header(header_lines.iter().copied(), "host")
                    else {
                        write_http(&mut stream, "400 Bad Request", "text/plain", "", "bad host");
                        continue;
                    };
                    if host != LOOPBACK_BIND_ADDR {
                        write_http(&mut stream, "403 Forbidden", "text/plain", "", "bad host");
                        continue;
                    }

                    if method == "GET" && path_only == "/callback" {
                        write_http(
                            &mut stream,
                            "200 OK",
                            "text/html; charset=utf-8",
                            csp,
                            &html,
                        );
                        continue;
                    }
                    if method == "POST" && path_only == "/token" {
                        let Ok(Some(origin)) =
                            parse_unique_header(header_lines.iter().copied(), "origin")
                        else {
                            write_http(&mut stream, "403 Forbidden", "text/plain", "", "missing origin");
                            continue;
                        };
                        if origin != expected_origin {
                            write_http(&mut stream, "403 Forbidden", "text/plain", "", "bad origin");
                            continue;
                        }
                        let Ok(Some(got_nonce)) =
                            parse_unique_header(header_lines.iter().copied(), "x-animo-nonce")
                        else {
                            write_http(&mut stream, "403 Forbidden", "text/plain", "", "bad nonce");
                            continue;
                        };
                        if !constant_time_eq(got_nonce.as_bytes(), nonce.as_bytes()) {
                            write_http(&mut stream, "403 Forbidden", "text/plain", "", "bad nonce");
                            continue;
                        }
                        let token = match std::str::from_utf8(body_bytes)
                            .map_err(|_| "Invalid UTF-8 token payload.".to_owned())
                            .and_then(SecretToken::parse)
                        {
                            Ok(t) => t,
                            Err(msg) => {
                                write_http(
                                    &mut stream,
                                    "400 Bad Request",
                                    "text/plain",
                                    "",
                                    "invalid token",
                                );
                                if !cancel.load(Ordering::Acquire)
                                    && session_epoch_ref.load(Ordering::Acquire) == expected_epoch
                                {
                                    sender.send(BgEvent::AuthFailed {
                                        session_epoch: expected_epoch,
                                        message: msg,
                                    });
                                }
                                return std::ops::ControlFlow::Break(());
                            }
                        };
                        drop(buf);
                        write_http(&mut stream, "200 OK", "text/plain", "", "ok");

                        let mut client =
                            AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token.clone()));
                        match client.fetch_viewer(offline_read_only) {
                            Ok(viewer) => {
                                // Serialize credential writes/deletes with restore & sign-out so a
                                // cancelled/stale login can never overwrite or delete a newer token.
                                let _cred_guard =
                                    cred_lock.lock().unwrap_or_else(|e| e.into_inner());
                                if cancel.load(Ordering::Acquire)
                                    || session_epoch_ref.load(Ordering::Acquire) != expected_epoch
                                {
                                    return std::ops::ControlFlow::Break(());
                                }
                                let creds = rune::credentials::Credentials::system();
                                if let Err(err) = creds.write_account(
                                    CREDENTIAL_SERVICE,
                                    CREDENTIAL_ACCOUNT,
                                    token.expose().as_bytes(),
                                ) {
                                    drop(_cred_guard);
                                    if !cancel.load(Ordering::Acquire)
                                        && session_epoch_ref.load(Ordering::Acquire)
                                            == expected_epoch
                                    {
                                        sender.send(BgEvent::AuthFailed {
                                            session_epoch: expected_epoch,
                                            message: format!("Could not save session securely: {err}"),
                                        });
                                    }
                                    return std::ops::ControlFlow::Break(());
                                }
                                if let Ok(mut guard) = token_cache.lock() {
                                    *guard = Some(token);
                                }
                                drop(_cred_guard);
                                sender.send(BgEvent::AuthVerified {
                                    session_epoch: expected_epoch,
                                    username: viewer.name,
                                    viewer_id: viewer.id,
                                    avatar_url: viewer.avatar_url,
                                    from_restore: false,
                                });
                            }
                            Err(err) => {
                                if !cancel.load(Ordering::Acquire)
                                    && session_epoch_ref.load(Ordering::Acquire) == expected_epoch
                                {
                                    sender.send(BgEvent::AuthFailed {
                                        session_epoch: expected_epoch,
                                        message: err.to_string(),
                                    });
                                }
                            }
                        }
                        return std::ops::ControlFlow::Break(());
                    }
                    write_http(&mut stream, "404 Not Found", "text/plain", "", "not found");
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        if !cancel.load(Ordering::Acquire)
            && session_epoch_ref.load(Ordering::Acquire) == expected_epoch
        {
            sender.send(BgEvent::AuthFailed {
                session_epoch: expected_epoch,
                message: "Sign-in timed out. Please try again.".to_owned(),
            });
        }
        std::ops::ControlFlow::Break(())
    })
    .map_err(|e| format!("Could not spawn local sign-in listener: {e}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpStream;

    #[test]
    fn read_http_request_reassembles_split_headers_and_body() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
        let addr = listener.local_addr().expect("addr");
        let token = "tok_split_body_12345";
        let headers = format!(
            "POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nX-Animo-Nonce: abc\r\n\r\n",
            token.len()
        );
        let writer = std::thread::spawn(move || {
            let mut client = TcpStream::connect(addr).expect("connect");
            client.write_all(headers.as_bytes()).expect("write headers");
            client.flush().expect("flush headers");
            std::thread::sleep(Duration::from_millis(30));
            client.write_all(token.as_bytes()).expect("write body");
            client.flush().expect("flush body");
        });

        let (mut server_stream, _) = listener.accept().expect("accept");
        server_stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("timeout");
        let raw = read_http_request(&mut server_stream).expect("complete request");
        writer.join().expect("writer join");
        let text = String::from_utf8(raw.0.clone()).expect("utf8");
        let (_, body) = text.split_once("\r\n\r\n").expect("split");
        assert_eq!(body, token);
    }

    #[test]
    fn read_http_request_rejects_transfer_encoding_and_duplicate_content_length() {
        for bad_req in [
            "POST /token HTTP/1.1\r\nHost: 127.0.0.1:19876\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
            "POST /token HTTP/1.1\r\nHost: 127.0.0.1:19876\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello",
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let addr = listener.local_addr().expect("addr");
            let req = bad_req.to_owned();
            let writer = std::thread::spawn(move || {
                let mut client = TcpStream::connect(addr).expect("connect");
                client.write_all(req.as_bytes()).expect("write");
                client.flush().expect("flush");
            });
            let (mut server_stream, _) = listener.accept().expect("accept");
            server_stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .expect("timeout");
            assert!(read_http_request(&mut server_stream).is_none());
            writer.join().expect("join");
        }
    }

    #[test]
    fn read_http_request_rejects_truncated_body_on_eof() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
        let addr = listener.local_addr().expect("addr");
        let writer = std::thread::spawn(move || {
            let mut client = TcpStream::connect(addr).expect("connect");
            let req = "POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 40\r\n\r\n0123456789";
            client.write_all(req.as_bytes()).expect("write partial");
            client.flush().expect("flush");
            // Drop socket immediately to send EOF after only 10/40 body bytes.
        });

        let (mut server_stream, _) = listener.accept().expect("accept");
        server_stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("timeout");
        assert!(read_http_request(&mut server_stream).is_none());
        writer.join().expect("writer join");
    }
}
