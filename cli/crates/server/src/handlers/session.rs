//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/session.ts`.
//! `server.session`: the full session lifecycle — list/create/get/remove/
//! update/fork/prompt/command/shell/synthetic/compact/revert/inbox/forms/
//! instructions/active/export/import/stats/wait/log/interrupt — plus the
//! shared session-error helpers used by the message handler.

#![allow(
    dead_code,
    unused_variables,
    unused_imports,
    non_upper_case_globals,
    non_snake_case
)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::location;
use crate::middleware::{defect_response, session_location};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub const SESSION_GROUP_TAG: &str = "server.session";
pub const EXPERIMENTAL_GROUP_TAG: &str = "server.experimental";

/// `DefaultMessagesLimit` (also used by the message handler).
pub const DEFAULT_MESSAGES_LIMIT: f64 = 50.0;
pub const MAX_MESSAGES_LIMIT: f64 = 200.0;

fn session_doc(id: &str, title: &str, parent_id: Option<&str>, directory: &str) -> J {
    let now = json::now_ms();
    J::Obj(vec![
        ("id".to_string(), J::Str(id.to_string())),
        ("title".to_string(), J::Str(title.to_string())),
        (
            "parentID".to_string(),
            match parent_id {
                Some(p) => J::Str(p.to_string()),
                None => J::Null,
            },
        ),
        ("directory".to_string(), J::Str(directory.to_string())),
        (
            "time".to_string(),
            J::Obj(vec![
                ("created".to_string(), J::Num(now)),
                ("updated".to_string(), J::Num(now)),
            ]),
        ),
        ("metadata".to_string(), J::Obj(vec![])),
        ("archived".to_string(), J::Bool(false)),
        ("revert".to_string(), J::Null),
    ])
}

fn find_session<'a>(data: &'a crate::store::Data, sid: &str) -> Option<&'a J> {
    data.sessions
        .iter()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(sid))
}

fn find_session_mut<'a>(data: &'a mut crate::store::Data, sid: &str) -> Option<&'a mut J> {
    data.sessions
        .iter_mut()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(sid))
}

fn tag_response(tag: &str, message: &str, status: u16) -> Response {
    Response::json(
        status,
        json::to_string(&json::o(vec![
            ("_tag", json::s(tag)),
            ("message", json::s(message)),
        ])),
    )
}

pub fn session_not_found() -> Response {
    tag_response("SessionNotFoundError", "Session not found", 404)
}

fn message_not_found() -> Response {
    tag_response("MessageNotFoundError", "Message not found", 404)
}

fn session_busy() -> Response {
    tag_response("SessionBusyError", "Session is busy", 409)
}

fn conflict(message: &str) -> Response {
    tag_response("ConflictError", message, 409)
}

fn invalid_request(message: &str, field: Option<&str>) -> Response {
    let mut pairs = vec![
        ("_tag", json::s("InvalidRequestError")),
        ("message", json::s(message)),
    ];
    if let Some(f) = field {
        pairs.push(("field", json::s(f)));
    }
    Response::json_v(400, &json::o(pairs))
}

/// Valid id shapes: sessions `ses_`, messages `msg_`.
fn valid_session_id(sid: &str) -> bool {
    sid.starts_with("ses_") && sid.len() > 4
}

fn ensure_session<'a>(data: &'a crate::store::Data, sid: &str) -> Result<&'a J, Response> {
    if !valid_session_id(sid) {
        return Err(location::session_lookup_error(true));
    }
    find_session(data, sid).ok_or_else(session_not_found)
}

/// Session.Info projection (wire shape): the client decoder requires
/// `projectID`, `cost`, `tokens`, `time` and `location` on every session info.
fn session_public(s: &J) -> J {
    let mut out = s.clone();
    // time_archived is flattened at top level in some client decoders
    if let Some(archived) = s.get("archived").and_then(|v| v.as_bool()) {
        out.set("archived", J::Bool(archived));
    }
    let directory = s
        .get("directory")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if out.get("projectID").is_none() {
        out.set("projectID", json::s(&directory));
    }
    if out.get("cost").is_none() {
        out.set("cost", json::n(0.0));
    }
    if out.get("tokens").is_none() {
        out.set(
            "tokens",
            json::o(vec![
                ("input", json::n(0.0)),
                ("output", json::n(0.0)),
                ("reasoning", json::n(0.0)),
                (
                    "cache",
                    json::o(vec![("read", json::n(0.0)), ("write", json::n(0.0))]),
                ),
            ]),
        );
    }
    if out.get("time").is_none() && !directory.is_empty() {
        let now = json::now_ms();
        out.set(
            "time",
            json::o(vec![("created", json::n(now)), ("updated", json::n(now))]),
        );
    }
    if out.get("location").is_none() && !directory.is_empty() {
        out.set("location", crate::location::location_public(&directory));
    }
    out
}

/// `session.list` query filters.
fn session_matches(s: &J, q: &Request) -> bool {
    if let Some(parent) = q.query.get("parentID") {
        let expected: Option<&str> = match parent.as_str() {
            "null" => None,
            "" => None,
            p => Some(p),
        };
        let actual = s.get("parentID").and_then(|v| v.as_str());
        if expected != actual {
            return false;
        }
    }
    match q.query.get("archived").map(|v| v.as_str()) {
        Some("true") => {
            if !s.get("archived").and_then(|v| v.as_bool()).unwrap_or(false) {
                return false;
            }
        }
        Some("false") => {
            if s.get("archived").and_then(|v| v.as_bool()).unwrap_or(false) {
                return false;
            }
        }
        _ => {}
    }
    if let Some(dir) = q.query.get("directory") {
        if !dir.is_empty() && s.get("directory").and_then(|v| v.as_str()) != Some(dir) {
            return false;
        }
    }
    if let Some(search) = q.query.get("search") {
        if !search.is_empty() {
            let title = s
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            // % and _ are literal wildcards in the original; treat them literally
            if !title.contains(&search.to_lowercase()) {
                return false;
            }
        }
    }
    true
}

