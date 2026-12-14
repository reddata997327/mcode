//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/message.rs`.
//! `server.message`: cursor-paginated message listing with the base64url
//! cursor codec (`{id, order, direction}`), inbox-pending items excluded.

#![allow(
    dead_code,
    unused_variables,
    unused_imports,
    non_upper_case_globals,
    non_snake_case
)]

use crate::handlers_mods::session_error;
use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const MESSAGE_GROUP_TAG: &str = "server.message";
pub const DEFAULT_MESSAGES_LIMIT: f64 = 50.0;
pub const MAX_MESSAGES_LIMIT: f64 = 200.0;

/// The `Cursor` schema: `{id, order: "asc"|"desc", direction: "previous"|"next"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    pub id: String,
    pub order: String,
    pub direction: String,
}

/// `cursor.encode`: `Buffer.from(JSON.stringify({id, order, direction})).toString("base64url")`.
pub fn cursor_encode(id: &str, order: &str, direction: &str) -> String {
    let doc = json::o(vec![
        ("id", json::s(id)),
        ("order", json::s(order)),
        ("direction", json::s(direction)),
    ]);
    json::b64url_encode(json::to_string(&doc).as_bytes())
}

/// `cursor.decode`: base64url -> JSON -> schema-validated Cursor.
pub fn cursor_decode(input: &str) -> Option<Cursor> {
    let bytes = json::b64url_decode(input)?;
    let txt = String::from_utf8(bytes).ok()?;
    let v = json::parse(&txt).ok()?;
    let id = v.get("id").and_then(|x| x.as_str())?.to_string();
    let order = v.get("order").and_then(|x| x.as_str())?.to_string();
    let direction = v.get("direction").and_then(|x| x.as_str())?.to_string();
    if order != "asc" && order != "desc" {
        return None;
    }
    if direction != "previous" && direction != "next" {
        return None;
    }
    Some(Cursor {
        id,
        order,
        direction,
    })
}

fn invalid_cursor(message: &str) -> Response {
    Response::json(
        400,
        json::to_string(&json::o(vec![
            ("_tag", json::s("InvalidCursorError")),
            ("message", json::s(message)),
        ])),
    )
}

/// Projects a stored message document into the wire shape the TUI client
/// parses (`SessionMessageInfo`): user messages carry `text` +
/// `time:{created}`, assistant messages carry `agent`, `model` and
/// `content:[{type:"text", text}]`. Unknown kinds are passed through (the
/// client keeps them as `Unknown`).
pub fn message_public(m: &J) -> J {
    let kind = m
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let id = m
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let created = m
        .get("time_created")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let text = crate::message_text_of(m);
    let metadata = m.get("metadata").cloned().unwrap_or(J::Null);
    match kind.as_str() {
        "user" => {
            let files = m.get("files").cloned().unwrap_or_else(|| json::a(vec![]));
            json::o(vec![
                ("id", json::s(&id)),
                ("time", json::o(vec![("created", json::n(created))])),
                ("type", json::s("user")),
                ("text", json::s(&text)),
                ("files", files),
                ("metadata", metadata),
            ])
        }
        "assistant" => {
            let provider = m
                .get("providerID")
                .and_then(|v| v.as_str())
                .unwrap_or("synthetic")
                .to_string();
            let model = m
                .get("modelID")
                .and_then(|v| v.as_str())
                .unwrap_or("default")
                .to_string();
            // every stored part becomes a client content item: text parts as they are,
            // tool parts as completed calls carrying their input (the TUI's todo sidebar
            // and tool rows derive from exactly this shape)
            let mut content: Vec<J> = Vec::new();
            for part in m
                .get("parts")
                .and_then(|p| p.as_arr())
                .into_iter()
                .flatten()
            {
                match part.get("type").and_then(|v| v.as_str()).unwrap_or("") {
                    "text" => {
                        let text = part.get("text").and_then(|v| v.as_str()).unwrap_or("");
                        if text.is_empty() {
                            continue;
                        }
                        content.push(json::o(vec![
                            ("type", json::s("text")),
                            ("text", json::s(text)),
                        ]));
                    }
                    "tool" => {
                        let call_id = part.get("callID").and_then(|v| v.as_str()).unwrap_or("");
                        let name = part.get("tool").and_then(|v| v.as_str()).unwrap_or("");
                        if call_id.is_empty() || name.is_empty() {
                            continue;
                        }
                        let input = part
                            .get("state")
                            .and_then(|s| s.get("input"))
                            .cloned()
                            .unwrap_or(J::Obj(vec![]));
                        content.push(json::o(vec![
                            ("type", json::s("tool")),
                            ("id", json::s(call_id)),
                            ("name", json::s(name)),
                            ("executed", json::b(true)),
                            ("time", json::o(vec![("created", json::n(created))])),
                            (
                                "state",
                                json::o(vec![
                                    ("status", json::s("completed")),
                                    ("input", input),
                                    ("content", J::Arr(vec![])),
                                ]),
                            ),
                        ]));
                    }
                    _ => {}
                }
            }
            // the step's real token usage, stored by `append_assistant`
            let tokens = m.get("tokens").cloned().unwrap_or_else(|| {
                json::o(vec![
                    ("input", json::n(0.0)),
                    ("output", json::n(0.0)),
                    ("reasoning", json::n(0.0)),
                    (
                        "cache",
                        json::o(vec![("read", json::n(0.0)), ("write", json::n(0.0))]),
                    ),
                ])
            });
            json::o(vec![
                ("id", json::s(&id)),
                ("time", json::o(vec![("created", json::n(created))])),
                ("type", json::s("assistant")),
                ("agent", json::s("roma")),
                (
                    "model",
                    json::o(vec![
                        ("id", json::s(&model)),
                        ("providerID", json::s(&provider)),
                    ]),
                ),
                ("content", J::Arr(content)),
                ("cost", json::n(0.0)),
                ("tokens", tokens),
                ("metadata", metadata),
            ])
        }
        _ => m.clone(),
    }
}

