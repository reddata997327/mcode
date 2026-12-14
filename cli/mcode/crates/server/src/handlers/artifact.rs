//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/artifact.rs`.
//! `server.experimental` artifacts: providers/list/create/get/update/remove/
//! view, gated by the `experimental.artifacts` flag.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const ARTIFACT_GROUP_TAG: &str = "server.experimental";

fn forbidden() -> Response {
    Response::json(
        403,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ForbiddenError")),
            ("message", json::s("Artifacts are not enabled")),
        ])),
    )
}

fn artifacts_enabled(state: &Arc<AppState>) -> bool {
    let data = state.store.data.lock().unwrap();
    let on = data
        .config
        .get("flags")
        .and_then(|f| f.get("experimental.artifacts"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    drop(data);
    on
}

fn artifact_not_found(id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ArtifactNotFoundError")),
            ("message", json::s(format!("Artifact not found: {}", id))),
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
    if !artifacts_enabled(state) {
        return forbidden();
    }
    let id = params
        .iter()
        .find(|(k, _)| k == "artifactID")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    match op {
        "artifacts.providers" => {
            // the mini server serves one provider: the local filesystem
            let providers = json::a(vec![json::o(vec![
                ("id", json::s("local")),
                ("name", json::s("Local")),
                ("default", json::b(true)),
            ])]);
            crate::location::response(&crate::location::request_ref(req).directory, providers)
        }
        "artifacts.list" => {
            let data = state.store.data.lock().unwrap();
            let mut artifacts: Vec<J> = data.artifacts.clone();
            if let Some(sid) = req.query.get("sessionID") {
                artifacts.retain(|a| a.get("sessionID").and_then(|v| v.as_str()) == Some(sid));
            }
            if let Some(provider) = req.query.get("provider") {
                artifacts.retain(|a| a.get("provider").and_then(|v| v.as_str()) == Some(provider));
            }
            drop(data);
            // newest update first
            artifacts.sort_by_key(|a| {
                -(a.get("time_updated")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0) as i64)
            });
            Response::json_v(200, &J::Arr(artifacts))
        }
        "artifacts.create" => {
            let body = match req.body_json() {
                Some(b) => b,
                None => {
                    return crate::middleware::schema_error::invalid_request(
                        "Invalid JSON body",
                        None,
                    )
                }
            };
            let session_id = body
                .get("sessionID")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if session_id.is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "sessionID is required",
                    Some("sessionID"),
                );
            }
            let id = format!("art_{}", crate::request_tracing::random_hex(12));
            let now = json::now_ms();
            let doc = json::o(vec![
                ("id", json::s(&id)),
                ("sessionID", json::s(&session_id)),
                (
                    "provider",
                    json::s(
                        body.get("provider")
                            .and_then(|v| v.as_str())
                            .unwrap_or("local"),
                    ),
                ),
                (
                    "title",
                    json::s(
                        body.get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Untitled"),
                    ),
                ),
                (
                    "content",
                    json::s(body.get("content").and_then(|v| v.as_str()).unwrap_or("")),
                ),
                ("time_created", json::n(now)),
                ("time_updated", json::n(now)),
            ]);
            let mut data = state.store.data.lock().unwrap();
            data.artifacts.push(doc.clone());
            drop(data);
            state.store.save();
            Response::json_v(200, &doc)
        }
        "artifacts.get" | "artifacts.view" => {
            let data = state.store.data.lock().unwrap();
            match data
                .artifacts
                .iter()
                .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(&id))
            {
                Some(a) => Response::json_v(200, &a.clone()),
                None => artifact_not_found(&id),
            }
        }
        "artifacts.update" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let mut data = state.store.data.lock().unwrap();
            let artifact = match data
                .artifacts
                .iter_mut()
                .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(&id))
            {
                Some(a) => a,
                None => {
                    drop(data);
                    return artifact_not_found(&id);
                }
            };
            if let Some(title) = body.get("title") {
                artifact.set("title", title.clone());
            }
            if let Some(content) = body.get("content") {
                artifact.set("content", content.clone());
            }
            artifact.set("time_updated", json::n(json::now_ms()));
            let updated = artifact.clone();
            drop(data);
            state.store.save();
            Response::json_v(200, &updated)
        }
        "artifacts.remove" => {
            let mut data = state.store.data.lock().unwrap();
            let before = data.artifacts.len();
            data.artifacts
                .retain(|a| a.get("id").and_then(|v| v.as_str()) != Some(&id));
            let removed = data.artifacts.len() != before;
            drop(data);
            state.store.save();
            if !removed {
                return artifact_not_found(&id);
            }
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}