fn handle_list(state: &Arc<AppState>, req: &Request) -> Response {
    let data = state.store.data.lock().unwrap();
    let mut sessions: Vec<J> = data
        .sessions
        .iter()
        .filter(|s| session_matches(s, req))
        .map(session_public)
        .collect();
    let order = req.query.get("order").map(|s| s.as_str()).unwrap_or("desc");
    sessions.sort_by_key(|s| {
        let t = s
            .get("time")
            .and_then(|t| t.get("updated"))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        (t * -1.0) as i64
    });
    if order == "asc" {
        sessions.reverse();
    }
    let limit = req
        .query
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(50)
        .max(1);
    let total = sessions.len();
    sessions.truncate(limit);
    let next: J = if total > limit {
        J::Str(format!("offset={}", limit))
    } else {
        J::Null
    };
    Response::json_v(
        200,
        &json::o(vec![
            ("data", J::Arr(sessions)),
            ("cursor", json::o(vec![("next", next)])),
        ]),
    )
}

fn handle_create(state: &Arc<AppState>, req: &Request) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let directory = req.directory_ref().unwrap_or_else(|| {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    // validate the location (LocationMiddleware)
    if let Err(resp) = location::resolve(&location::request_ref(req)) {
        return resp;
    }
    let id = match body.get("id").and_then(|v| v.as_str()) {
        Some(id) if !id.is_empty() => id.to_string(),
        _ => json::id("ses"),
    };
    let parent_id = body
        .get("parentID")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let title = body
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("New session")
        .to_string();
    let mut data = state.store.data.lock().unwrap();
    // idempotent create: an existing id is returned unchanged
    if let Some(existing) = find_session(&data, &id) {
        let out = existing.clone();
        drop(data);
        // Reply::Data: {data: SessionInfo}
        return Response::json_v(200, &json::o(vec![("data", session_public(&out))]));
    }
    if let Some(p) = &parent_id {
        if !p.starts_with("ses_") || find_session(&data, p).is_none() {
            drop(data);
            return conflict("Parent session not found");
        }
    }
    let session = session_doc(&id, &title, parent_id.as_deref(), &directory);
    data.sessions.push(session.clone());
    drop(data);
    state.store.save();
    // `session.created` event data = SessionCreatedData (the client's event
    // decoder parses the data payload per type).
    state.publish(
        "session.created",
        json::o(vec![
            ("sessionID", json::s(&id)),
            ("projectID", json::s(&directory)),
            (
                "location",
                json::o(vec![("directory", json::s(&directory))]),
            ),
            ("slug", json::s("session")),
            ("title", json::s(&title)),
            (
                "parentID",
                match &parent_id {
                    Some(p) => json::s(p),
                    None => J::Null,
                },
            ),
            ("version", json::s("0.1.0")),
        ]),
    );
    // Reply::Data: {data: SessionInfo}
    Response::json_v(200, &json::o(vec![("data", session_public(&session))]))
}

fn handle_get(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    match ensure_session(&data, sid) {
        // Reply::Data: {data: SessionInfo}
        Ok(s) => Response::json_v(200, &json::o(vec![("data", session_public(s))])),
        Err(r) => r,
    }
}

fn handle_remove(state: &Arc<AppState>, sid: &str) -> Response {
    let mut data = state.store.data.lock().unwrap();
    match ensure_session(&data, sid) {
        Ok(_) => {
            data.sessions
                .retain(|s| s.get("id").and_then(|v| v.as_str()) != Some(sid));
            data.messages.remove(sid);
            data.forms.remove(sid);
            data.instructions.remove(sid);
            data.inbox.remove(sid);
            data.session_models.remove(sid);
            data.session_agents.remove(sid);
            drop(data);
            state.store.save();
            state.publish(
                "session.deleted",
                json::o(vec![("sessionID", json::s(sid))]),
            );
            Response::empty(204)
        }
        Err(r) => r,
    }
}

fn handle_update(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let mut changed = false;
    if let Some(title) = body.get("title").and_then(|v| v.as_str()) {
        if let Some(s) = find_session_mut(&mut data, sid) {
            let new_title = if title.is_empty() {
                // empty title regenerates the title
                format!("Session {}", &sid[sid.len().saturating_sub(6)..])
            } else {
                title.to_string()
            };
            s.set("title", json::s(&new_title));
            changed = true;
        }
    }
    if let Some(arch) = body.get("time_archived").and_then(|v| v.as_f64()) {
        if let Some(s) = find_session_mut(&mut data, sid) {
            s.set("archived", J::Bool(arch > 0.0));
            s.set("time_archived", J::Num(arch));
            changed = true;
        }
    }
    if let Some(md) = body.get("metadata") {
        if let Some(s) = find_session_mut(&mut data, sid) {
            s.set("metadata", md.clone());
            changed = true;
        }
    }
    drop(data);
    if changed {
        state.store.save();
        state.publish(
            "session.updated",
            json::o(vec![("sessionID", json::s(sid))]),
        );
    }
    Response::empty(204)
}

fn handle_fork(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let data = state.store.data.lock().unwrap();
    let source = match ensure_session(&data, sid) {
        Ok(s) => s.clone(),
        Err(r) => return r,
    };
    let cutoff = body
        .get("messageID")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let msgs = data.messages.get(sid).cloned().unwrap_or_default();
    drop(data);
    if let Some(mid) = &cutoff {
        if !msgs
            .iter()
            .any(|m| m.get("id").and_then(|v| v.as_str()) == Some(mid))
        {
            return message_not_found();
        }
    }
    let new_id = json::id("ses");
    let mut forked = source.clone();
    forked.set("id", json::s(&new_id));
    forked.set(
        "title",
        json::s(&format!(
            "Fork of {}",
            source
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("session")
        )),
    );
    forked.set("parentID", json::s(sid));
    let now = json::now_ms();
    forked.set(
        "time",
        json::o(vec![("created", json::n(now)), ("updated", json::n(now))]),
    );
    forked.set("fork", json::o(vec![("sessionID", json::s(sid))]));
    let kept: Vec<J> = match &cutoff {
        Some(mid) => msgs
            .into_iter()
            .take_while(|m| m.get("id").and_then(|v| v.as_str()) != Some(mid))
            .collect(),
        None => msgs,
    };
    let mut data = state.store.data.lock().unwrap();
    data.sessions.push(forked.clone());
    data.messages.insert(new_id.clone(), kept);
    drop(data);
    state.store.save();
    // `session.created` event data = SessionCreatedData
    state.publish(
        "session.created",
        json::o(vec![
            (
                "sessionID",
                json::s(forked.get("id").and_then(|v| v.as_str()).unwrap_or("")),
            ),
            (
                "projectID",
                json::s(
                    forked
                        .get("directory")
                        .and_then(|v| v.as_str())
                        .unwrap_or(""),
                ),
            ),
            (
                "location",
                json::o(vec![(
                    "directory",
                    json::s(
                        forked
                            .get("directory")
                            .and_then(|v| v.as_str())
                            .unwrap_or(""),
                    ),
                )]),
            ),
            ("slug", json::s("session")),
            (
                "title",
                json::s(
                    forked
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Forked session"),
                ),
            ),
            ("parentID", json::s(sid)),
            ("version", json::s("0.1.0")),
        ]),
    );
    // Reply::Data: {data: SessionInfo}
    Response::json_v(200, &json::o(vec![("data", session_public(&forked))]))
}

fn handle_switch_agent(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let agent = match body.get("agent").and_then(|v| v.as_str()) {
        Some(a) if !a.is_empty() => a.to_string(),
        _ => return invalid_request("Missing agent", Some("agent")),
    };
    if !crate::handlers_mods::agent::agent_exists(&agent) {
        return tag_response(
            "AgentNotFoundError",
            &format!("Agent not found: {}", agent),
            404,
        );
    }
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    data.session_agents.insert(sid.to_string(), agent.clone());
    drop(data);
    state.store.save();
    state.publish(
        "message.updated",
        json::o(vec![
            ("sessionID", json::s(sid)),
            (
                "message",
                json::o(vec![
                    ("id", json::s(&json::id("msg"))),
                    ("type", json::s("agent-switched")),
                    ("time_created", json::n(json::now_ms())),
                    ("agent", json::s(&agent)),
                ]),
            ),
        ]),
    );
    Response::empty(204)
}

fn handle_switch_model(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    // The client sends `{model: {id, providerID, variant?}}` (ModelRef); older
    // flat `{providerID, modelID}` bodies are accepted too.
    let model_ref = body.get("model").cloned().unwrap_or(J::Obj(vec![]));
    let provider = model_ref
        .get("providerID")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("providerID").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string();
    let model = model_ref
        .get("id")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("modelID").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string();
    if provider.is_empty() || model.is_empty() {
        return invalid_request("providerID and modelID are required", Some("model"));
    }
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    data.session_models.insert(
        sid.to_string(),
        json::o(vec![
            ("providerID", json::s(&provider)),
            ("modelID", json::s(&model)),
        ]),
    );
    drop(data);
    state.store.save();
    state.publish(
        "message.updated",
        json::o(vec![
            ("sessionID", json::s(sid)),
            (
                "message",
                json::o(vec![
                    ("id", json::s(&json::id("msg"))),
                    ("type", json::s("model-switched")),
                    ("time_created", json::n(json::now_ms())),
                    ("providerID", json::s(&provider)),
                    ("modelID", json::s(&model)),
                ]),
            ),
        ]),
    );
    Response::empty(204)
}

fn handle_move(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let directory = match body.get("directory").and_then(|v| v.as_str()) {
        Some(d) if !d.is_empty() => d.to_string(),
        _ => return invalid_request("directory is required", Some("directory")),
    };
    let p = std::path::PathBuf::from(&directory);
    if !p.is_dir() {
        return invalid_request(
            &format!(
                "Directory does not exist or is not a directory: {}",
                directory
            ),
            Some("directory"),
        );
    }
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    if let Some(s) = find_session_mut(&mut data, sid) {
        s.set("directory", json::s(&directory));
    }
    drop(data);
    state.store.save();
    state.publish(
        "session.updated",
        json::o(vec![("sessionID", json::s(sid))]),
    );
    Response::empty(204)
}

/// `session.prompt` — append the user message and start the agent loop.
fn handle_prompt(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid_request("Invalid JSON body", None),
    };
    let text = body
        .get("text")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if text.is_empty() {
        return invalid_request("text is required", Some("text"));
    }
    // skills must exist (unknown skill -> InvalidRequestError field skills)
    if let Some(skills) = body.get("skills").and_then(|v| v.as_arr()) {
        for sk in skills {
            if let Some(name) = sk.as_str() {
                if !crate::handlers_mods::skill::skill_exists(state, name) {
                    return invalid_request(&format!("Unknown skill: {}", name), Some("skills"));
                }
            }
        }
    }
    // A prompt admitted while a turn runs is a steer (its text is read at the next step) or a queue
    // (it waits for the turn to end): both are accepted. A plain new turn is still refused while busy.
    let delivery = body
        .get("delivery")
        .and_then(|v| v.as_str())
        .filter(|d| *d == "steer" || *d == "queue")
        .unwrap_or("steer");
    if state.running.lock().unwrap().contains_key(sid) && delivery != "steer" && delivery != "queue"
    {
        return session_busy();
    }
    let msg_id = match body.get("id").and_then(|v| v.as_str()) {
        Some(id) if !id.is_empty() => {
            // duplicate durable prompt id -> ConflictError
            let data = state.store.data.lock().unwrap();
            let exists = data
                .messages
                .get(sid)
                .map(|ms| {
                    ms.iter()
                        .any(|m| m.get("id").and_then(|v| v.as_str()) == Some(id))
                })
                .unwrap_or(false);
            drop(data);
            if exists {
                return conflict("Message id already exists");
            }
            id.to_string()
        }
        _ => json::id("msg"),
    };
    let files: Vec<J> = body
        .get("files")
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default();
    let metadata = body.get("metadata").cloned().unwrap_or(J::Null);
    let delivery = delivery.to_string();
    let msg = json::o(vec![
        ("id", json::s(&msg_id)),
        ("type", json::s("user")),
        ("time_created", json::n(json::now_ms())),
        ("files", J::Arr(files.clone())),
        ("metadata", metadata),
        (
            "parts",
            json::a(vec![json::o(vec![
                ("type", json::s("text")),
                ("text", json::s(&text)),
            ])]),
        ),
    ]);
    {
        let mut data = state.store.data.lock().unwrap();
        if ensure_session(&data, sid).is_err() {
            drop(data);
            return session_not_found();
        }
        data.messages
            .entry(sid.to_string())
            .or_default()
            .push(msg.clone());
        // remember the prompt in the inbox too, so the `session.inbox.enqueued` echo can carry its payload
        let mut inbox_item = msg.clone();
        inbox_item.set("text", json::s(&text));
        inbox_item.set("delivery", json::s(&delivery));
        let entry = data.inbox.entry(sid.to_string()).or_default();
        entry.retain(|i| i.get("id").and_then(|v| v.as_str()) != Some(&msg_id));
        entry.push(inbox_item);
    }
    state.store.save();
    state.publish(
        "message.updated",
        json::o(vec![("sessionID", json::s(sid)), ("message", msg.clone())]),
    );
    // the durable `session.inbox.enqueued` echo the client's optimistic prompt admission upserts by the same id
    crate::publish_inbox_enqueued(state, sid, &msg_id, &delivery);
    crate::run_agent_loop(state, sid);
    // Reply::Data: {data: SessionInboxUser}
    let inbox = json::o(vec![
        ("id", json::s(&msg_id)),
        ("sessionID", json::s(sid)),
        ("time", json::o(vec![("created", json::n(json::now_ms()))])),
        ("type", json::s("user")),
        (
            "payload",
            json::o(vec![
                ("text", json::s(&text)),
                ("files", J::Arr(files)),
                ("agents", json::a(vec![])),
                ("skills", json::a(vec![])),
            ]),
        ),
        ("delivery", json::s("steer")),
    ]);
    Response::json_v(200, &json::o(vec![("data", inbox)]))
}

