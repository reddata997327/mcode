//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/event.rs`.
//! `server.event`: the single raw SSE operation `event.subscribe` — the
//! initial `server.connected` frame, live events from the feed, and 15s
//! heartbeats (the lib.rs SSE runner performs the streaming; this module
//! provides the handler + frame encoding contract).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const EVENT_GROUP_TAG: &str = "server.event";
pub const EVENT_CONTENT_TYPE: &str = "text/event-stream";
pub const HEARTBEAT_INTERVAL_SECONDS: u64 = 15;
pub const HEARTBEAT_FRAME: &str = ": heartbeat\n\n";

/// Response headers set on the stream response.
pub static EVENT_RESPONSE_HEADERS: &[(&str, &str)] = &[
    ("Cache-Control", "no-cache, no-transform"),
    ("X-Accel-Buffering", "no"),
    ("X-Content-Type-Options", "nosniff"),
];

/// `Event.ID.create()` parity helper (see event-feed.rs for the bus type).
pub fn event_id() -> String {
    crate::event_feed::Event::create()
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    // the live stream is performed by lib.rs::run_sse once the response
    // headers are flushed; here we only validate the type filter.
    let types: Option<Vec<String>> = req.query.get("types").map(|t| {
        t.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    });
    if let Some(types) = &types {
        // bare "rpc." is invalid (prefix only)
        if types.iter().any(|t| t == "rpc.") {
            let body = json::o(vec![
                ("_tag", json::s("InvalidRequestError")),
                ("message", json::s("Invalid event type filter")),
            ]);
            return Response::json_v(400, &body);
        }
    }
    let _ = state; // streaming continues in handle_conn
    let mut resp = Response::sse();
    for (k, v) in EVENT_RESPONSE_HEADERS {
        resp.headers.push((k.to_string(), v.to_string()));
    }
    resp
}
