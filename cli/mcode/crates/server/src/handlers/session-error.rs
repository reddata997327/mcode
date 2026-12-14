//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/handlers/session-error.rs`.
//! Shared session/message/skill error constructors used by the session and
//! message handlers (`missingSession`, `missingMessage`, `failedMessageDecode`,
//! `failedSnapshot`, `skillLoadFailed`).

#![allow(
    dead_code,
    unused_variables,
    unused_imports,
    non_upper_case_globals,
    non_snake_case
)]

use crate::httpd::Response;
use crate::json::{self, J};

pub const GROUP_TAG: &str = "server.session";

fn tagged(tag: &str, message: &str, status: u16) -> Response {
    Response::json(
        status,
        json::to_string(&json::o(vec![
            ("_tag", json::s(tag)),
            ("message", json::s(message)),
        ])),
    )
}

/// `missingSession` — SessionNotFoundError 404.
pub fn missing_session() -> Response {
    tagged("SessionNotFoundError", "Session not found", 404)
}

/// `missingMessage` — MessageNotFoundError 404.
pub fn missing_message() -> Response {
    tagged("MessageNotFoundError", "Message not found", 404)
}

/// `failedMessageDecode` — 500 with a defect ref.
pub fn failed_message_decode(ref_: &str) -> Response {
    Response::json(
        500,
        json::to_string(&json::o(vec![
            ("_tag", json::s("UnknownError")),
            ("message", json::s("failed message decode")),
            ("ref", json::s(ref_)),
        ])),
    )
}

/// `failedSnapshot` — 500 with a defect ref.
pub fn failed_snapshot(ref_: &str) -> Response {
    Response::json(
        500,
        json::to_string(&json::o(vec![
            ("_tag", json::s("UnknownError")),
            ("message", json::s("failed snapshot")),
            ("ref", json::s(ref_)),
        ])),
    )
}

/// `skillLoadFailed` — SkillLoadError 502.
pub fn skill_load_failed(detail: &str) -> Response {
    tagged("SkillLoadError", detail, 502)
}

/// Session id shape validation shared by both handlers (`ses_` prefix).
pub fn valid_session_id(sid: &str) -> bool {
    sid.starts_with("ses_") && sid.len() > 4
}

/// Find one session in the store.
pub fn find_session<'a>(data: &'a crate::store::Data, sid: &str) -> Option<&'a J> {
    data.sessions
        .iter()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(sid))
}
