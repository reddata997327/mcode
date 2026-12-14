//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/model.rs`.
//! `server.model`: model list snapshot + default model selection.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const MODEL_GROUP_TAG: &str = "server.model";

/// Model.Info wire shape — the full protocol document the TUI client parses:
/// `{id, modelID, providerID, name, type, capabilities, variants, time, cost,
/// status, enabled, limit}`.
fn model_doc(provider: &str, model: &crate::provider::ModelInfo, mtype: &str) -> J {
    let inputs: Vec<J> = model
        .input
        .iter()
        .map(|modality| json::s(modality))
        .collect();
    json::o(vec![
        ("id", json::s(&model.id)),
        ("modelID", json::s(&model.id)),
        ("providerID", json::s(provider)),
        ("name", json::s(&model.name)),
        ("type", json::s(mtype)),
        (
            "capabilities",
            json::o(vec![
                ("tools", json::b(model.tools)),
                ("input", json::a(inputs)),
                ("output", json::a(vec![json::s("text")])),
                ("temperature", json::b(true)),
                ("reasoning", json::b(model.reasoning)),
            ]),
        ),
        ("variants", json::a(vec![])),
        ("time", json::o(vec![("released", json::n(0.0))])),
        ("cost", json::a(vec![])),
        ("status", json::s("active")),
        ("enabled", json::b(true)),
        (
            "limit",
            json::o(vec![
                ("context", json::n(model.context)),
                ("output", json::n(model.output)),
            ]),
        ),
        ("release_date", json::s(&model.released)),
    ])
}

pub fn model_list(state: &Arc<AppState>) -> Vec<J> {
    let mut out = Vec::new();
    for (spec, listing) in crate::provider::listings() {
        for m in &listing.models {
            out.push(model_doc(spec.id, m, "chat"));
        }
    }
    for target in crate::fetch::probe_local_targets() {
        let provider = format!("local-{}", target.port);
        let connected = crate::fetch::is_reachable(&target);
        if connected {
            if let Ok(resp) =
                crate::fetch::get(&target, "/models", std::time::Duration::from_secs(2))
            {
                if let Ok(v) = json::parse(&resp.body) {
                    if let Some(arr) = v.get("data").and_then(|d| d.as_arr()) {
                        for m in arr.iter().take(30) {
                            if let Some(id) = m.get("id").and_then(|x| x.as_str()) {
                                out.push(model_doc(
                                    &provider,
                                    &crate::provider::ModelInfo::unknown(id, id),
                                    "chat",
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// The default model: the configured default, else the first model of the first provider that has a key.
/// `null` when nothing is configured and no provider is connected — there is no placeholder model.
pub fn default_model(state: &Arc<AppState>) -> J {
    let found: Option<(String, String)> = {
        let data = state.store.data.lock().unwrap();
        data.config.get("model").and_then(|m| {
            let provider = m.get("providerID").and_then(|v| v.as_str()).unwrap_or("");
            // the config document uses `model` (client convention) or `modelID` (server convention)
            let id = m
                .get("modelID")
                .and_then(|v| v.as_str())
                .or_else(|| m.get("model").and_then(|v| v.as_str()))
                .unwrap_or("");
            // a stored `synthetic/default` (from older builds) is not a model: resolve it like "nothing chosen"
            if provider.is_empty() || provider == "synthetic" || id.is_empty() {
                return None;
            }
            Some((provider.to_string(), id.to_string()))
        })
    };
    match found.or_else(crate::provider::default_choice) {
        Some((provider, id)) => model_doc(
            &provider,
            &crate::provider::model_info(&provider, &id),
            "chat",
        ),
        None => J::Null,
    }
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
    let types: Vec<String> = req
        .query
        .get("types")
        .map(|t| {
            t.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_else(|| vec!["chat".to_string()]);
    match op {
        "model.list" => {
            let models: Vec<J> = model_list(state)
                .into_iter()
                .filter(|m| {
                    types
                        .iter()
                        .any(|t| m.get("type").and_then(|v| v.as_str()) == Some(t))
                })
                .collect();
            crate::location::response(&dir_ref.directory, J::Arr(models))
        }
        "model.default" => crate::location::response(&dir_ref.directory, default_model(state)),
        _ => Response::empty(404),
    }
}
