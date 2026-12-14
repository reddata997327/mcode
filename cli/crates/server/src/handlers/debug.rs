//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/debug.rs`.
//! `server.debug`: internal diagnostics — location service map info and
//! heap dump (the std-only mini server reports its store statistics).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const DEBUG_GROUP_TAG: &str = "server.debug";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "debug.location" => {
            let dir_ref = crate::location::request_ref(req);
            Response::json_v(
                200,
                &json::o(vec![
                    ("directory", json::s(&dir_ref.directory)),
                    ("state", json::s(&state.store.dir.to_string_lossy())),
                    ("started_at", json::n(state.started_at)),
                ]),
            )
        }
        "debug.heapDump" => {
            // the original writes a heap snapshot to an absolute directory;
            // the mini server writes its store statistics snapshot instead.
            let dir = match req.query.get("directory") {
                Some(d) if d.starts_with('/') => d.clone(),
                _ => {
                    return crate::middleware::schema_error::invalid_request(
                        "directory must be an absolute path",
                        Some("directory"),
                    )
                }
            };
            let data = state.store.data.lock().unwrap();
            let body = json::to_string(&json::o(vec![
                ("sessions", json::n(data.sessions.len() as f64)),
                ("messages", json::n(data.messages.len() as f64)),
                ("blobs", json::n(data.blobs.len() as f64)),
                ("spaces", json::n(data.spaces.len() as f64)),
            ]));
            drop(data);
            let path = std::path::PathBuf::from(&dir).join(format!(
                "snapshot-{}.json",
                crate::request_tracing::random_hex(6)
            ));
            match std::fs::write(&path, body) {
                Ok(_) => Response::json_v(
                    200,
                    &json::o(vec![("path", json::s(&path.to_string_lossy()))]),
                ),
                Err(_) => Response::json_v(
                    500,
                    &json::o(vec![
                        ("_tag", json::s("UnknownError")),
                        ("message", json::s("write failed")),
                        ("ref", json::s(&trace.ref_)),
                    ]),
                ),
            }
        }
        _ => Response::empty(404),
    }
}