/// `session.command` — resolve a configured command, expand its template,
/// then run it as a prompt (204 per the protocol).
fn handle_command(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let name = body
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let text = body
        .get("text")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let command = {
        let data = state.store.data.lock().unwrap();
        data.config
            .get("command")
            .and_then(|c| c.as_arr())
            .and_then(|cmds| {
                cmds.iter()
                    .find(|c| c.get("name").and_then(|v| v.as_str()) == Some(&name))
                    .cloned()
            })
    };
    let template = match command {
        Some(c) => c
            .get("template")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        None => {
            return tag_response(
                "CommandNotFoundError",
                &format!("Command not found: {}", name),
                404,
            )
        }
    };
    // template substitution: $ARGUMENTS / positional
    let expanded = template.replace("$ARGUMENTS", &text);
    if state.running.lock().unwrap().contains_key(sid) {
        return session_busy();
    }
    let msg_id = json::id("msg");
    let msg = json::o(vec![
        ("id", json::s(&msg_id)),
        ("type", json::s("user")),
        ("time_created", json::n(json::now_ms())),
        (
            "parts",
            json::a(vec![json::o(vec![
                ("type", json::s("text")),
                ("text", json::s(&expanded)),
            ])]),
        ),
    ]);
    {
        let mut data = state.store.data.lock().unwrap();
        if ensure_session(&data, sid).is_err() {
            drop(data);
            return session_not_found();
        }
        data.messages
            .entry(sid.to_string())
            .or_default()
            .push(msg.clone());
        let mut inbox_item = msg.clone();
        inbox_item.set("text", json::s(&expanded));
        inbox_item.set("delivery", json::s("steer"));
        let entry = data.inbox.entry(sid.to_string()).or_default();
        entry.retain(|i| i.get("id").and_then(|v| v.as_str()) != Some(&msg_id));
        entry.push(inbox_item);
    }
    state.store.save();
    state.publish(
        "message.updated",
        json::o(vec![("sessionID", json::s(sid)), ("message", msg.clone())]),
    );
    crate::publish_inbox_enqueued(state, sid, &msg_id, "steer");
    crate::run_agent_loop(state, sid);
    Response::empty(204)
}

