//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/space.rs`.
//! `server.experimental` spaces: write/sync/subscribe/unsubscribe/reset on
//! the epoch-keyed space store (space-store.rs provides the semantics).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const SPACE_GROUP_TAG: &str = "server.experimental";
/// `MaxSpaces` per sync/subscribe request.
pub const MAX_SPACES: usize = 64;

fn dup_space_error() -> Response {
    crate::middleware::schema_error::invalid_request("Duplicate space in request", None)
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "space.write" => {
            let body = match req.body_json() {
                Some(b) => b,
                None => {
                    return crate::middleware::schema_error::invalid_request(
                        "Invalid JSON body",
                        None,
                    )
                }
            };
            let changes = body
                .get("changes")
                .and_then(|c| c.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            if changes.is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "changes is required",
                    Some("changes"),
                );
            }
            let mut parsed: Vec<(String, String, J)> = Vec::new();
            for c in &changes {
                let space = c
                    .get("space")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let key = c
                    .get("key")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let value = c.get("value").cloned().unwrap_or(J::Null);
                if space.is_empty() || key.is_empty() {
                    return crate::middleware::schema_error::invalid_request(
                        "space and key are required",
                        Some("changes"),
                    );
                }
                parsed.push((space, key, value));
            }
            let mut data = state.store.data.lock().unwrap();
            let outcome = crate::space_store::write(&mut data, parsed);
            drop(data);
            state.store.save();
            if let Some(field) = outcome.error {
                return crate::middleware::schema_error::invalid_request(
                    "changes exceed the size limit",
                    Some(&field),
                );
            }
            for ev in outcome.events {
                state.publish("space.updated", ev);
            }
            let revisions: Vec<J> = outcome
                .revisions
                .iter()
                .map(|r| json::n(*r as f64))
                .collect();
            Response::json_v(200, &json::o(vec![("spaces", J::Arr(revisions))]))
        }
        "space.sync" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let requests = body
                .get("spaces")
                .and_then(|s| s.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            if requests.is_empty() || requests.len() > MAX_SPACES {
                return crate::middleware::schema_error::invalid_request(
                    &format!("spaces must contain 1..{} entries", MAX_SPACES),
                    None,
                );
            }
            let mut parsed: Vec<(String, Option<u64>)> = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for r in &requests {
                let space = r
                    .get("space")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if space.is_empty() {
                    return crate::middleware::schema_error::invalid_request(
                        "space is required",
                        None,
                    );
                }
                if !seen.insert(space.clone()) {
                    return dup_space_error();
                }
                let cursor = r
                    .get("cursor")
                    .and_then(|v| v.as_str())
                    .and_then(|c| crate::space_store::cursor_decode(c, 1));
                parsed.push((space, cursor));
            }
            let data = state.store.data.lock().unwrap();
            let pages = crate::space_store::sync(&data, parsed);
            drop(data);
            Response::json_v(200, &pages)
        }
        "space.subscribe" | "space.unsubscribe" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let stream = body
                .get("stream")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if stream.is_empty() {
                let field = if op == "space.subscribe" {
                    "stream"
                } else {
                    "stream"
                };
                let body_doc = json::o(vec![
                    ("_tag", json::s("InvalidRequestError")),
                    ("message", json::s("stream is required")),
                    ("kind", json::s("stream_not_found")),
                    ("field", json::s(field)),
                ]);
                return Response::json_v(400, &body_doc);
            }
            if op == "space.subscribe" {
                // attach the stream to the feed extension (catch-up frames)
                state.feed.push_to(&stream, vec![]);
            }
            Response::empty(204)
        }
        "space.reset" => {
            let mut data = state.store.data.lock().unwrap();
            let names: Vec<String> = data.spaces.keys().cloned().collect();
            for name in names {
                if let Some(sd) = data.spaces.get_mut(&name) {
                    sd.epoch += 1;
                    sd.revision = 0;
                    sd.rows.clear();
                }
            }
            drop(data);
            state.store.save();
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}
