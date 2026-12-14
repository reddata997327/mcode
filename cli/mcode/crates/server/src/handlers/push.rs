//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/push.rs`.
//! `server.experimental` push: device registry + info (relay callbacks and
//! public keys are never returned; the relay itself is out of scope for the
//! mini server and devices are kept in the config document).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PUSH_GROUP_TAG: &str = "server.experimental";

fn device_not_found(id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("PushDeviceNotFoundError")),
            ("message", json::s(format!("Push device not found: {}", id))),
        ])),
    )
}

fn devices(state: &Arc<AppState>) -> Vec<J> {
    let data = state.store.data.lock().unwrap();
    data.config
        .get("push")
        .and_then(|p| p.get("devices"))
        .and_then(|d| d.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default()
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let device_id = params
        .iter()
        .find(|(k, _)| k == "deviceID")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    match op {
        "push.get" => {
            // never returns callback URLs / keys
            let list = devices(state);
            Response::json_v(
                200,
                &json::o(vec![("data", json::o(vec![("devices", J::Arr(list))]))]),
            )
        }
        "push.device.register" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            if body.as_obj().unwrap_or(&[]).is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "registration payload is required",
                    None,
                );
            }
            let doc = json::o(vec![
                ("id", json::s(&device_id)),
                (
                    "platform",
                    json::s(
                        body.get("platform")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown"),
                    ),
                ),
                ("state", json::s("registered")),
            ]);
            // copy-on-write: read the list first, then swap it in under one lock
            let mut list = devices(state);
            list.retain(|d| d.get("id").and_then(|v| v.as_str()) != Some(&device_id));
            list.push(doc.clone());
            let mut data = state.store.data.lock().unwrap();
            if !matches!(data.config.get("push"), Some(J::Obj(_))) {
                data.config.set("push", json::o(vec![]));
            }
            if let Some(push) = data.config.get_mut("push") {
                push.set("devices", J::Arr(list));
            }
            drop(data);
            state.store.save();
            Response::json_v(200, &json::o(vec![("data", doc)]))
        }
        "push.device.update" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let mut list = devices(state);
            match list
                .iter_mut()
                .find(|d| d.get("id").and_then(|v| v.as_str()) == Some(&device_id))
            {
                Some(d) => {
                    if let Some(name) = body.get("name") {
                        d.set("name", name.clone());
                    }
                    let updated = d.clone();
                    let mut data = state.store.data.lock().unwrap();
                    if let Some(push) = data.config.get_mut("push") {
                        push.set("devices", J::Arr(list));
                    }
                    drop(data);
                    state.store.save();
                    Response::json_v(200, &json::o(vec![("data", updated)]))
                }
                None => device_not_found(&device_id),
            }
        }
        "push.device.remove" => {
            let mut list = devices(state);
            let before = list.len();
            list.retain(|d| d.get("id").and_then(|v| v.as_str()) != Some(&device_id));
            if list.len() == before {
                return device_not_found(&device_id);
            }
            let mut data = state.store.data.lock().unwrap();
            if let Some(push) = data.config.get_mut("push") {
                push.set("devices", J::Arr(list));
            }
            drop(data);
            state.store.save();
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}
