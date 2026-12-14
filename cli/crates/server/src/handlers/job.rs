//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/job.rs`.
//! `server.experimental` jobs: list active/unconsumed jobs, cancel.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const JOB_GROUP_TAG: &str = "server.experimental";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "job.list" => {
            let jobs = state.jobs.lock().unwrap();
            let mut out: Vec<J> = Vec::new();
            for (id, doc) in jobs.iter() {
                let session_filter = req.query.get("sessionID").map(|s| s.as_str());
                if let Some(sid) = session_filter {
                    if doc.get("sessionID").and_then(|v| v.as_str()) != Some(sid) {
                        continue;
                    }
                }
                if let Some(kind) = req.query.get("kind") {
                    if doc.get("kind").and_then(|v| v.as_str()) != Some(kind) {
                        continue;
                    }
                }
                if let Some(status) = req.query.get("status") {
                    if doc.get("status").and_then(|v| v.as_str()) != Some(status) {
                        continue;
                    }
                }
                let mut d = doc.clone();
                d.set("id", json::s(id));
                out.push(d);
            }
            drop(jobs);
            Response::json_v(200, &json::o(vec![("data", J::Arr(out))]))
        }
        "job.cancel" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "id")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let mut jobs = state.jobs.lock().unwrap();
            match jobs.get_mut(&id) {
                Some(doc) => {
                    let status = doc
                        .get("status")
                        .and_then(|v| v.as_str())
                        .unwrap_or("running");
                    if status == "running" {
                        doc.set("status", json::s("cancelled"));
                    }
                    drop(jobs);
                    Response::empty(204)
                }
                None => Response::empty(204),
            }
        }
        _ => Response::empty(404),
    }
}