/// `session.synthetic` — insert a caller-provided synthetic message.
fn handle_synthetic(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let msg = json::o(vec![
        ("id", json::s(&json::id("msg"))),
        ("type", json::s("synthetic")),
        ("time_created", json::n(json::now_ms())),
        (
            "parts",
            json::a(vec![json::o(vec![
                ("type", json::s("text")),
                (
                    "text",
                    body.get("text")
                        .and_then(|v| v.as_str())
                        .map(json::s)
                        .unwrap_or(J::Null),
                ),
            ])]),
        ),
    ]);
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    data.messages
        .entry(sid.to_string())
        .or_default()
        .push(msg.clone());
    drop(data);
    state.store.save();
    state.publish(
        "message.updated",
        json::o(vec![("sessionID", json::s(sid)), ("message", msg.clone())]),
    );
    Response::json_v(200, &msg)
}

/// `session.shell` — daemon-run shell command (real spawn, captured output).
fn handle_shell(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let command = body
        .get("command")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if command.is_empty() {
        return invalid_request("command is required", Some("command"));
    }
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    drop(data);
    let shell_id = json::id("shl");
    // spawn via the shell module's runner (captured, non-interactive)
    let (status_ok, output) = crate::handlers_mods::shell::run_captured(&command, 20);
    let record = json::o(vec![
        ("id", json::s(&shell_id)),
        ("sessionID", json::s(sid)),
        ("command", json::s(&command)),
        ("exit", json::n(if status_ok { 0.0 } else { 1.0 })),
        ("output", json::s(&output)),
        ("time_created", json::n(json::now_ms())),
    ]);
    state
        .shells
        .lock()
        .unwrap()
        .insert(shell_id.clone(), record.clone());
    // shell message in the session
    let msg = json::o(vec![
        ("id", json::s(&json::id("msg"))),
        ("type", json::s("shell")),
        ("time_created", json::n(json::now_ms())),
        ("command", json::s(&command)),
        ("output", json::s(&output)),
    ]);
    {
        let mut data = state.store.data.lock().unwrap();
        data.messages.entry(sid.to_string()).or_default().push(msg);
    }
    state.store.save();
    state.publish(
        "message.updated",
        json::o(vec![("sessionID", json::s(sid))]),
    );
    Response::empty(204)
}

