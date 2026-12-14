//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/media.rs`.
//! `server.experimental` media: hash-addressed immutable content
//! (`^[0-9a-f]{64}$`), ETag + CSP + nosniff + immutable cache.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::content_headers;
use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const MEDIA_GROUP_TAG: &str = "server.experimental";
pub const INLINE_IMAGE_MIMES: &[&str] = &["image/png", "image/jpeg", "image/gif", "image/webp"];
pub const CACHE_CONTROL: &str = "private, max-age=31536000, immutable";

fn is_hash(s: &str) -> bool {
    s.len() == 64
        && s.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn inline_mime(doc: Option<&J>) -> Option<&str> {
    let mime = doc.and_then(|d| d.get("mime")).and_then(|v| v.as_str())?;
    INLINE_IMAGE_MIMES.iter().find(|m| **m == mime).copied()
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let hash = params
        .iter()
        .find(|(k, _)| k == "hash")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    if !is_hash(&hash) {
        return crate::middleware::schema_error::invalid_request(
            "Invalid media hash",
            Some("hash"),
        );
    }
    let data = state.store.data.lock().unwrap();
    let doc = data
        .blobs
        .iter()
        .find(|b| {
            b.get("id")
                .and_then(|v| v.as_str())
                .map(|id| id.ends_with(&hash))
                .unwrap_or(false)
        })
        .cloned();
    drop(data);
    let bytes = match std::fs::read(state.store.blob_path(&format!("blb_{}", hash))) {
        Ok(b) => b,
        Err(_) => match std::fs::read(state.store.blob_path(&hash)) {
            Ok(b) => b,
            Err(_) => {
                return Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("FileNotFoundError")),
                        ("message", json::s(format!("Media not found: {}", hash))),
                    ])),
                )
            }
        },
    };
    // If-None-Match -> 304
    let etag = format!("\"{}\"", hash);
    if let Some(inm) = req.header("if-none-match") {
        if inm.split(',').any(|c| c.trim() == etag) {
            return Response::empty(304).header("etag", &etag);
        }
    }
    let mime = match doc
        .as_ref()
        .and_then(|d| d.get("mime"))
        .and_then(|v| v.as_str())
    {
        Some(m) => m.to_string(),
        None => inline_mime(doc.as_ref())
            .map(|m| m.to_string())
            .unwrap_or_else(|| "application/octet-stream".to_string()),
    };
    let mut resp = Response::bytes(200, bytes, mime);
    resp = resp
        .header("etag", &etag)
        .header("cache-control", CACHE_CONTROL)
        .header(
            "content-security-policy",
            content_headers::CONTENT_SECURITY_POLICY,
        )
        .header("x-content-type-options", "nosniff");
    if let Some(name) = doc
        .as_ref()
        .and_then(|d| d.get("name"))
        .and_then(|v| v.as_str())
    {
        if !name.is_empty() {
            resp = resp.header("content-disposition", &content_headers::disposition(name));
        }
    }
    resp
}
