//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/automation.rs`.
//! `server.experimental` automations: create/list/get/pause/resume/delete,
//! gated by the automations flag; unattended permission asks.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const AUTOMATION_GROUP_TAG: &str = "server.experimental";

fn forbidden(message: &str) -> Response {
    Response::json(
        403,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ForbiddenError")),
            ("message", json::s(message)),
        ])),
    )
}

fn automations_enabled(state: &Arc<AppState>) -> bool {
    let data = state.store.data.lock().unwrap();
    let on = data
        .config
        .get("flags")
        .and_then(|f| f.get("experimental.automations"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    drop(data);
    on
}

fn automation_not_found(id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("AutomationNotFoundError")),
            ("message", json::s(format!("Automation not found: {}", id))),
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
    if !automations_enabled(state) {
        return forbidden("Automations are not enabled");
    }
    let id = params
        .iter()
        .find(|(k, _)| k == "automationID")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    match op {
        "automation.create" => {
            let body = match req.body_json() {
                Some(b) => b,
                None => {
                    return crate::middleware::schema_error::invalid_request(
                        "Invalid JSON body",
                        None,
                    )
                }
            };
            let id_new = format!("aut_{}", crate::request_tracing::random_hex(10));
            let doc = json::o(vec![
                ("id", json::s(&id_new)),
                (
                    "sessionID",
                    json::s(body.get("sessionID").and_then(|v| v.as_str()).unwrap_or("")),
                ),
                (
                    "title",
                    json::s(
                        body.get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Automation"),
                    ),
                ),
                ("schedule", body.get("schedule").cloned().unwrap_or(J::Null)),
                (
                    "prompt",
                    json::s(body.get("prompt").and_then(|v| v.as_str()).unwrap_or("")),
                ),
                ("state", json::s("active")),
                ("time_created", json::n(json::now_ms())),
            ]);
            let mut data = state.store.data.lock().unwrap();
            data.automations.push(doc.clone());
            drop(data);
            state.store.save();
            Response::json_v(200, &json::o(vec![("data", doc)]))
        }
        "automation.list" => {
            let data = state.store.data.lock().unwrap();
            let mut list: Vec<J> = data.automations.clone();
            drop(data);
            // oldest first
            list.sort_by_key(|a| {
                a.get("time_created")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as i64
            });
            Response::json_v(200, &json::o(vec![("data", J::Arr(list))]))
        }
        "automation.get" => {
            let data = state.store.data.lock().unwrap();
            match data
                .automations
                .iter()
                .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(&id))
            {
                Some(a) => Response::json_v(200, &json::o(vec![("data", a.clone())])),
                None => automation_not_found(&id),
            }
        }
        "automation.pause" | "automation.resume" => {
            let new_state = if op == "automation.pause" {
                "paused"
            } else {
                "active"
            };
            let mut data = state.store.data.lock().unwrap();
            match data
                .automations
                .iter_mut()
                .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(&id))
            {
                Some(a) => {
                    a.set("state", json::s(new_state));
                    let updated = a.clone();
                    drop(data);
                    state.store.save();
                    Response::json_v(200, &json::o(vec![("data", updated)]))
                }
                None => automation_not_found(&id),
            }
        }
        "automation.delete" => {
            let mut data = state.store.data.lock().unwrap();
            let before = data.automations.len();
            data.automations
                .retain(|a| a.get("id").and_then(|v| v.as_str()) != Some(&id));
            let removed = data.automations.len() != before;
            drop(data);
            state.store.save();
            if !removed {
                return automation_not_found(&id);
            }
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}
