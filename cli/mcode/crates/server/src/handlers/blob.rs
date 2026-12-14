//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/blob.rs`.
//! `server.experimental` blob store: metadata list with opaque cursor,
//! raw upload, content with Range/If-None-Match (206/304/416), update,
//! remove. Content lives under the state dir (`blobs/`).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::content_headers;
use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::range::{self, Parsed};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const EXPERIMENTAL_GROUP_TAG: &str = "server.experimental";
/// METADATA_LIMIT: 100 KB metadata JSON.
pub const METADATA_LIMIT: usize = 100 * 1024;
const DEFAULT_LIST_LIMIT: usize = 50;

fn blob_not_found(id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("BlobNotFoundError")),
            ("message", json::s(format!("Blob not found: {}", id))),
        ])),
    )
}

fn find_blob<'a>(data: &'a crate::store::Data, id: &str) -> Option<&'a J> {
    data.blobs
        .iter()
        .find(|b| b.get("id").and_then(|v| v.as_str()) == Some(id))
}

fn handle_list(state: &Arc<AppState>, req: &Request) -> Response {
    let data = state.store.data.lock().unwrap();
    let mut blobs: Vec<J> = data.blobs.clone();
    // sessionID filter (cursor ignores it by contract)
    if let Some(sid) = req.query.get("sessionID") {
        if !sid.is_empty() {
            blobs.retain(|b| b.get("sessionID").and_then(|v| v.as_str()) == Some(sid));
        }
    }
    let limit = req
        .query
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(DEFAULT_LIST_LIMIT)
        .max(1);
    // opaque cursor: "offset=N"
    let offset = req
        .query
        .get("cursor")
        .and_then(|c| c.split('=').nth(1))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let total = blobs.len();
    if offset < blobs.len() {
        blobs = blobs[offset..].to_vec();
    } else {
        blobs.clear();
    }
    let page: Vec<J> = blobs.into_iter().take(limit).collect();
    let next_offset = offset + page.len();
    let next: J = if next_offset < total {
        J::Str(format!("offset={}", next_offset))
    } else {
        J::Null
    };
    Response::json_v(
        200,
        &json::o(vec![
            ("data", J::Arr(page)),
            ("cursor", json::o(vec![("next", next)])),
        ]),
    )
}

fn handle_create(state: &Arc<AppState>, req: &Request) -> Response {
    if req.body.is_empty() {
        return crate::middleware::schema_error::invalid_request("body is required", None);
    }
    let blob_id = format!("blb_{}", crate::request_tracing::random_hex(16));
    let session_id = req
        .query
        .get("sessionID")
        .cloned()
        .filter(|s| !s.is_empty());
    if let Some(sid) = &session_id {
        let data = state.store.data.lock().unwrap();
        let exists = data
            .sessions
            .iter()
            .any(|s| s.get("id").and_then(|v| v.as_str()) == Some(sid));
        drop(data);
        if !exists {
            return crate::handlers_mods::session_error::missing_session();
        }
    }
    if std::fs::write(state.store.blob_path(&blob_id), &req.body).is_err() {
        return Response::json(
            503,
            json::to_string(&json::o(vec![
                ("_tag", json::s("ServiceUnavailableError")),
                ("message", json::s("blob")),
                ("service", json::s("blob")),
            ])),
        );
    }
    let mime = req
        .header("content-type")
        .unwrap_or("application/octet-stream")
        .to_string();
    let mut doc = json::o(vec![
        ("id", json::s(&blob_id)),
        (
            "name",
            json::s(req.query.get("name").map(|s| s.as_str()).unwrap_or("")),
        ),
        ("mime", json::s(&mime)),
        ("size", json::n(req.body.len() as f64)),
        ("created", json::n(json::now_ms())),
        ("metadata", J::Obj(vec![])),
    ]);
    if let Some(sid) = &session_id {
        doc.set("sessionID", json::s(sid));
    }
    // dims/duration may be supplied as headers (media pipeline parity)
    if let Some(dims) = req.header("x-mcode-dims") {
        doc.set("dims", json::s(dims));
    }
    if let Some(dur) = req.header("x-mcode-duration") {
        doc.set("duration", json::s(dur));
    }
    let mut data = state.store.data.lock().unwrap();
    data.blobs.push(doc.clone());
    drop(data);
    state.store.save();
    Response::json_v(200, &json::o(vec![("data", doc)]))
}

