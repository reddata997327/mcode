//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/mcp.rs`.
//! `server.mcp`: MCP server registry backed by the config document, now with the **live**
//! client transport behind it (`crate::mcp`): `list` reports real connection status,
//! `add` connects the server for real (spawn + MCP handshake + tool discovery), `remove`
//! disconnects it, and the experimental connect/disconnect operations power the dialogs.

#![allow(dead_code, unused_variables, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::{mcp, AppState};
use std::sync::Arc;

pub const MCP_GROUP_TAG: &str = "server.mcp";
/// MCP client info stamp (see routes.rs standard_replacements).
pub const CLIENT_INFO_NAME: &str = "mcode";

fn server_not_found(name: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("McpServerNotFoundError")),
            (
                "message",
                json::s(format!("MCP server not found: {}", name)),
            ),
        ])),
    )
}

fn bad_request(message: &str) -> Response {
    Response::json(
        400,
        json::to_string(&json::o(vec![
            ("_tag", json::s("InvalidRequestError")),
            ("message", json::s(message)),
        ])),
    )
}

/// The request's location, resolved like every LQ endpoint.
fn resolve_dir(req: &Request) -> Result<String, Response> {
    let dir_ref = crate::location::request_ref(req);
    crate::location::resolve(&dir_ref).map(|_| dir_ref.directory)
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let directory = match resolve_dir(req) {
        Ok(directory) => directory,
        Err(resp) => return resp,
    };
    let server = params
        .iter()
        .find(|(k, _)| k == "server")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    match op {
        // `GET /api/mcp`: every configured server with its live status.
        "mcp.list" => crate::location::response(&directory, J::Arr(mcp::status_docs(state))),
        // `POST /api/mcp/:server` + `PUT /api/experimental/mcp/:server`: upsert + connect.
        "mcp.add" | "experimental.mcp.add" => {
            if server.is_empty() {
                return bad_request("the server name is required");
            }
            match mcp::handle_add(state, &server, req, &directory) {
                Ok(()) => Response::empty(204),
                Err(why) if why.starts_with("MCP server not found") => server_not_found(&server),
                Err(why) => bad_request(&why),
            }
        }
        // `DELETE /api/mcp/:server` + `DELETE /api/experimental/mcp/:server`: disconnect + drop.
        "mcp.remove" | "experimental.mcp.remove" => match mcp::handle_remove(state, &server) {
            Ok(()) => Response::empty(204),
            Err(why) => server_not_found(&server),
        },
        // `POST /api/experimental/mcp/:server/connect`: (re)connect a configured server.
        "experimental.mcp.connect" => {
            if server.is_empty() {
                return bad_request("the server name is required");
            }
            if mcp::registry_doc(state, &server).is_none() {
                return server_not_found(&server);
            }
            match mcp::connect(state, &server, &directory) {
                Ok(()) => Response::empty(204),
                Err(why) => Response::json(
                    502,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("McpConnectionFailedError")),
                        ("message", json::s(&why)),
                        ("server", json::s(&server)),
                    ])),
                ),
            }
        }
        // `POST /api/experimental/mcp/:server/disconnect`: drop the live connection, keep the entry.
        "experimental.mcp.disconnect" => {
            if server.is_empty() {
                return bad_request("the server name is required");
            }
            if mcp::registry_doc(state, &server).is_none() {
                return server_not_found(&server);
            }
            mcp::disconnect(state, &server);
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}
