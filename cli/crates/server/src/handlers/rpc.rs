//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/rpc.rs`.
//! `server.rpc`: plugin RPC bridge. Plugin RPC events flow over the event
//! feed (`rpc.*`); the call endpoint validates the shape and answers
//! typed RpcError / RpcInternalError.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const RPC_GROUP_TAG: &str = "server.rpc";

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "rpc.call" => {
            let rpc_id = params
                .iter()
                .find(|(k, _)| k == "rpcID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let method = params
                .iter()
                .find(|(k, _)| k == "method")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            if rpc_id.is_empty() || method.is_empty() {
                return Response::json(
                    400,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("RpcError")),
                        ("type", json::s("rpc.invalid_input")),
                        ("message", json::s("rpcID and method are required")),
                    ])),
                );
            }
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            // no plugin registry is loaded in the mini server: every call is
            // a typed RpcError (the handler surface exists, plugins don't)
            Response::json(
                400,
                json::to_string(&json::o(vec![
                    ("_tag", json::s("RpcError")),
                    ("type", json::s("rpc.not_found")),
                    (
                        "message",
                        json::s(format!("Unknown RPC handler: {}/{}", rpc_id, method)),
                    ),
                    ("input", body),
                ])),
            )
        }
        _ => Response::empty(404),
    }
}