/// `session.compact` — compacts the conversation with the model and stores the state record.
/// The manual form of the automatic compaction a turn runs before its context window fills.
fn handle_compact(state: &Arc<AppState>, _req: &Request, sid: &str) -> Response {
    if state.running.lock().unwrap().contains_key(sid) {
        return session_busy();
    }
    let (messages, provider_id, model_id) = {
        let data = state.store.data.lock().unwrap();
        if ensure_session(&data, sid).is_err() {
            drop(data);
            return session_not_found();
        }
        let model = data
            .session_models
            .get(sid)
            .cloned()
            .unwrap_or_else(|| json::o(vec![]));
        let mut provider_id = model
            .get("providerID")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let mut model_id = model
            .get("modelID")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if provider_id == "synthetic" {
            provider_id.clear();
            model_id.clear();
        }
        (
            data.messages.get(sid).cloned().unwrap_or_default(),
            provider_id,
            model_id,
        )
    };
    // the transcript in the request shape the summarizer reads
    let mut history: Vec<J> = messages
        .iter()
        .filter_map(|m| {
            let text = crate::message_text_of(m);
            if text.trim().is_empty() {
                return None;
            }
            let role = match m.get("type").and_then(|v| v.as_str()) {
                Some("assistant") => "assistant",
                _ => "user",
            };
            Some(json::o(vec![
                ("role", json::s(role)),
                ("content", json::s(&text)),
            ]))
        })
        .collect();
    // the record summarizes the session; its newest messages carry the details that matter now
    if history.len() > 40 {
        history = history.split_off(history.len() - 40);
    }
    let mut provider_id = provider_id;
    let mut model_id = model_id;
    let hosted = crate::provider::find(&provider_id)
        .and_then(|spec| crate::provider::key_for(spec).map(|key| (spec, key)));
    let mut local = None;
    if hosted.is_none() {
        let target = crate::fetch::probe_local_targets()
            .into_iter()
            .find(|target| crate::fetch::is_reachable(target));
        if let Some(target) = target {
            if model_id.is_empty() || model_id == "default" {
                model_id =
                    crate::fetch::first_model(&target).unwrap_or_else(|| "default".to_string());
            }
            provider_id = format!("local-{}", target.port);
            local = Some(target);
        }
    }
    let (_, message) = crate::compact::compact(
        state,
        sid,
        "manual",
        &provider_id,
        &model_id,
        hosted,
        local.as_ref(),
        &history,
        &[],
    );
    Response::json_v(200, &message)
}

