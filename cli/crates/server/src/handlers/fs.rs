//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/fs.rs`.
//! `server.fs`: read (ETag/Last-Modified/single-Range/304/416), list,
//! find (recursive ranked), write (raw body + parent dirs), watch/unwatch
//! (24h TTL registry, local-environment gate).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::content_headers;
use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::location;
use crate::range::{self, Parsed};
use crate::request_tracing::Trace;
use crate::AppState;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const FS_GROUP_TAG: &str = "server.fs";
/// Watched files expire after 24 hours.
pub const WATCH_TTL_MS: f64 = 24.0 * 3600.0 * 1000.0;

fn resolve_path(dir: &str, rel: &str) -> PathBuf {
    let p = Path::new(rel);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        Path::new(dir).join(rel)
    }
}

/// fs.read: strip the `/api/fs/read/` prefix + percent-decode the wildcard
/// (failure -> FileNotFoundError). Read-confined: no leading `/`.
fn decode_read_path(state: &Arc<AppState>, req: &Request, raw: &str) -> Result<String, Response> {
    let decoded = crate::httpd::url_decode(raw);
    if decoded.starts_with('/') {
        return Err(file_not_found(&decoded));
    }
    Ok(decoded)
}

fn file_not_found(path: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("FileNotFoundError")),
            ("message", json::s(format!("File not found: {}", path))),
        ])),
    )
}

fn service_unavailable(service: &str) -> Response {
    Response::json(
        503,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ServiceUnavailableError")),
            ("message", json::s(service)),
            ("service", json::s(service)),
        ])),
    )
}

fn handle_read(state: &Arc<AppState>, req: &Request, raw: &str) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let rel = match decode_read_path(state, req, raw) {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    let full = resolve_path(dir.to_str().unwrap_or("."), &rel);
    let meta = match std::fs::metadata(&full) {
        Ok(m) if m.is_file() => m,
        _ => return file_not_found(&rel),
    };
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let etag = content_headers::weak_etag(size, mtime);
    let last_modified = crate::httpd::rfc1123(mtime as f64);

    // conditional GET: If-None-Match or If-Modified-Since -> 304
    if req.method == "GET" || req.method == "HEAD" {
        if let Some(inm) = req.header("if-none-match") {
            let matches = inm.trim() == "*" || {
                inm.split(',')
                    .map(|c| c.trim().trim_start_matches("W/"))
                    .any(|c| c == etag.trim_start_matches("W/"))
            };
            if matches {
                let mut resp = Response::empty(304);
                for (k, v) in validator_headers(&etag, &last_modified) {
                    resp = resp.header(&k, &v);
                }
                return resp;
            }
        } else if let Some(ims) = req.header("if-modified-since") {
            if ims.trim() == last_modified {
                let mut resp = Response::empty(304);
                for (k, v) in validator_headers(&etag, &last_modified) {
                    resp = resp.header(&k, &v);
                }
                return resp;
            }
        }
    }

    let body = match std::fs::read(&full) {
        Ok(b) => b,
        Err(e) => return location::location_errors(e, &rel),
    };

    // Range: single range only; gated by If-Range (strong etag or exact date)
    let mut status = 200;
    let mut out = body;
    let mut extra: Vec<(String, String)> = Vec::new();
    let headers = content_headers::download(Some(&rel), None);
    if let Some(range_header) = req.header("range") {
        if range::if_range_allows(req.header("if-range"), &etag, &last_modified) {
            match range::parse(Some(range_header), size) {
                Some(Parsed::Range { start, end }) => {
                    let start = start as usize;
                    let end = (end as usize).min(out.len().saturating_sub(1));
                    if start <= end {
                        out = out[start..=end].to_vec();
                        status = 206;
                        extra.push((
                            "content-range".into(),
                            format!("bytes {}-{}/{}", start, end, size),
                        ));
                    }
                }
                Some(Parsed::Unsatisfiable) => {
                    let mut resp = Response::empty(416);
                    resp.headers = headers;
                    resp = resp
                        .header("accept-ranges", "bytes")
                        .header("content-range", &format!("bytes */{}", size));
                    return resp;
                }
                None => {} // malformed -> 200 whole body
            }
        }
    }
    extra.push(("accept-ranges".into(), "bytes".into()));
    extra.push(("etag".into(), etag));
    extra.push(("last-modified".into(), last_modified));
    let mut resp = Response::bytes(status, out, "application/octet-stream".into());
    resp.headers = headers;
    for (k, v) in extra {
        resp = resp.header(&k, &v);
    }
    resp
}

fn validator_headers(etag: &str, last_modified: &str) -> Vec<(String, String)> {
    vec![
        ("etag".into(), etag.into()),
        ("last-modified".into(), last_modified.into()),
    ]
}

/// fs.list: direct children only; entry paths stay relative to the location.
fn handle_list(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let target = match req.query.get("path") {
        Some(p) if !p.is_empty() => resolve_path(dir.to_str().unwrap_or("."), p),
        _ => dir.clone(),
    };
    let entries = match std::fs::read_dir(&target) {
        Ok(rd) => rd,
        Err(e) => return location::location_errors(e, &dir.to_string_lossy()),
    };
    let base = dir.to_string_lossy().into_owned();
    let mut out: Vec<J> = Vec::new();
    for entry in entries.flatten() {
        let full = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let rel = full
            .strip_prefix(&base)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| full.to_string_lossy().into_owned());
        let rel = rel.trim_start_matches('/').to_string();
        out.push(json::o(vec![
            ("path", json::s(&rel)),
            ("type", json::s(if is_dir { "directory" } else { "file" })),
        ]));
    }
    out.sort_by(|a, b| {
        let ap = a.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let bp = b.get("path").and_then(|v| v.as_str()).unwrap_or("");
        ap.cmp(bp)
    });
    crate::location::response(&base, J::Arr(out))
}

