//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/pty.rs`.
//! `server.pty`: pty list/get (empty registry) + create/connect typed 501
//! (`PtyFeatureUnsupportedError` — real PTY allocation needs openpty/fork,
//! outside std-only Rust).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PTY_GROUP_TAG: &str = "server.pty";

pub fn unsupported() -> Response {
    Response::json(
        501,
        json::to_string(&json::o(vec![
            ("_tag", json::s("PtyFeatureUnsupportedError")),
            (
                "message",
                json::s("PTY allocation requires an OS pty (openpty/fork); not available in the std-only mini server"),
            ),
        ])),
    )
}

fn pty_not_found(id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("PtyNotFoundError")),
            ("message", json::s(format!("PTY session not found: {}", id))),
        ])),
    )
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let dir_ref = crate::location::request_ref(req);
    match op {
        "pty.list" => {
            if let Err(resp) = crate::location::resolve(&dir_ref) {
                return resp;
            }
            // no live ptys exist in the mini server
            crate::location::response(&dir_ref.directory, json::a(vec![]))
        }
        "pty.create" => unsupported(),
        "pty.get" | "pty.update" | "pty.connect" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "ptyID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            pty_not_found(&id)
        }
        "pty.remove" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "ptyID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            pty_not_found(&id)
        }
        _ => Response::empty(404),
    }
}
