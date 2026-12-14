//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/provider.rs`.
//! `server.provider`: list/get active providers — hosted providers with a key,
//! plus local OpenAI-compatible backends discovered by probing.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const PROVIDER_GROUP_TAG: &str = "server.provider";

/// Provider.Info wire shape — the TUI client requires `name`, `activation`
/// and `package`; `models`/`connected`/`endpoint` are mini-server extras the
/// client's decoder ignores.
fn provider_doc(id: &str, name: &str, models: Vec<J>, connected: bool, endpoint: &str) -> J {
    json::o(vec![
        ("id", json::s(id)),
        ("name", json::s(name)),
        ("activation", json::s("auto")),
        ("package", json::s("")),
        ("models", J::Arr(models)),
        ("connected", json::b(connected)),
        ("endpoint", json::s(endpoint)),
    ])
}

pub fn provider_list(state: &Arc<AppState>) -> Vec<J> {
    let mut out = Vec::new();
    // the hosted providers with a key: their live models, or the fallback list and why
    for (spec, listing) in crate::provider::listings() {
        let models = listing
            .models
            .iter()
            .map(|m| model_entry(&m.id, &m.name))
            .collect();
        let mut doc = provider_doc(spec.id, spec.name, models, true, spec.base);
        if let (J::Obj(pairs), Some(error)) = (&mut doc, &listing.error) {
            pairs.push(("error".to_string(), json::s(error)));
        }
        out.push(doc);
    }
    // probe local OpenAI-compatible targets
    for target in crate::fetch::probe_local_targets() {
        let connected = crate::fetch::is_reachable(&target);
        let mut models = vec![model_entry("default", "Default model")];
        if connected {
            if let Ok(resp) =
                crate::fetch::get(&target, "/models", std::time::Duration::from_secs(2))
            {
                if let Ok(v) = json::parse(&resp.body) {
                    if let Some(arr) = v.get("data").and_then(|d| d.as_arr()) {
                        for m in arr.iter().take(20) {
                            if let Some(id) = m.get("id").and_then(|x| x.as_str()) {
                                models.push(model_entry(id, id));
                            }
                        }
                    }
                }
            }
        }
        let label = match target.port {
            11434 => "Ollama",
            1234 => "LM Studio",
            8000 => "vLLM",
            _ => "OpenAI-compatible",
        };
        out.push(provider_doc(
            &format!("local-{}", target.port),
            label,
            models,
            connected,
            &format!("http://{}:{}{}", target.host, target.port, target.base_path),
        ));
    }
    out
}

fn model_entry(id: &str, name: &str) -> J {
    json::o(vec![("id", json::s(id)), ("name", json::s(name))])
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
        "provider.list" => {
            crate::location::response(&dir_ref.directory, J::Arr(provider_list(state)))
        }
        "provider.get" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "providerID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            match provider_list(state)
                .into_iter()
                .find(|p| p.get("id").and_then(|v| v.as_str()) == Some(&id))
            {
                Some(p) => crate::location::response(&dir_ref.directory, p),
                // a hosted provider that is known but not connected
                None if crate::provider::find(&id).is_some() => {
                    let spec = crate::provider::find(&id).unwrap();
                    crate::location::response(
                        &dir_ref.directory,
                        provider_doc(spec.id, spec.name, vec![], false, spec.base),
                    )
                }
                None => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("ProviderNotFoundError")),
                        ("message", json::s(format!("Provider not found: {}", id))),
                    ])),
                ),
            }
        }
        _ => Response::empty(404),
    }
}
