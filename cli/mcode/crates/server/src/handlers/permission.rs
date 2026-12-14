//! Rust counterpart of the permission group.
//! `session.permission.list` / `permission.request.list` /
//! `permission.saved.list` — the mini server runs without a permission
//! broker, so every list answers empty.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PERMISSION_GROUP_TAG: &str = "server.permission";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        // Reply::Data: {data: Vec<PermissionRequest>}
        "session.permission.list" => {
            Response::json_v(200, &json::o(vec![("data", J::Arr(vec![]))]))
        }
        // Reply::Json: a bare array
        "permission.request.list" => Response::json_v(200, &J::Arr(vec![])),
        // Reply::Data: {data: Vec<PermissionSavedInfo>}
        "permission.saved.list" => Response::json_v(200, &json::o(vec![("data", J::Arr(vec![]))])),
        _ => Response::empty(404),
    }
}
