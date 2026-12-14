//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/machine.rs`.
//! `server.experimental` machines: the machine-link ws upgrade (typed
//! unsupported without WebSocket hibernation) + the integration well-known
//! registry ops (handlers/integration lives outside this snapshot; its ops
//! are served here, from the Identity/Machines/WellKnown node territory).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const MACHINE_GROUP_TAG: &str = "server.experimental";
/// The raw machine-link upgrade path (see workerd-machine-link.rs).
pub const MACHINE_LINK_PATH: &str = "/api/experimental/machine/link";
/// Handshake concurrency bound (Semaphore(MAX_HANDSHAKES)).
pub const MAX_HANDSHAKES: usize = 32;

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "machine.link" => {
            // GET + Upgrade: websocket + Connection: upgrade -> the raw
            // binary-frame machine link; std-only Rust cannot complete a
            // websocket handshake here: typed 501.
            let body = json::o(vec![
                ("_tag", json::s("PtyFeatureUnsupportedError")),
                (
                    "message",
                    json::s("machine.link requires WebSocket upgrade support; not available in the std-only mini server"),
                ),
            ]);
            Response::json_v(501, &body)
        }
        // ---- integration ops (registry module outside the snapshot) ----
        "integration.list" => {
            let dir_ref = crate::location::request_ref(req);
            if let Err(resp) = crate::location::resolve(&dir_ref) {
                return resp;
            }
            let data = state.store.data.lock().unwrap();
            let items: Vec<J> = data
                .config
                .get("integration")
                .and_then(|v| v.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            drop(data);
            crate::location::response(&dir_ref.directory, J::Arr(items))
        }
        "integration.get" => {
            let dir_ref = crate::location::request_ref(req);
            if let Err(resp) = crate::location::resolve(&dir_ref) {
                return resp;
            }
            let integration_id = params
                .iter()
                .find(|(k, _)| k == "integrationID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let data = state.store.data.lock().unwrap();
            let found = data
                .config
                .get("integration")
                .and_then(|v| v.as_arr())
                .and_then(|a| {
                    a.iter()
                        .find(|i| i.get("id").and_then(|v| v.as_str()) == Some(&integration_id))
                        .cloned()
                });
            drop(data);
            match found {
                Some(i) => crate::location::response(&dir_ref.directory, i),
                None => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("IntegrationNotFoundError")),
                        (
                            "message",
                            json::s(format!("Integration not found: {}", integration_id)),
                        ),
                    ])),
                ),
            }
        }
        "integration.wellknown.add" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let url = body
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if url.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
                return crate::middleware::schema_error::invalid_request(
                    "url is required",
                    Some("url"),
                );
            }
            let mut data = state.store.data.lock().unwrap();
            let mut list: Vec<J> = data
                .config
                .get("integration")
                .and_then(|v| v.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            list.push(json::o(vec![
                (
                    "id",
                    json::s(&format!("wlk_{}", crate::request_tracing::random_hex(8))),
                ),
                ("url", json::s(&url)),
                ("source", json::s("wellknown")),
            ]));
            data.config.set("integration", J::Arr(list));
            drop(data);
            state.store.save();
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}