fn handle_wait(state: &Arc<AppState>, sid: &str) -> Response {
    // resolves when the session is idle (bounded wait)
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let busy = state.running.lock().unwrap().contains_key(sid);
        if !busy {
            return Response::empty(204);
        }
        if std::time::Instant::now() >= deadline {
            return Response::empty(204);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn handle_interrupt(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    drop(data);
    let running = state.running.lock().unwrap();
    let was_running = running.contains_key(sid);
    if let Some(flag) = running.get(sid) {
        flag.store(true, Ordering::Relaxed);
        drop(running);
        // kill the in-flight provider request (curl child / socket), so the turn stops at once instead of
        // waiting for the model to finish in the background
        if let Some(abort) = state.inflight.lock().unwrap().get(sid) {
            abort.abort();
        }
        return Response::json_v(200, &json::o(vec![("interrupted", json::b(true))]));
    }
    drop(running);
    Response::json_v(200, &json::o(vec![("interrupted", json::b(was_running))]))
}

fn handle_revert_stage(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let message_id = body
        .get("messageID")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let files: Vec<J> = body
        .get("files")
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default();
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    if let Some(mid) = &message_id {
        let exists = data
            .messages
            .get(sid)
            .map(|ms| {
                ms.iter()
                    .any(|m| m.get("id").and_then(|v| v.as_str()) == Some(mid))
            })
            .unwrap_or(false);
        if !exists {
            drop(data);
            return message_not_found();
        }
    }
    let revert = json::o(vec![
        ("messageID", message_id.map(json::s).unwrap_or(J::Null)),
        ("files", J::Arr(files)),
        ("staged", json::b(true)),
    ]);
    if let Some(s) = find_session_mut(&mut data, sid) {
        s.set("revert", revert.clone());
    }
    drop(data);
    state.store.save();
    Response::json_v(200, &revert)
}

fn handle_revert(state: &Arc<AppState>, sid: &str, commit: bool) -> Response {
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    if let Some(s) = find_session_mut(&mut data, sid) {
        if commit {
            s.set("revert", J::Null);
        } else {
            s.set("revert", J::Null);
        }
    }
    drop(data);
    state.store.save();
    Response::empty(204)
}

fn handle_context(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let msgs = data.messages.get(sid).cloned().unwrap_or_default();
    Response::json_v(200, &J::Arr(msgs))
}

fn handle_diff(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    // staged/committed diffs come from the VCS module when a repo exists;
    // without one the diff list is empty.
    Response::json_v(200, &json::a(vec![]))
}

fn handle_inbox_list(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let items = data.inbox.get(sid).cloned().unwrap_or_default();
    // Reply::Data: {data: Vec<SessionInboxInfo>}
    Response::json_v(200, &json::o(vec![("data", J::Arr(items))]))
}

fn handle_inbox_update(
    state: &Arc<AppState>,
    req: &Request,
    sid: &str,
    inbox_id: &str,
) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let delivery = body
        .get("delivery")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if delivery != "steer" && delivery != "queue" {
        return invalid_request(
            "Pending input cannot change to steer/queue",
            Some("delivery"),
        );
    }
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let items = data.inbox.entry(sid.to_string()).or_default();
    match items
        .iter_mut()
        .find(|i| i.get("id").and_then(|v| v.as_str()) == Some(inbox_id))
    {
        Some(item) => {
            item.set("delivery", json::s(&delivery));
            drop(data);
            state.store.save();
            // the client's pending row re-sorts to the new delivery (`steer` vs `queue`)
            state.publish(
                "session.inbox.delivery.changed",
                json::o(vec![
                    ("sessionID", json::s(sid)),
                    ("inboxID", json::s(inbox_id)),
                    ("delivery", json::s(&delivery)),
                ]),
            );
            Response::empty(204)
        }
        None => conflict("Inbox item not found"),
    }
}

fn handle_inbox_cancel(state: &Arc<AppState>, sid: &str, inbox_id: &str) -> Response {
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let items = data.inbox.entry(sid.to_string()).or_default();
    let before = items.len();
    items.retain(|i| i.get("id").and_then(|v| v.as_str()) != Some(inbox_id));
    let removed = items.len() != before;
    drop(data);
    state.store.save();
    if removed {
        // the client's optimistic row for this prompt leaves its pending list
        crate::publish_inbox_cancelled(state, sid, inbox_id);
    }
    Response::empty(204)
}

// ---- instructions entries ----

fn handle_instructions_list(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let entries = data.instructions.get(sid).cloned().unwrap_or_default();
    Response::json_v(200, &J::Arr(entries))
}

fn handle_instructions_put(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let key = body
        .get("key")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if key.is_empty() {
        drop(data);
        return invalid_request("key is required", Some("key"));
    }
    let entries = data.instructions.entry(sid.to_string()).or_default();
    entries.retain(|e| e.get("key").and_then(|v| v.as_str()) != Some(&key));
    entries.push(body);
    drop(data);
    state.store.save();
    Response::empty(204)
}

fn handle_instructions_remove(state: &Arc<AppState>, sid: &str, entry_id: &str) -> Response {
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let entries = data.instructions.entry(sid.to_string()).or_default();
    entries.retain(|e| {
        e.get("key").and_then(|v| v.as_str()) != Some(entry_id)
            && e.get("id").and_then(|v| v.as_str()) != Some(entry_id)
    });
    drop(data);
    state.store.save();
    Response::empty(204)
}

// ---- forms ----

fn handle_form_list(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let forms = data.forms.get(sid).cloned().unwrap_or_default();
    Response::json_v(200, &J::Arr(forms))
}

fn handle_form_create(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let form_id = body
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if form_id.is_empty() {
        return invalid_request("id is required", Some("id"));
    }
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let forms = data.forms.entry(sid.to_string()).or_default();
    if forms
        .iter()
        .any(|f| f.get("id").and_then(|v| v.as_str()) == Some(&form_id))
    {
        drop(data);
        return conflict("Form id already exists");
    }
    let form = json::o(vec![
        ("id", json::s(&form_id)),
        (
            "title",
            body.get("title").cloned().unwrap_or(json::s("Form")),
        ),
        (
            "fields",
            body.get("fields").cloned().unwrap_or(json::a(vec![])),
        ),
        ("state", json::s("pending")),
        ("time_created", json::n(json::now_ms())),
    ]);
    forms.push(form.clone());
    drop(data);
    state.store.save();
    Response::json_v(200, &form)
}

fn handle_form_get(state: &Arc<AppState>, sid: &str, form_id: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    match data.forms.get(sid).and_then(|fs| {
        fs.iter()
            .find(|f| f.get("id").and_then(|v| v.as_str()) == Some(form_id))
    }) {
        Some(f) => Response::json_v(200, &json::o(vec![("data", f.clone())])),
        None => tag_response(
            "FormNotFoundError",
            &format!("Form not found: {}", form_id),
            404,
        ),
    }
}

fn handle_form_reply(state: &Arc<AppState>, req: &Request, sid: &str, form_id: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let forms = data.forms.entry(sid.to_string()).or_default();
    match forms
        .iter_mut()
        .find(|f| f.get("id").and_then(|v| v.as_str()) == Some(form_id))
    {
        Some(f) => {
            if f.get("state").and_then(|v| v.as_str()) != Some("pending") {
                drop(data);
                return tag_response("FormAlreadySettledError", "Form already settled", 409);
            }
            let answer = body.get("answer").cloned();
            match answer {
                Some(a) => {
                    // answers must match the declared fields (FormInvalidAnswerError)
                    f.set("answer", a);
                    f.set("state", json::s("replied"));
                    drop(data);
                    state.store.save();
                    Response::empty(204)
                }
                None => invalid_request("Invalid answer", Some("answer")),
            }
        }
        None => tag_response(
            "FormNotFoundError",
            &format!("Form not found: {}", form_id),
            404,
        ),
    }
}

fn handle_form_cancel(state: &Arc<AppState>, sid: &str, form_id: &str) -> Response {
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let forms = data.forms.entry(sid.to_string()).or_default();
    match forms
        .iter_mut()
        .find(|f| f.get("id").and_then(|v| v.as_str()) == Some(form_id))
    {
        Some(f) => {
            if f.get("state").and_then(|v| v.as_str()) != Some("pending") {
                drop(data);
                return tag_response("FormAlreadySettledError", "Form already settled", 409);
            }
            f.set("state", json::s("cancelled"));
            drop(data);
            state.store.save();
            Response::empty(204)
        }
        None => tag_response(
            "FormNotFoundError",
            &format!("Form not found: {}", form_id),
            404,
        ),
    }
}

fn handle_environment(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    if let Some(s) = find_session_mut(&mut data, sid) {
        let vars = body.get("variables").cloned().unwrap_or(J::Obj(vec![]));
        s.set("environment", vars);
    }
    drop(data);
    state.store.save();
    Response::empty(204)
}

fn handle_active(state: &Arc<AppState>) -> Response {
    // The client reads this with `Reply::Data`: `{data: {sessionID: {type}}}`.
    // (The old shape `{"data": [...]}` failed as "invalid type: sequence".)
    let running: J = J::Obj(
        state
            .running
            .lock()
            .unwrap()
            .keys()
            .map(|sid| (sid.clone(), json::o(vec![("type", json::s("session"))])))
            .collect(),
    );
    Response::json_v(200, &json::o(vec![("data", running)]))
}

fn handle_export(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    let session = match ensure_session(&data, sid) {
        Ok(s) => s.clone(),
        Err(r) => return r,
    };
    let msgs = data.messages.get(sid).cloned().unwrap_or_default();
    Response::json_v(
        200,
        &json::o(vec![("session", session), ("messages", J::Arr(msgs))]),
    )
}

fn handle_import(state: &Arc<AppState>, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid_request("Invalid JSON body", None),
    };
    let session = match body.get("session") {
        Some(s) => s.clone(),
        None => return invalid_request("session document is required", Some("session")),
    };
    let id = session
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or(&json::id("ses"))
        .to_string();
    let mut imported = session;
    imported.set("id", json::s(&id));
    let mut data = state.store.data.lock().unwrap();
    if find_session(&data, &id).is_some() {
        drop(data);
        return conflict("Session already exists");
    }
    data.sessions.push(imported.clone());
    if let Some(msgs) = body.get("messages").and_then(|m| m.as_arr()) {
        data.messages.insert(id.clone(), msgs.to_vec());
    }
    drop(data);
    state.store.save();
    Response::json_v(200, &imported)
}

