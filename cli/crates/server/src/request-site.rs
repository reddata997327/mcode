//! Rust counterpart of the TypeScript module `mcode/packages/server/src/request-site.rs`.
//! Cross-site request rejection: 403 for cross-site/same-site `/api` requests.

#![allow(dead_code)]

use crate::cors::{self, CorsOptions};
use crate::httpd::Request;

/// Path matcher: only `/api` or `/api/*`; the sandboxed artifact view path
/// `/api/experimental/artifacts/:artifactID/view(/...)` is exempt.
pub fn is_api_path(path: &str) -> bool {
    path == "/api" || path.starts_with("/api/")
}

pub fn is_exempt_artifact_view(path: &str) -> bool {
    // /^\/api\/experimental\/artifacts\/[^/]+\/view(\/|$)/
    let rest = match path.strip_prefix("/api/experimental/artifacts/") {
        Some(r) => r,
        None => return false,
    };
    let mut parts = rest.split('/');
    let id = parts.next().unwrap_or("");
    if id.is_empty() {
        return false;
    }
    match parts.next() {
        Some("view") => true,
        Some(_) => {
            // deeper: view/<sub> also matches (\/|$)
            let mut inner = rest.splitn(3, '/');
            let _ = inner.next();
            let _ = inner.next();
            inner
                .next()
                .map(|p| p.starts_with("view/"))
                .unwrap_or(false)
        }
        None => false,
    }
}

/// `rejected(request, options)`:
/// - only for `sec-fetch-site` in {cross-site, same-site} AND an /api path
///   (artifact-view exempt)
/// - `sec-fetch-mode === "navigate"` -> reject
/// - else reject iff `origin` present and !isAllowedRequestOrigin
pub fn rejected(request: &Request, options: &CorsOptions) -> bool {
    let site = match request.sec_fetch_site() {
        Some(s) if s == "cross-site" || s == "same-site" => s,
        _ => return false,
    };
    if !is_api_path(&request.path) || is_exempt_artifact_view(&request.path) {
        return false;
    }
    if let Some(mode) = request.header("sec-fetch-mode") {
        if mode == "navigate" {
            return true;
        }
    }
    match request.header("origin") {
        Some(origin) if !origin.is_empty() => !cors::is_allowed_request_origin(request, options),
        _ => false,
    }
}

/// The rejection body: 403 JSON `ForbiddenError`.
pub fn rejection_response() -> crate::httpd::Response {
    let body = crate::json::o(vec![
        ("_tag", crate::json::s("ForbiddenError")),
        (
            "message",
            crate::json::s("Cross-site requests to the API are not allowed"),
        ),
    ]);
    crate::httpd::Response::json_v(403, &body)
}
