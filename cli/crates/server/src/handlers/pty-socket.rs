//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/pty-socket.rs`.
//! The pty socket ticket plumbing: minting/connecting over a raw socket.
//! std-only Rust has no pty allocation, so every operation here answers the
//! typed unsupported error from handlers/pty.rs.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::handlers_mods::pty;
use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PTY_SOCKET_GROUP_TAG: &str = "server.pty";

/// Ticket shape (PtyTicket.node): `{ptyID, ticket, expires}`.
pub fn mint_ticket(pty_id: &str) -> J {
    json::o(vec![
        ("ptyID", json::s(pty_id)),
        (
            "ticket",
            json::s(&format!(
                "ptytkt_{}",
                crate::request_tracing::random_hex(16)
            )),
        ),
        ("expires", json::n(json::now_ms() + 30_000.0)),
    ])
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    // the socket path is only reachable through a ticketed upgrade, which
    // the mini server does not implement
    pty::unsupported()
}
