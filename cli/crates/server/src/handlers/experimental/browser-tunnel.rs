//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/handlers/experimental/browser-tunnel.rs`.
//! The binary browser-tunnel ws upgrade (BrowserTunnelGateway): requires
//! WebSocket upgrade + a live desktop attachment; typed 501 here.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const BROWSER_TUNNEL_GROUP_TAG: &str = "server.experimental";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let body = json::o(vec![
        ("_tag", json::s("PtyFeatureUnsupportedError")),
        (
            "message",
            json::s("browser.tunnel requires WebSocket upgrade + a live browser attachment; not available in the std-only mini server"),
        ),
    ]);
    Response::json_v(501, &body)
}
