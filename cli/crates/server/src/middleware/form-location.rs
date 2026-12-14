//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/middleware/form-location.rs`.
//! The temporary `sessionID === "global"` MCP elicitation escape hatch:
//! bypass session lookup and provide location services from requestRef.
//! General session APIs must not use that sentinel.

#![allow(dead_code)]

use crate::httpd::Request;
use crate::json::{self, J};

/// The `global` sentinel sessionID (MCP elicitation hack — do not use with
/// general session APIs, per api.rs).
pub const GLOBAL_SENTINEL: &str = "global";

/// `formLocationLayer`: params.sessionID === "global" -> synthetic context
/// from requestRef; otherwise the normal session-location resolution runs.
pub fn is_global_sentinel(session_id: Option<&str>) -> bool {
    session_id == Some(GLOBAL_SENTINEL)
}

/// Context produced for the global sentinel: the request's location only.
pub fn global_context(request: &Request) -> J {
    let directory = request.directory_ref().unwrap_or_else(|| {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    json::o(vec![
        ("session_id", json::s(GLOBAL_SENTINEL)),
        ("directory", json::s(&directory)),
        ("global", json::b(true)),
    ])
}
