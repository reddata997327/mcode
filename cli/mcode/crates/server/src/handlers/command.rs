//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/command.rs`.
//! `server.command`: the configured command list (`{name, template,
//! description?, agent?, model?, subtask}`) from the config document.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const COMMAND_GROUP_TAG: &str = "server.command";

pub static COMMAND_OPERATIONS: &[(&str, &str, &str)] = &[("command.list", "GET", "/api/command")];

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
        "command.list" => {
            let data = state.store.data.lock().unwrap();
            let configured: Vec<J> = data
                .config
                .get("command")
                .and_then(|c| c.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            drop(data);
            // normalize: each entry keeps name/template/description/agent/model/subtask
            let commands: Vec<J> = configured
                .into_iter()
                .map(|c| {
                    let mut doc = c;
                    if doc.get("subtask").is_none() {
                        doc.set("subtask", J::Bool(false));
                    }
                    doc
                })
                .collect();
            crate::location::response(&dir_ref.directory, J::Arr(commands))
        }
        _ => Response::empty(404),
    }
}
