//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/middleware/session-location.rs`.
//! Resolves `:sessionID` path params into a validated session context for
//! downstream handlers (`SessionLocationMiddleware{sessions, instances}`).

#![allow(dead_code)]

use crate::httpd::Response;
use crate::json::{self, J};

/// The per-request session context produced by the middleware.
#[derive(Debug, Clone)]
pub struct SessionContext {
    pub session_id: String,
    pub directory: String,
}

/// `sessionLocationLayer(sessions, instances)`: missing param ->
/// InvalidRequestError "Missing sessionID path parameter" 400; unknown
/// session -> SessionNotFoundError 404. On success returns the context.
pub fn resolve_session<'a>(sessions: &'a [J], session_id: Option<&str>) -> Result<&'a J, Response> {
    let sid = match session_id {
        Some(s) if !s.is_empty() => s,
        _ => {
            let body = json::o(vec![
                ("_tag", json::s("InvalidRequestError")),
                ("message", json::s("Missing sessionID path parameter")),
            ]);
            return Err(Response::json_v(400, &body));
        }
    };
    // ID shape: sessions are `ses_...` (bad shape -> invalid request)
    if !sid.starts_with("ses_") {
        return Err(crate::location::session_lookup_error(true));
    }
    match sessions
        .iter()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(sid))
    {
        Some(session) => Ok(session),
        None => Err(crate::location::session_lookup_error(false)),
    }
}

/// `session.form.list` special case: non-live sessions answer `{data: []}`
/// immediately (forms are in-memory; listing must not boot a Location).
pub fn empty_form_list(session_live: bool) -> Option<Response> {
    if session_live {
        None
    } else {
        Some(Response::json_v(
            200,
            &json::o(vec![("data", json::a(vec![]))]),
        ))
    }
}
