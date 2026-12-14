//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/server.rs`.
//! `server.server`: info/pair/connect — the dispatch handshake endpoints.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const SERVER_GROUP_TAG: &str = "server.server";
pub const PAIRING_CONNECT_PATH: &str = "/auth/connect/:code";
/// Pairing code TTL (short-lived, single-use).
pub const PAIRING_TTL_MS: f64 = 120_000.0;
/// Client session TTL for the pairing cookie (maxAge).
pub const SESSION_TTL_SECONDS: u64 = 86400;

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "server.info" => {
            // urls are computed by the listener; reconstruct from the port
            let urls = std::env::var("MCODE_SERVER_URLS")
                .map(|u| {
                    u.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_else(|_| {
                    let port = std::env::var("MCODE_SERVER_PORT")
                        .ok()
                        .and_then(|p| p.parse().ok())
                        .unwrap_or(0);
                    crate::server_info::connection_urls("127.0.0.1", port)
                });
            let version = state
                .options
                .app
                .app_version
                .clone()
                .unwrap_or_else(|| crate::VERSION.to_string());
            Response::json_v(200, &crate::server_info::info(&version, &urls))
        }
        "server.pair" => {
            // short-lived single-use pairing code
            let code = crate::request_tracing::random_hex(8);
            let mut data = state.store.data.lock().unwrap();
            data.pairings
                .insert(code.clone(), json::now_ms() + PAIRING_TTL_MS);
            drop(data);
            state.store.save();
            Response::json_v(
                200,
                &json::o(vec![
                    ("code", json::s(&code)),
                    ("expires_in", json::n((PAIRING_TTL_MS / 1000.0) as f64)),
                ]),
            )
        }
        "server.connect" => {
            let code = params
                .iter()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let mut data = state.store.data.lock().unwrap();
            let valid = match data.pairings.get(&code) {
                Some(expires) if json::now_ms() <= *expires => {
                    data.pairings.remove(&code);
                    true
                }
                _ => false,
            };
            drop(data);
            state.store.save();
            if !valid {
                // 401 "Pairing link expired or already used"
                let body = json::o(vec![
                    ("_tag", json::s("UnauthorizedError")),
                    ("message", json::s("Pairing link expired or already used")),
                ]);
                let wants_browser = req
                    .header("accept")
                    .map(|a| a.contains("text/html"))
                    .unwrap_or(false);
                if wants_browser {
                    return Response::text(
                        401,
                        "Pairing link expired or already used",
                        "text/plain; charset=utf-8",
                    );
                }
                return Response::json_v(401, &body);
            }
            let token = format!("tok_{}", crate::request_tracing::random_hex(24));
            let wants_browser = req
                .header("accept")
                .map(|a| a.contains("text/html"))
                .unwrap_or(false);
            if wants_browser {
                Response::empty(302).header("location", "/").header(
                    "set-cookie",
                    &format!(
                        "mcode_token={}; path=/; max-age={}; httpOnly; sameSite=lax",
                        token, SESSION_TTL_SECONDS
                    ),
                )
            } else {
                Response::json_v(200, &json::o(vec![("token", json::s(&token))]))
            }
        }
        _ => Response::empty(404),
    }
}
