//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/websearch.rs`.
//! `server.websearch`: provider inventory + query (queries require a
//! configured provider; typed provider-not-found/disabled errors preserved).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const WEBSEARCH_GROUP_TAG: &str = "server.websearch";

fn providers(state: &Arc<AppState>) -> Vec<J> {
    let data = state.store.data.lock().unwrap();
    data.config
        .get("websearch")
        .and_then(|w| w.get("providers"))
        .and_then(|v| v.as_arr())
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
    let dir_ref = crate::location::request_ref(req);
    if let Err(resp) = crate::location::resolve(&dir_ref) {
        return resp;
    }
    match op {
        "websearch.providers" => {
            crate::location::response(&dir_ref.directory, J::Arr(providers(state)))
        }
        "websearch.query" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let disabled = {
                let data = state.store.data.lock().unwrap();
                data.config
                    .get("websearch")
                    .and_then(|w| w.get("disabled"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
            };
            if disabled {
                return Response::json(
                    400,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("InvalidRequestError")),
                        ("message", json::s("websearch is disabled")),
                        ("kind", json::s("websearch_disabled")),
                    ])),
                );
            }
            let provider_id = body
                .get("providerID")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if provider_id.is_empty() {
                return Response::json(
                    400,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("InvalidRequestError")),
                        ("message", json::s("A websearch provider is required")),
                        ("kind", json::s("websearch_provider_required")),
                        ("field", json::s("providerID")),
                    ])),
                );
            }
            if !providers(state)
                .iter()
                .any(|p| p.get("id").and_then(|v| v.as_str()) == Some(&provider_id))
            {
                return Response::json(
                    400,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("InvalidRequestError")),
                        (
                            "message",
                            json::s(format!("Websearch provider not found: {}", provider_id)),
                        ),
                        ("kind", json::s("websearch_provider_not_found")),
                        ("field", json::s("providerID")),
                    ])),
                );
            }
            // no live search backend in the mini server: typed 503
            Response::json(
                503,
                json::to_string(&json::o(vec![
                    ("_tag", json::s("ServiceUnavailableError")),
                    (
                        "message",
                        json::s("websearch backend is not available in the mini server"),
                    ),
                    ("service", json::s("websearch")),
                ])),
            )
        }
        _ => Response::empty(404),
    }
}
