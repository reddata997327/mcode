//! Rust counterpart of the TypeScript module `mcode/packages/server/src/cors.rs`.
//! Origin allow-list used by the CORS middleware and every ws upgrade.

#![allow(dead_code)]

use crate::httpd::Request;

/// `CorsOptions { cors?: string[] }` — extra allow-listed origins.
#[derive(Debug, Clone, Default)]
pub struct CorsOptions {
    pub cors: Vec<String>,
}

/// Built-in allowed origins (exact match list).
pub const BUILTIN_ORIGINS: &[&str] = &[
    "oc://renderer",
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
];

/// `isAllowedCorsOrigin(origin, opts)`:
/// - no origin -> true
/// - `http://localhost:*`, `http://127.0.0.1:*` -> true
/// - the builtin exact list -> true
/// - regex `^https://([a-z0-9-]+\.)*mcode\.ai$` -> true
/// - else `opts.cors.includes(origin)`
pub fn is_allowed_cors_origin(origin: Option<&str>, opts: &CorsOptions) -> bool {
    let origin = match origin {
        None => return true,
        Some(o) if o.is_empty() => return true,
        Some(o) => o,
    };
    for prefix in ["http://localhost:", "http://127.0.0.1:"] {
        if let Some(port) = origin.strip_prefix(prefix) {
            if port == "*" || port.parse::<u16>().is_ok() {
                return true;
            }
        }
    }
    if BUILTIN_ORIGINS.contains(&origin) {
        return true;
    }
    if is_mcode_ai_origin(origin) {
        return true;
    }
    opts.cors.iter().any(|o| o == origin)
}

/// `^https://([a-z0-9-]+\.)*mcode\.ai$`
pub fn is_mcode_ai_origin(origin: &str) -> bool {
    let rest = match origin.strip_prefix("https://") {
        Some(r) => r,
        None => return false,
    };
    let host = match rest.strip_suffix(".mcode.ai") {
        Some(h) => h,
        None => return false,
    };
    if host.is_empty() {
        return true;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    })
}

/// `isAllowedRequestOrigin(origin, host, opts)`: no origin -> true;
/// origin URL host === Host header -> true; else isAllowedCorsOrigin.
pub fn is_allowed_request_origin(request: &Request, opts: &CorsOptions) -> bool {
    let origin = match request.header("origin") {
        None => return true,
        Some(o) if o.is_empty() => return true,
        Some(o) => o,
    };
    if let Some(host) = request.header("host") {
        if origin_host(origin) == Some(host.trim().to_string()) {
            return true;
        }
    }
    is_allowed_cors_origin(Some(origin), opts)
}

/// Extract `host[:port]` from an origin URL (scheme stripped).
fn origin_host(origin: &str) -> Option<String> {
    let after_scheme = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))
        .or_else(|| origin.strip_prefix("oc://"))
        .or_else(|| origin.strip_prefix("tauri://"))?;
    let host = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}
