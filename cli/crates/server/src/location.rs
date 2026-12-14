//! Rust counterpart of the TypeScript module `mcode/packages/server/src/location.rs`.
//! Location resolution middleware: `requestRef(request)` + the
//! `{location: {directory, project}, data}` response envelope.

#![allow(dead_code)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    pub directory: String,
}

#[derive(Debug, Clone)]
pub struct PublicInfo {
    pub directory: String,
    pub project: J,
}

/// `requestRef(request)`: query `location[directory]` OR header
/// `x-mcode-directory` (URI-decoded, decode failure keeps raw) OR cwd.
pub fn request_ref(request: &Request) -> Ref {
    let directory = request.directory_ref().unwrap_or_else(|| {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    Ref { directory }
}

/// Resolve a Ref to an existing absolute directory, else LocationNotFoundError.
pub fn resolve(r: &Ref) -> Result<PathBuf, Response> {
    let p = PathBuf::from(&r.directory);
    let p = if p.is_absolute() {
        p
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    match std::fs::metadata(&p) {
        Ok(md) if md.is_dir() => Ok(p),
        _ => Err(location_not_found(&r.directory)),
    }
}

/// `LocationMiddleware` error: 404 `LocationNotFoundError`.
pub fn location_not_found(directory: &str) -> Response {
    let body = json::o(vec![
        ("_tag", json::s("LocationNotFoundError")),
        ("location", json::s(directory)),
        (
            "message",
            json::s(format!("Location not found: {}", directory)),
        ),
    ]);
    Response::json_v(404, &body)
}

/// `Location.response(data)`: the `{location: {directory, project}, data}`
/// envelope used by every LQ endpoint.
pub fn response(directory: &str, data: J) -> Response {
    let body = json::o(vec![
        ("location", location_public(directory)),
        ("data", data),
    ]);
    Response::json_v(200, &body)
}

/// `Location.PublicInfo` — `{directory, project}`. The mini server's project
/// identity is the resolved directory itself (single-checkout model).
pub fn location_public(directory: &str) -> J {
    json::o(vec![
        ("directory", json::s(directory)),
        (
            "project",
            json::o(vec![
                ("id", json::s(&directory)),
                ("directory", json::s(directory)),
                // `LocationPublicInfoProject.canonical`: the client requires it; the
                // mini server's project identity is the resolved directory itself.
                ("canonical", json::s(directory)),
                ("name", json::s(&project_name(directory))),
            ]),
        ),
    ])
}

pub fn project_name(directory: &str) -> String {
    std::path::Path::new(directory)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| directory.to_string())
}

/// `sessionInfo(sessions, sessionID)` shared validation: bad id shape ->
/// InvalidRequestError 400 field sessionID; missing -> SessionNotFoundError 404.
pub fn session_lookup_error(bad_id: bool) -> Response {
    if bad_id {
        let body = json::o(vec![
            ("_tag", json::s("InvalidRequestError")),
            ("message", json::s("Invalid session ID")),
            ("field", json::s("sessionID")),
        ]);
        Response::json_v(400, &body)
    } else {
        missing_session()
    }
}

pub fn missing_session() -> Response {
    let body = json::o(vec![
        ("_tag", json::s("SessionNotFoundError")),
        ("message", json::s("Session not found")),
    ]);
    Response::json_v(404, &body)
}

/// `locationErrors`: FileSystem.DirectoryNotFoundError -> LocationNotFoundError.
pub fn location_errors(err: std::io::Error, directory: &str) -> Response {
    match err.kind() {
        std::io::ErrorKind::NotFound => location_not_found(directory),
        _ => {
            let body = json::o(vec![
                ("_tag", json::s("ServiceUnavailableError")),
                ("message", json::s("filesystem")),
                ("service", json::s("filesystem")),
            ]);
            Response::json_v(503, &body)
        }
    }
}
