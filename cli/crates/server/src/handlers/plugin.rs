//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/plugin.rs`.
//! `server.plugin`: plugin inventory, gui bundle lookup, check/update
//! (npm-backed operations are typed ServiceUnavailableError in the mini
//! server — no npm runtime is bundled).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PLUGIN_GROUP_TAG: &str = "server.plugin";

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

/// Inventory: the location's `.mcode/plugin/*` directories.
fn plugin_list(state: &Arc<AppState>, directory: &str) -> Vec<J> {
    let mut out = Vec::new();
    let root = std::path::PathBuf::from(directory)
        .join(".mcode")
        .join("plugin");
    if let Ok(entries) = std::fs::read_dir(&root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let id = path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let has_gui = path.join("gui-experimental").is_dir();
            out.push(json::o(vec![
                ("id", json::s(&id)),
                ("name", json::s(&id)),
                ("path", json::s(&path.to_string_lossy())),
                ("gui", json::b(has_gui)),
                ("enabled", json::b(true)),
            ]));
        }
    }
    out
}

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
        "plugin.list" => crate::location::response(
            &dir_ref.directory,
            J::Arr(plugin_list(state, &dir_ref.directory)),
        ),
        "plugin.gui" => {
            let id = req.query.get("id").cloned().unwrap_or_default();
            let plugins = plugin_list(state, &dir_ref.directory);
            match plugins.into_iter().find(|p| {
                p.get("id").and_then(|v| v.as_str()) == Some(&id)
                    && p.get("gui").and_then(|v| v.as_bool()).unwrap_or(false)
            }) {
                Some(p) => {
                    let path = p
                        .get("path")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let bundle = std::path::PathBuf::from(&path).join("gui-experimental");
                    let mut files: Vec<J> = Vec::new();
                    if let Ok(entries) = std::fs::read_dir(&bundle) {
                        for e in entries.flatten().take(100) {
                            files.push(json::s(&e.file_name().to_string_lossy()));
                        }
                    }
                    crate::location::response(
                        &dir_ref.directory,
                        json::o(vec![("id", json::s(&id)), ("files", J::Arr(files))]),
                    )
                }
                None => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("PluginNotFoundError")),
                        (
                            "message",
                            json::s(format!(
                                "No active plugin with a ./gui-experimental bundle: {}",
                                id
                            )),
                        ),
                    ])),
                ),
            }
        }
        "plugin.check" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            if let Some(target) = body.get("target").and_then(|v| v.as_str()) {
                let plugins = plugin_list(state, &dir_ref.directory);
                if !plugins
                    .iter()
                    .any(|p| p.get("id").and_then(|v| v.as_str()) == Some(target))
                {
                    return Response::json(
                        400,
                        json::to_string(&json::o(vec![
                            ("_tag", json::s("InvalidRequestError")),
                            (
                                "message",
                                json::s(format!(
                                    "Plugin package is not in the current server inventory: {}",
                                    target
                                )),
                            ),
                            ("field", json::s("target")),
                        ])),
                    );
                }
            }
            crate::location::response(
                &dir_ref.directory,
                J::Arr(plugin_list(state, &dir_ref.directory)),
            )
        }
        "plugin.update" => service_unavailable("plugin"),
        _ => Response::empty(404),
    }
}