/// `session.message.list` — cursor/order/limit/type paging. Items still in
/// the inbox are excluded.
pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let sid = params
        .iter()
        .find(|(k, _)| k == "sessionID")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    // cursor cannot be combined with order
    let has_cursor = req
        .query
        .get("cursor")
        .map(|c| !c.is_empty())
        .unwrap_or(false);
    let has_order = req
        .query
        .get("order")
        .map(|o| !o.is_empty())
        .unwrap_or(false);
    if has_cursor && has_order {
        return invalid_cursor("Cursor cannot be combined with order");
    }
    let decoded = match req.query.get("cursor") {
        Some(c) if !c.is_empty() => match cursor_decode(c) {
            Some(d) => Some(d),
            None => return invalid_cursor("Invalid cursor"),
        },
        _ => None,
    };
    let order = decoded
        .as_ref()
        .map(|d| d.order.clone())
        .unwrap_or_else(|| {
            req.query
                .get("order")
                .cloned()
                .unwrap_or_else(|| "desc".into())
        });
    let limit = req
        .query
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .map(|l| l.clamp(1, 200))
        .unwrap_or(50);
    let type_filter = req.query.get("type").cloned().filter(|t| !t.is_empty());

    let data = state.store.data.lock().unwrap();
    // session existence first
    let session = data
        .sessions
        .iter()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(&sid));
    if session.is_none() {
        drop(data);
        return session_error::missing_session();
    }
    let mut messages: Vec<J> = data
        .messages
        .get(&sid)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|m| {
            // inbox-pending messages are excluded from the listing
            !matches!(m.get("inbox_pending").and_then(|v| v.as_bool()), Some(true))
        })
        .collect();
    if let Some(t) = &type_filter {
        messages.retain(|m| m.get("type").and_then(|v| v.as_str()) == Some(t));
    }
    // stable ordering by creation time (append order == creation order)
    match order.as_str() {
        "asc" => messages.sort_by_key(|m| {
            m.get("time_created")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as i64
        }),
        _ => messages.sort_by_key(|m| {
            -(m.get("time_created")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as i64)
        }),
    }
    // cursor paging: position around the cursor id
    if let Some(d) = &decoded {
        let pos = messages
            .iter()
            .position(|m| m.get("id").and_then(|v| v.as_str()) == Some(&d.id));
        match pos {
            Some(p) => {
                let start = if d.direction == "next" { p + 1 } else { 0 };
                let end = if d.direction == "next" {
                    messages.len()
                } else {
                    p
                };
                messages = messages[start.min(end)..end.max(start)].to_vec();
                if d.direction == "previous" {
                    // take the `limit` items ending just before the cursor
                    let take_from = end.saturating_sub(limit);
                    messages = messages[take_from..end].to_vec();
                }
            }
            None => {
                drop(data);
                return invalid_cursor("Invalid cursor");
            }
        }
    }
    let total = messages.len();
    messages.truncate(limit);
    let first = messages
        .first()
        .and_then(|m| m.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()));
    let last = messages
        .last()
        .and_then(|m| m.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()));
    let previous = first
        .map(|id| json::s(&cursor_encode(&id, &order, "previous")))
        .unwrap_or(J::Null);
    let next = last
        .map(|id| json::s(&cursor_encode(&id, &order, "next")))
        .unwrap_or(J::Null);
    let mut next = next;
    if total <= limit {
        next = J::Null;
    }
    let data: Vec<J> = messages.iter().map(message_public).collect();
    Response::json_v(
        200,
        &json::o(vec![
            ("data", J::Arr(data)),
            (
                "cursor",
                json::o(vec![("previous", previous), ("next", next)]),
            ),
        ]),
    )
}
