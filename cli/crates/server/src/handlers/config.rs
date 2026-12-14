//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/config.rs`.
//! `server.config`: get (documents + discovery sources, lowest→highest
//! priority), shells (real /etc/shells discovery), experimental update.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const CONFIG_GROUP_TAG: &str = "server.config";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    // LocationMiddleware gate
    let dir_ref = crate::location::request_ref(req);
    if let Err(resp) = crate::location::resolve(&dir_ref) {
        return resp;
    }
    match op {
        "config.get" => {
            // ConfigGetOutput = Vec<ConfigEntry>: a bare array, NOT the
            // {location, data} envelope. Each document entry is
            // `{type: "document", path, info}` with `info` holding the
            // merged user document.
            let data = state.store.data.lock().unwrap();
            let user = data.config.clone();
            let path = state
                .store
                .dir
                .join("config.json")
                .to_string_lossy()
                .into_owned();
            drop(data);
            let entries: Vec<J> = vec![json::o(vec![
                ("type", json::s("document")),
                ("path", json::s(&path)),
                ("info", user),
            ])];
            Response::json_v(200, &J::Arr(entries))
        }
        "config.shells" => {
            // real shell discovery: /etc/shells
            let mut shells: Vec<J> = Vec::new();
            if let Ok(txt) = std::fs::read_to_string("/etc/shells") {
                for line in txt.lines() {
                    let p = line.trim();
                    if p.is_empty() || p.starts_with('#') {
                        continue;
                    }
                    let name = std::path::Path::new(p)
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| p.to_string());
                    shells.push(json::o(vec![
                        ("name", json::s(&name)),
                        ("path", json::s(p)),
                        // ConfigShellOption.acceptable is required by the client.
                        ("acceptable", json::b(true)),
                    ]));
                }
            }
            if shells.is_empty() {
                shells.push(json::o(vec![
                    ("name", json::s("sh")),
                    ("path", json::s("/bin/sh")),
                    ("acceptable", json::b(true)),
                ]));
            }
            // ConfigShellsOutput = Vec<ConfigShellOption>: a bare array.
            Response::json_v(200, &J::Arr(shells))
        }
        "experimental.config.update" => {
            let body = match req.body_json() {
                Some(b) => b,
                None => {
                    return crate::middleware::schema_error::invalid_request(
                        "Invalid JSON body",
                        None,
                    );
                }
            };
            let mut data = state.store.data.lock().unwrap();
            match (&mut data.config, body) {
                (J::Obj(current), J::Obj(patch)) => {
                    for (k, v) in patch {
                        current.retain(|(ck, _)| ck != &k);
                        current.push((k, v));
                    }
                }
                (J::Obj(_), patch) => {
                    data.config = patch;
                }
                _ => {}
            }
            let updated = data.config.clone();
            drop(data);
            state.store.save();
            Response::json_v(200, &updated)
        }
        _ => Response::empty(404),
    }
}
