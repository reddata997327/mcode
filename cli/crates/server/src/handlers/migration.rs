//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/migration.rs`.
//! `server.migration`: v1 migration status (the mini server starts clean,
//! so the status is completed).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const MIGRATION_GROUP_TAG: &str = "server.migration";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "migration.v1.status" => {
            Response::json_v(200, &json::o(vec![("status", json::s("completed"))]))
        }
        _ => Response::empty(404),
    }
}