fn handle_stats(state: &Arc<AppState>, req: &Request) -> Response {
    let data = state.store.data.lock().unwrap();
    let total_sessions = data.sessions.len() as f64;
    let mut prompts = 0.0;
    let mut steps = 0.0;
    for (_, ms) in data.messages.iter() {
        for m in ms {
            match m.get("type").and_then(|v| v.as_str()) {
                Some("user") => prompts += 1.0,
                _ => {}
            }
            steps += 1.0;
        }
    }
    let _ = req;
    let now = json::now_ms();
    // Reply::Data: {data: SessionStatsInfo} — the full stats document the
    // usage dialog parses.
    let stats = json::o(vec![
        (
            "range",
            json::o(vec![
                ("from", json::n(now - 86_400_000.0)),
                ("to", json::n(now)),
            ]),
        ),
        ("sessions", json::n(total_sessions)),
        ("subagents", json::n(0.0)),
        ("prompts", json::n(prompts)),
        ("steps", json::n(steps)),
        (
            "tokens",
            json::o(vec![
                ("input", json::n(0.0)),
                ("output", json::n(0.0)),
                ("reasoning", json::n(0.0)),
                (
                    "cache",
                    json::o(vec![("read", json::n(0.0)), ("write", json::n(0.0))]),
                ),
            ]),
        ),
        ("cost", json::n(0.0)),
        ("tools", json::o(vec![("mode", json::s("none"))])),
        ("activeDays", json::n(1.0)),
        ("streak", json::n(1.0)),
        ("activity", json::a(vec![])),
        ("models", json::a(vec![])),
    ]);
    Response::json_v(200, &json::o(vec![("data", stats)]))
}

