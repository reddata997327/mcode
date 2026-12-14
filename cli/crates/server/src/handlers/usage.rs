//! Rust counterpart of the experimental usage group.
//! `experimental.usage.limits`: the usage-limits snapshot the TUI loads once
//! per connection (`useUsageLimits().load`). No budget is configured on the
//! mini server, so the answer carries `data: null`.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const USAGE_GROUP_TAG: &str = "server.experimental.usage";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    // LocationMiddleware gate
    let dir_ref = crate::location::request_ref(req);
    if let Err(resp) = crate::location::resolve(&dir_ref) {
        return resp;
    }
    match op {
        "experimental.usage.limits" => {
            // ExperimentalUsageLimitsOutput = {location, data: null}
            crate::location::response(&dir_ref.directory, crate::json::J::Null)
        }
        _ => Response::empty(404),
    }
}