/// fs.find: recursive ranked entries (substring match on the file name).
fn handle_find(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let query = req.query.get("query").cloned().unwrap_or_default();
    if query.is_empty() {
        return crate::middleware::schema_error::invalid_request(
            "query is required",
            Some("query"),
        );
    }
    let type_filter = req
        .query
        .get("type")
        .cloned()
        .filter(|t| t == "file" || t == "directory");
    let limit = req
        .query
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(50)
        .max(1);
    let base = dir.to_string_lossy().into_owned();
    let q = query.to_lowercase();
    let mut scored: Vec<(i64, J)> = Vec::new();
    walk_ranked(&base, &base, &q, type_filter.as_deref(), 0, 3, &mut scored);
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let entries: Vec<J> = scored.into_iter().take(limit).map(|(_, e)| e).collect();
    crate::location::response(&base, J::Arr(entries))
}

fn walk_ranked(
    base: &str,
    dir: &str,
    query: &str,
    type_filter: Option<&str>,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<(i64, J)>,
) {
    if depth > max_depth || out.len() > 500 {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let full = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if is_dir {
                if name.starts_with('.') || name == "node_modules" || name == "target" {
                    continue;
                }
                walk_ranked(
                    base,
                    &full.to_string_lossy(),
                    query,
                    type_filter,
                    depth + 1,
                    max_depth,
                    out,
                );
            }
            let type_name = if is_dir { "directory" } else { "file" };
            if let Some(tf) = type_filter {
                if tf != type_name {
                    continue;
                }
            }
            let rel = full
                .strip_prefix(base)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| full.to_string_lossy().into_owned())
                .trim_start_matches('/')
                .to_string();
            let lname = name.to_lowercase();
            let score = if lname == query {
                100
            } else if lname.starts_with(query) {
                80
            } else if lname.contains(query) {
                60
            } else if rel.to_lowercase().contains(query) {
                30
            } else {
                continue;
            };
            out.push((
                score,
                json::o(vec![("path", json::s(&rel)), ("type", json::s(type_name))]),
            ));
        }
    }
}

/// fs.write: raw body -> file (absolute or location-relative), parent dirs
/// created. `{path: <resolved absolute>}`.
fn handle_write(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let rel = match req
        .query
        .get("path")
        .cloned()
        .or_else(|| req.header("x-mcode-path").map(|x| x.to_string()))
    {
        Some(p) if !p.is_empty() => p.clone(),
        _ => {
            return crate::middleware::schema_error::invalid_request(
                "path is required",
                Some("path"),
            )
        }
    };
    let full = resolve_path(dir.to_str().unwrap_or("."), &rel);
    if let Some(parent) = full.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            return service_unavailable("filesystem");
        }
    }
    match std::fs::write(&full, &req.body) {
        Ok(_) => {}
        Err(_) => return service_unavailable("filesystem"),
    }
    crate::location::response(
        &dir_ref.directory,
        json::o(vec![("path", json::s(&full.to_string_lossy()))]),
    )
}

/// fs.watch: register the path (24h TTL, `filesystem.changed` events);
/// non-local or filewatcher-disabled environments -> 503 "filewatcher".
fn handle_watch(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let rel = body
        .get("path")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if rel.is_empty() {
        return crate::middleware::schema_error::invalid_request("path is required", Some("path"));
    }
    if let Some(false) = state.options.fs_filewatcher {
        return service_unavailable("filewatcher");
    }
    let full = resolve_path(dir.to_str().unwrap_or("."), &rel);
    if full.is_absolute() && rel.starts_with('/') {
        // read-confinement: absolute paths are not allowed in watch
        return file_not_found(&rel);
    }
    if !full.exists() {
        return file_not_found(&rel);
    }
    let mut data = state.store.data.lock().unwrap();
    data.watches.insert(
        full.to_string_lossy().into_owned(),
        json::now_ms() + WATCH_TTL_MS,
    );
    drop(data);
    state.store.save();
    crate::location::response(
        &dir_ref.directory,
        json::o(vec![("path", json::s(&full.to_string_lossy()))]),
    )
}

fn handle_unwatch(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    if let Err(r) = location::resolve(&dir_ref) {
        return r;
    }
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let rel = body
        .get("path")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let full = resolve_path(&dir_ref.directory, &rel);
    let mut data = state.store.data.lock().unwrap();
    data.watches.remove(&full.to_string_lossy().into_owned());
    drop(data);
    state.store.save();
    // no-op for non-local environments by contract
    Response::empty(204)
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "fs.read" => {
            let raw = params
                .iter()
                .find(|(k, _)| k == "path")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            handle_read(state, req, &raw)
        }
        "fs.list" => handle_list(state, req),
        "fs.find" => handle_find(state, req),
        "fs.write" => handle_write(state, req),
        "fs.watch" => handle_watch(state, req),
        "fs.unwatch" => handle_unwatch(state, req),
        _ => Response::empty(404),
    }
}
