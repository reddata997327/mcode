//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/project.rs`.
//! `server.project`: project list/update (the mini server's project identity
//! is the location directory itself).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PROJECT_GROUP_TAG: &str = "server.project";

fn project_doc(directory: &str) -> J {
    let now = json::now_ms();
    json::o(vec![
        ("id", json::s(directory)),
        ("directory", json::s(directory)),
        // `Project.canonical` is required by the client decoder.
        ("canonical", json::s(directory)),
        (
            "name",
            json::s(
                &std::path::Path::new(directory)
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| directory.to_string()),
            ),
        ),
        ("archived", json::b(false)),
        ("time_created", json::n(now)),
        // `Project.time` (created/updated/active) + `Project.sandboxes` are
        // required by the client decoder.
        (
            "time",
            json::o(vec![
                ("created", json::n(now)),
                ("updated", json::n(now)),
                ("active", json::n(now)),
            ]),
        ),
        ("sandboxes", json::a(vec![])),
    ])
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "project.list" => {
            let archived_filter = req.query.get("archived").map(|v| v.as_str() == "true");
            let cwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let doc = project_doc(&cwd);
            let mut out = vec![doc];
            if let Some(arch) = archived_filter {
                out.retain(|p| {
                    p.get("archived").and_then(|v| v.as_bool()).unwrap_or(false) == arch
                });
            }
            Response::json_v(200, &J::Arr(out))
        }
        "project.update" => {
            let project_id = params
                .iter()
                .find(|(k, _)| k == "projectID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let cwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            if project_id != cwd {
                return Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("ProjectNotFoundError")),
                        (
                            "message",
                            json::s(format!("Project not found: {}", project_id)),
                        ),
                    ])),
                );
            }
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let mut doc = project_doc(&cwd);
            if let Some(name) = body.get("name").and_then(|v| v.as_str()) {
                doc.set("name", json::s(name));
            }
            if let Some(archived) = body.get("archived").and_then(|v| v.as_bool()) {
                doc.set("archived", J::Bool(archived));
            }
            Response::json_v(200, &doc)
        }
        _ => Response::empty(404),
    }
}
