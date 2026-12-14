//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/location.rs`.
//! `server.location`: get the resolved location + reload.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const LOCATION_GROUP_TAG: &str = "server.location";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "location.get" => {
            let dir_ref = crate::location::request_ref(req);
            if let Err(resp) = crate::location::resolve(&dir_ref) {
                return resp;
            }
            Response::json_v(200, &crate::location::location_public(&dir_ref.directory))
        }
        "location.reload" => {
            // rebuild the location services; emits location.shutdown
            state.publish(
                "location.shutdown",
                json::o(vec![("reason", json::s("reload"))]),
            );
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}
