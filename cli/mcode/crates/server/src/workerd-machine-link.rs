//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/workerd-machine-link.rs`.
//! The workerd machine-link ws upgrade (hibernation-aware). Constants are
//! preserved verbatim; the upgrade itself requires the Durable Object
//! WebSocketPair runtime and is gated there.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::handlers_mods::machine::MACHINE_LINK_PATH;
use crate::httpd::Request;

pub const TAG: &str = "mcode-machine-link";
/// Unread bound -> carrier ends (8 MiB).
pub const MAX_WAITING: usize = 8 * 1024 * 1024;
pub const TOO_BIG: u16 = 1009;
pub const OPEN: u16 = 1;
pub const CLOSING: u16 = 2;
/// Keepalive interval (25s) holding the DO awake while any link is busy.
pub const KEEPALIVE_MS: u64 = 25_000;
/// Noise protocol message bounds for binary frames.
pub const MAX_FRAME: usize = 65_535;
pub const MIN_FRAME: usize = 16;

/// `isUpgrade(request)`: GET + `Upgrade: websocket` + `Connection: upgrade`
/// + the machine-link path + not request-site rejected.
pub fn is_upgrade(req: &Request) -> bool {
    if req.method != "GET" || req.path != MACHINE_LINK_PATH {
        return false;
    }
    let upgrade = req
        .header("upgrade")
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false);
    let connection = req
        .header("connection")
        .map(|v| v.to_ascii_lowercase().contains("upgrade"))
        .unwrap_or(false);
    upgrade
        && connection
        && !crate::request_site::rejected(req, &crate::cors::CorsOptions::default())
}

/// Sendable close codes: 1000-1014 minus {1004, 1005, 1006}, or 3000-4999.
pub fn sendable_close_code(code: u16) -> bool {
    if (3000..=4999).contains(&code) {
        return true;
    }
    (1000..=1014).contains(&code) && !matches!(code, 1004 | 1005 | 1006)
}
