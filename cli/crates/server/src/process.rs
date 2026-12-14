//! Rust counterpart of the TypeScript module `mcode/packages/server/src/process.rs`.
//! Server process lifecycle: bind, port scan from 4096, the dispatch gate
//! (basic auth + pre-ready `/api/info`), status transitions, boot sequence.

#![allow(dead_code)]

use crate::httpd::{Request, Response};
use crate::json;
use crate::service_status::{self, State};

/// Port scan origin (auto-scan upward while EADDRINUSE, below 65535).
pub const PORT_SCAN_FROM: u16 = 4096;

/// Basic auth username (fixed, password comes from options).
pub const AUTH_USERNAME: &str = "mcode";

/// Check `Authorization: Basic base64(username:password)` against the gate.
pub fn authorized(request: &Request, password: &str) -> bool {
    let token = request
        .header("authorization")
        .and_then(|v| {
            v.strip_prefix("Basic ")
                .or_else(|| v.strip_prefix("basic "))
        })
        .map(|t| t.trim().to_string())
        // a raw `+` in a query string decodes to a space; base64 has no spaces
        .or_else(|| request.query.get("auth_token").map(|t| t.replace(' ', "+")));
    let Some(token) = token else { return false };
    let Some(raw) = decode_base64(&token) else {
        return false;
    };
    let Ok(creds) = String::from_utf8(raw) else {
        return false;
    };
    let Some((user, given)) = creds.split_once(':') else {
        return false;
    };
    (user == AUTH_USERNAME || user == "opencode")
        && constant_time_eq(given.as_bytes(), password.as_bytes())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Base64 in either alphabet (`+/` or `-_`), with or without padding.
fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    let mut out: Vec<u8> = Vec::new();
    for c in text.trim_end_matches('=').chars() {
        let value = match c {
            'A'..='Z' => c as u32 - 'A' as u32,
            'a'..='z' => c as u32 - 'a' as u32 + 26,
            '0'..='9' => c as u32 - '0' as u32 + 52,
            '+' | '-' => 62,
            '/' | '_' => 63,
            _ => return None,
        };
        buf = (buf << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// The always-exempt paths: pairing links, ticket-connect upgrades, the
/// machine-link upgrade (only when the machines flag is on).
pub fn is_exempt_path(request: &Request, machines_enabled: bool) -> bool {
    let p = &request.path;
    if p.starts_with("/auth/connect/") {
        return true;
    }
    if p.contains("/connect")
        && (p.starts_with("/api/pty/")
            || p.contains("pty-socket")
            || p.starts_with("/api/experimental/persistent-pty/"))
    {
        return true;
    }
    if machines_enabled && p == "/api/experimental/machine/link" {
        return true;
    }
    if p == "/api/experimental/browser/tunnel" {
        return true;
    }
    false
}

/// `infoResponse(status)`: pre-ready `/api/info` — 200 ready / 500 failed /
/// 503 starting|stopping with header `retry-after: 1`.
pub fn info_response(state: &service_status::Status, version: &str, urls: &[String]) -> Response {
    match state.current() {
        State::Ready => {
            let body = crate::server_info::info(version, urls);
            Response::json_v(200, &body)
        }
        State::Failed => {
            let body = json::o(vec![
                ("_tag", json::s("UnknownError")),
                ("message", json::s("The server failed to start.")),
            ]);
            Response::json_v(500, &body)
        }
        State::Starting | State::Stopping => {
            let body = json::o(vec![("type", json::s(state.type_name()))]);
            Response::json_v(503, &body).header("retry-after", "1")
        }
    }
}

/// The not-ready body for non-info requests.
pub fn unavailable_response(failed: bool) -> Response {
    if failed {
        let body = json::o(vec![
            ("code", json::s("service_failed")),
            (
                "message",
                json::s("The background service could not start."),
            ),
            (
                "action",
                json::s("Run `mcode service restart` after checking the service logs."),
            ),
        ]);
        Response::json_v(500, &body)
    } else {
        Response::empty(503)
    }
}

/// Bind a listener, scanning upward from `PORT_SCAN_FROM` when the port is
/// 0/None and the address is in use.
pub fn bind_listener(hostname: &str, port: Option<u16>) -> std::io::Result<std::net::TcpListener> {
    match port {
        Some(p) if p != 0 => std::net::TcpListener::bind((hostname, p)),
        _ => {
            for p in PORT_SCAN_FROM..65535 {
                match std::net::TcpListener::bind((hostname, p)) {
                    Ok(l) => return Ok(l),
                    Err(_) => continue,
                }
            }
            Err(std::io::Error::new(
                std::io::ErrorKind::AddrInUse,
                "no free port",
            ))
        }
    }
}
