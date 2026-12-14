//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/flag.rs`.
//! `server.flag`: resolved UI feature flags keyed by name; unlisted = off.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const FLAG_GROUP_TAG: &str = "server.flag";

/// The mini server's flag set (all off unless config declares them).
pub static FLAG_NAMES: &[&str] = &[
    "experimental.artifacts",
    "experimental.automations",
    "experimental.media_blob",
    "machines",
];

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let dir_ref = crate::location::request_ref(req);
    if let Err(resp) = crate::location::resolve(&dir_ref) {
        return resp;
    }
    match op {
        "experimental.flag.get" => {
            let data = state.store.data.lock().unwrap();
            let flags = data.config.get("flags").cloned().unwrap_or(J::Obj(vec![]));
            drop(data);
            let mut out = Vec::new();
            for name in FLAG_NAMES {
                let on = flags.get(name).and_then(|v| v.as_bool()).unwrap_or(false);
                out.push((name.to_string(), J::Bool(on)));
            }
            crate::location::response(&dir_ref.directory, J::Obj(out))
        }
        _ => Response::empty(404),
    }
}
