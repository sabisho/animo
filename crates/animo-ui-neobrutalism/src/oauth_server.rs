//! One-click localhost loopback OAuth2 callback server for AniList Implicit Grant.
//!
//! Security properties:
//! - Binds strictly to `127.0.0.1:19876` (loopback interface only — unreachable from LAN/WAN).
//! - Serves strict CSP (`default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'`).
//! - Immediately clears `#access_token=...` from the browser address bar & history via `history.replaceState`.
//! - Protects `POST /token` with a 128-bit CSPRNG CSRF nonce checked in constant time (`rune-sha`).
//! - Validates `Origin` is absent or `http://127.0.0.1:19876` and rejects any non-Bearer/malformed token.
//! - Reports `#error=...` cancellations immediately and supports instant shutdown via `cancel`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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
const TIMEOUT: Duration = Duration::from_secs(300);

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

/// Starts the single-use loopback listener on `127.0.0.1:19876` on a dedicated `rune::task::serve`
/// thread so it never occupies one of Rune's shared `task::spawn` pool workers while waiting.
pub fn spawn_loopback_listener(
    sender: BgQueue,
    token_cache: SessionTokenCache,
    offline_read_only: bool,
    cancel: Arc<AtomicBool>,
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
            if cancel.load(Ordering::Relaxed) {
                return std::ops::ControlFlow::Break(());
            }
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut buf = vec![0u8; MAX_REQ_BYTES];
                    let n = match stream.read(&mut buf) {
                        Ok(n) if n > 0 => n,
                        _ => continue,
                    };
                    let raw_req = String::from_utf8_lossy(&buf[..n]);
                    let Some((head, body)) = raw_req.split_once("\r\n\r\n") else {
                        write_http(&mut stream, "400 Bad Request", "text/plain", "", "bad request");
                        continue;
                    };
                    let mut lines = head.lines();
                    let first = lines.next().unwrap_or("");
                    let mut parts = first.split_whitespace();
                    let method = parts.next().unwrap_or("");
                    let path = parts.next().unwrap_or("");
                    let path_only = path.split('?').next().unwrap_or(path);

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
                        let mut got_nonce = "";
                        let mut origin: Option<&str> = None;
                        for line in lines {
                            if let Some((k, v)) = line.split_once(':') {
                                if k.eq_ignore_ascii_case("x-animo-nonce") {
                                    got_nonce = v.trim();
                                } else if k.eq_ignore_ascii_case("origin") {
                                    origin = Some(v.trim());
                                }
                            }
                        }
                        if let Some(orig) = origin
                            && orig != expected_origin
                        {
                            write_http(&mut stream, "403 Forbidden", "text/plain", "", "bad origin");
                            continue;
                        }
                        if !constant_time_eq(got_nonce.as_bytes(), nonce.as_bytes()) {
                            write_http(&mut stream, "403 Forbidden", "text/plain", "", "bad nonce");
                            continue;
                        }
                        let token = match SecretToken::parse_owned(body.to_owned()) {
                            Ok(t) => t,
                            Err(msg) => {
                                write_http(
                                    &mut stream,
                                    "400 Bad Request",
                                    "text/plain",
                                    "",
                                    "invalid token",
                                );
                                sender.send(BgEvent::AuthFailed(msg));
                                return std::ops::ControlFlow::Break(());
                            }
                        };
                        write_http(&mut stream, "200 OK", "text/plain", "", "ok");

                        let mut client =
                            AniListClient::new(Some(Arc::new(NativeTlsConnector)));
                        client.set_bearer_token(Some(token.clone()));
                        match client.fetch_viewer(offline_read_only) {
                            Ok(viewer) => {
                                let creds = rune::credentials::Credentials::system();
                                if let Err(err) = creds.write_account(
                                    CREDENTIAL_SERVICE,
                                    CREDENTIAL_ACCOUNT,
                                    token.expose().as_bytes(),
                                ) {
                                    sender.send(BgEvent::AuthFailed(format!(
                                        "Could not save session securely: {err}"
                                    )));
                                    return std::ops::ControlFlow::Break(());
                                }
                                if let Ok(mut guard) = token_cache.lock() {
                                    *guard = Some(token);
                                }
                                sender.send(BgEvent::AuthVerified {
                                    username: viewer.name,
                                    viewer_id: viewer.id,
                                    avatar_url: viewer.avatar_url,
                                    from_restore: false,
                                });
                            }
                            Err(err) => {
                                sender.send(BgEvent::AuthFailed(err.to_string()));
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
        if !cancel.load(Ordering::Relaxed) {
            sender.send(BgEvent::AuthFailed(
                "Sign-in timed out. Please try again.".to_owned(),
            ));
        }
        std::ops::ControlFlow::Break(())
    })
    .map_err(|e| format!("Could not spawn local sign-in listener: {e}"))?;

    Ok(())
}
