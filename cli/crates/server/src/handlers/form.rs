//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/form.rs`.
//! `server.form`: pending forms for the location (across its sessions).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const FORM_GROUP_TAG: &str = "server.form";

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
        "form.list" => {
            let data = state.store.data.lock().unwrap();
            let mut pending: Vec<J> = Vec::new();
            for (sid, forms) in data.forms.iter() {
                for f in forms {
                    let session_dir = data
                        .sessions
                        .iter()
                        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(sid))
                        .and_then(|s| s.get("directory").and_then(|v| v.as_str()))
                        .unwrap_or("");
                    if session_dir == dir_ref.directory
                        && f.get("state").and_then(|v| v.as_str()) == Some("pending")
                    {
                        pending.push(f.clone());
                    }
                }
            }
            drop(data);
            crate::location::response(&dir_ref.directory, J::Arr(pending))
        }
        _ => Response::empty(404),
    }
}