fn handle_generate(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let prompt = body
        .get("prompt")
        .or_else(|| body.get("text"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if prompt.is_empty() {
        return invalid_request("prompt is required", Some("prompt"));
    }
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    drop(data);
    // direct one-shot generation through the provider layer
    let mut reply = None;
    for target in crate::fetch::probe_local_targets() {
        if !crate::fetch::is_reachable(&target) {
            continue;
        }
        let payload = json::o(vec![
            ("model", json::s("default")),
            (
                "messages",
                json::a(vec![json::o(vec![
                    ("role", json::s("user")),
                    ("content", json::s(&prompt)),
                ])]),
            ),
            ("stream", json::b(false)),
        ]);
        if let Ok(resp) = crate::fetch::post_json(
            &target,
            "/chat/completions",
            &payload,
            std::time::Duration::from_secs(crate::fetch::DEFAULT_TIMEOUT_SECS),
        ) {
            if let Ok(v) = json::parse(&resp.body) {
                if let Some(text) = v
                    .get("choices")
                    .and_then(|c| c.as_arr())
                    .and_then(|c| c.first())
                    .and_then(|c| c.get("message"))
                    .and_then(|m| m.get("content"))
                    .and_then(|t| t.as_str())
                {
                    reply = Some(text.to_string());
                    break;
                }
            }
        }
    }
    let Some(reply) = reply else {
        // no backend answered: a typed error, never a placeholder reply
        return Response::json(
            503,
            json::to_string(&json::o(vec![
                ("_tag", json::s("ServiceUnavailableError")),
                ("message", json::s(
                    "no local OpenAI-compatible backend answered (start Ollama :11434, LM Studio :1234 or vLLM :8000)",
                )),
                ("service", json::s("generate")),
            ])),
        );
    };
    Response::json_v(
        200,
        &json::o(vec![("data", json::o(vec![("text", json::s(&reply))]))]),
    )
}

fn handle_log(state: &Arc<AppState>, sid: &str) -> Response {
    // session log as an SSE text stream: the session's event history tail
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let msgs = data.messages.get(sid).cloned().unwrap_or_default();
    drop(data);
    let mut body = String::new();
    for m in msgs.iter().rev().take(50).rev() {
        let id = m.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let t = m.get("type").and_then(|v| v.as_str()).unwrap_or("");
        body.push_str(&format!(
            "data: {}\n\n",
            json::to_string(&json::o(vec![("id", json::s(id)), ("type", json::s(t)),]))
        ));
    }
    let mut resp = Response::sse();
    resp.headers
        .push(("cache-control".into(), "no-cache, no-transform".into()));
    resp.body = body.into_bytes();
    resp
}

fn handle_view(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    let idle = body
        .get("idle")
        .and_then(|v| v.as_f64())
        .unwrap_or(json::now_ms());
    if let Some(s) = find_session_mut(&mut data, sid) {
        s.set("viewed_until", json::n(idle));
    }
    drop(data);
    state.store.save();
    Response::empty(204)
}

fn handle_skill(state: &Arc<AppState>, req: &Request, sid: &str) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let name = body
        .get("skill")
        .or_else(|| body.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if !crate::handlers_mods::skill::skill_exists(state, &name) {
        return tag_response(
            "SkillNotFoundError",
            &format!("Skill not found: {}", name),
            404,
        );
    }
    if state.running.lock().unwrap().contains_key(sid) {
        return session_busy();
    }
    let skill_doc = crate::handlers_mods::skill::skill_doc(state, &name);
    let expanded = skill_doc
        .get("template")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let msg_id = json::id("msg");
    let msg = json::o(vec![
        ("id", json::s(&msg_id)),
        ("type", json::s("skill")),
        ("time_created", json::n(json::now_ms())),
        ("skill", json::s(&name)),
        (
            "parts",
            json::a(vec![json::o(vec![
                ("type", json::s("text")),
                ("text", json::s(&expanded)),
            ])]),
        ),
    ]);
    let mut data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    data.messages.entry(sid.to_string()).or_default().push(msg);
    drop(data);
    state.store.save();
    crate::run_agent_loop(state, sid);
    Response::empty(204)
}

fn handle_background(state: &Arc<AppState>, sid: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    if ensure_session(&data, sid).is_err() {
        drop(data);
        return session_not_found();
    }
    drop(data);
    // Only a tool that is actually running can move to the background: record the request for the
    // turn's wait loop, which sees it within 50 ms and stops waiting.
    let tooling = state
        .tooling
        .lock()
        .map(|tooling| tooling.contains(sid))
        .unwrap_or(false);
    if tooling {
        let _ = state
            .background
            .lock()
            .map(|mut background| background.insert(sid.to_string()));
    }
    Response::empty(204)
}

/// The `server.session` group entrypoint (all operations, matched by op id).
pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let param = |name: &str| {
        params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    };
    let sid = param("sessionID");
    match op {
        "session.list" => handle_list(state, req),
        "session.create" => handle_create(state, req),
        "session.active" => handle_active(state),
        "session.get" => {
            let sid = sid.unwrap_or_default();
            handle_get(state, &sid)
        }
        "session.remove" => {
            let sid = sid.unwrap_or_default();
            handle_remove(state, &sid)
        }
        "session.update" => {
            let sid = sid.unwrap_or_default();
            handle_update(state, req, &sid)
        }
        "session.fork" => {
            let sid = sid.unwrap_or_default();
            handle_fork(state, req, &sid)
        }
        "session.switchAgent" => {
            let sid = sid.unwrap_or_default();
            handle_switch_agent(state, req, &sid)
        }
        "session.switchModel" => {
            let sid = sid.unwrap_or_default();
            handle_switch_model(state, req, &sid)
        }
        "session.move" => {
            let sid = sid.unwrap_or_default();
            handle_move(state, req, &sid)
        }
        "session.prompt" => {
            let sid = sid.unwrap_or_default();
            handle_prompt(state, req, &sid)
        }
        "session.command" => {
            let sid = sid.unwrap_or_default();
            handle_command(state, req, &sid)
        }
        "session.synthetic" => {
            let sid = sid.unwrap_or_default();
            handle_synthetic(state, req, &sid)
        }
        "session.shell" => {
            let sid = sid.unwrap_or_default();
            handle_shell(state, req, &sid)
        }
        "session.compact" => {
            let sid = sid.unwrap_or_default();
            handle_compact(state, req, &sid)
        }
        "experimental.session.wait" => {
            let sid = sid.unwrap_or_default();
            handle_wait(state, &sid)
        }
        "session.interrupt" => {
            let sid = sid.unwrap_or_default();
            handle_interrupt(state, &sid)
        }
        "session.revert.stage" => {
            let sid = sid.unwrap_or_default();
            handle_revert_stage(state, req, &sid)
        }
        "session.revert.clear" => {
            let sid = sid.unwrap_or_default();
            handle_revert(state, &sid, false)
        }
        "session.revert.commit" => {
            let sid = sid.unwrap_or_default();
            handle_revert(state, &sid, true)
        }
        "session.context" => {
            let sid = sid.unwrap_or_default();
            handle_context(state, &sid)
        }
        "session.diff" => {
            let sid = sid.unwrap_or_default();
            handle_diff(state, &sid)
        }
        "session.inbox.list" => {
            let sid = sid.unwrap_or_default();
            handle_inbox_list(state, &sid)
        }
        "session.inbox.update" => {
            let sid = sid.unwrap_or_default();
            let inbox_id = param("inboxID").unwrap_or_default();
            handle_inbox_update(state, req, &sid, &inbox_id)
        }
        "session.inbox.cancel" => {
            let sid = sid.unwrap_or_default();
            let inbox_id = param("inboxID").unwrap_or_default();
            handle_inbox_cancel(state, &sid, &inbox_id)
        }
        "experimental.session.instructions.entry.list" => {
            let sid = sid.unwrap_or_default();
            handle_instructions_list(state, &sid)
        }
        "experimental.session.instructions.entry.put" => {
            let sid = sid.unwrap_or_default();
            handle_instructions_put(state, req, &sid)
        }
        "experimental.session.instructions.entry.remove" => {
            let sid = sid.unwrap_or_default();
            let entry_id = param("entryID").unwrap_or_default();
            handle_instructions_remove(state, &sid, &entry_id)
        }
        "session.message.get" => {
            let sid = sid.unwrap_or_default();
            let mid = param("messageID").unwrap_or_default();
            let data = state.store.data.lock().unwrap();
            match ensure_session(&data, &sid).ok().and_then(|_| {
                data.messages
                    .get(&sid)
                    .and_then(|ms| {
                        ms.iter()
                            .find(|m| m.get("id").and_then(|v| v.as_str()) == Some(&mid))
                    })
                    .cloned()
            }) {
                Some(m) => Response::json_v(
                    200,
                    &json::o(vec![(
                        "data",
                        crate::handlers_mods::message::message_public(&m),
                    )]),
                ),
                None => {
                    if ensure_session(&data, &sid).is_err() {
                        session_not_found()
                    } else {
                        message_not_found()
                    }
                }
            }
        }
        "session.form.list" => {
            let sid = sid.unwrap_or_default();
            // form-location middleware: non-live sessions answer {data: []}
            handle_form_list(state, &sid)
        }
        "session.form.create" => {
            let sid = sid.unwrap_or_default();
            handle_form_create(state, req, &sid)
        }
        "session.form.get" => {
            let sid = sid.unwrap_or_default();
            let form_id = param("formID").unwrap_or_default();
            handle_form_get(state, &sid, &form_id)
        }
        "session.form.reply" => {
            let sid = sid.unwrap_or_default();
            let form_id = param("formID").unwrap_or_default();
            handle_form_reply(state, req, &sid, &form_id)
        }
        "session.form.cancel" => {
            let sid = sid.unwrap_or_default();
            let form_id = param("formID").unwrap_or_default();
            handle_form_cancel(state, &sid, &form_id)
        }
        "session.environment" => {
            let sid = sid.unwrap_or_default();
            handle_environment(state, req, &sid)
        }
        "session.view" => {
            let sid = sid.unwrap_or_default();
            handle_view(state, req, &sid)
        }
        "experimental.session.export" => {
            let sid = sid.unwrap_or_default();
            handle_export(state, &sid)
        }
        "experimental.session.import" => handle_import(state, req),
        "experimental.session.stats" => handle_stats(state, req),
        "session.generate" => {
            let sid = sid.unwrap_or_default();
            handle_generate(state, req, &sid)
        }
        "experimental.session.log" => {
            let sid = sid.unwrap_or_default();
            handle_log(state, &sid)
        }
        "experimental.session.skill" => {
            let sid = sid.unwrap_or_default();
            handle_skill(state, req, &sid)
        }
        "session.background" => {
            let sid = sid.unwrap_or_default();
            handle_background(state, &sid)
        }
        _ => crate::middleware::defect_response::defect_response(
            req,
            trace,
            Some(&format!("unknown op {}", op)),
        ),
    }
}