fn handle_get(state: &Arc<AppState>, id: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    match find_blob(&data, id) {
        Some(b) => Response::json_v(200, &json::o(vec![("data", b.clone())])),
        None => blob_not_found(id),
    }
}

fn handle_content(state: &Arc<AppState>, req: &Request, id: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    let doc = match find_blob(&data, id) {
        Some(b) => b.clone(),
        None => {
            drop(data);
            return blob_not_found(id);
        }
    };
    drop(data);
    let path = state.store.blob_path(id);
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(_) => return blob_not_found(id),
    };
    let size = bytes.len() as u64;
    let etag = format!("\"{}\"", id);
    // conditional: If-None-Match -> 304
    if let Some(inm) = req.header("if-none-match") {
        if inm.trim() == "*" || inm.split(',').any(|c| c.trim() == etag) {
            let mut resp = Response::empty(304);
            resp = resp.header("etag", &etag);
            return resp;
        }
    }
    let mime = doc
        .get("mime")
        .and_then(|v| v.as_str())
        .unwrap_or("application/octet-stream")
        .to_string();
    let name = doc
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut headers = vec![
        ("etag".to_string(), etag.clone()),
        ("accept-ranges".to_string(), "bytes".to_string()),
        (
            "cache-control".to_string(),
            "private, max-age=31536000, immutable".to_string(),
        ),
    ];
    if !name.is_empty() {
        headers.push((
            "content-disposition".to_string(),
            content_headers::disposition(&name),
        ));
    }
    // Range handling (If-Range strong etag only)
    if let Some(range_header) = req.header("range") {
        let if_range_ok = match req.header("if-range") {
            Some(h) => h.trim() == etag,
            None => true,
        };
        if if_range_ok {
            match range::parse(Some(range_header), size) {
                Some(Parsed::Range { start, end }) => {
                    let start = start as usize;
                    let end = (end as usize).min(bytes.len().saturating_sub(1));
                    if start <= end {
                        let mut resp = Response::bytes(206, bytes[start..=end].to_vec(), mime);
                        resp.headers = headers;
                        resp = resp.header(
                            "content-range",
                            &format!("bytes {}-{}/{}", start, end, size),
                        );
                        return resp;
                    }
                }
                Some(Parsed::Unsatisfiable) => {
                    let mut resp = Response::empty(416);
                    resp.headers = headers;
                    resp = resp.header("content-range", &format!("bytes */{}", size));
                    return resp;
                }
                None => {}
            }
        }
    }
    let mut resp = Response::bytes(200, bytes, mime);
    resp.headers = headers;
    resp
}

fn handle_update(state: &Arc<AppState>, req: &Request, id: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut data = state.store.data.lock().unwrap();
    let blob = match data
        .blobs
        .iter_mut()
        .find(|b| b.get("id").and_then(|v| v.as_str()) == Some(id))
    {
        Some(b) => b,
        None => {
            drop(data);
            return blob_not_found(id);
        }
    };
    if let Some(name) = body.get("name") {
        blob.set("name", name.clone());
    }
    if let Some(md) = body.get("metadata") {
        // metadata REPLACES the old value; 100 KB JSON limit
        let encoded = json::to_string(md);
        if encoded.len() > METADATA_LIMIT {
            drop(data);
            return crate::middleware::schema_error::invalid_request(
                "metadata too large",
                Some("metadata"),
            );
        }
        blob.set("metadata", md.clone());
    }
    let updated = blob.clone();
    drop(data);
    state.store.save();
    Response::json_v(200, &json::o(vec![("data", updated)]))
}

fn handle_remove(state: &Arc<AppState>, id: &str) -> Response {
    let mut data = state.store.data.lock().unwrap();
    let before = data.blobs.len();
    data.blobs
        .retain(|b| b.get("id").and_then(|v| v.as_str()) != Some(id));
    let removed = data.blobs.len() != before;
    drop(data);
    if !removed {
        return blob_not_found(id);
    }
    let _ = std::fs::remove_file(state.store.blob_path(id));
    state.store.save();
    Response::empty(204)
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let id = params
        .iter()
        .find(|(k, _)| k == "blobID")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    match op {
        "blob.list" => handle_list(state, req),
        "blob.create" => handle_create(state, req),
        "blob.get" => handle_get(state, &id),
        "blob.content" => handle_content(state, req, &id),
        "blob.update" => handle_update(state, req, &id),
        "blob.remove" => handle_remove(state, &id),
        _ => Response::empty(404),
    }
}
