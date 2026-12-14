//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/handlers/persistent-pty.rs`.
//! The persistent pty daemon group: the mini server reports the daemon as
//! unavailable (503 `{service:"mcode-pty"}`) per the wire contract.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PERSISTENT_PTY_GROUP_TAG: &str = "server.persistent-pty";

pub fn unavailable() -> Response {
    Response::json(
        503,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ServiceUnavailableError")),
            ("message", json::s("mcode-pty")),
            ("service", json::s("mcode-pty")),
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
    unavailable()
}
