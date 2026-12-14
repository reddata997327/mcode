//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/agent.rs`.
//! `server.agent`: list/get the registered agents (built-in + configured).

#![allow(
    dead_code,
    unused_variables,
    unused_imports,
    non_upper_case_globals,
    non_snake_case
)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const AGENT_GROUP_TAG: &str = "server.agent";

/// The built-in agents (`Agent.Info`): roma, plan, general — the primary
/// mcode trio; `mode` distinguishes primary from subagent/all. The default
/// coding agent is named "roma" (server-side rename by request).
pub static BUILTIN_AGENTS: &[(&str, &str, &str)] = &[
    (
        "roma",
        "primary",
        "Execute coding tasks and use tools to modify the project",
    ),
    (
        "plan",
        "primary",
        "Explore and analyze the project without making changes",
    ),
    (
        "general",
        "subagent",
        "General-purpose subagent for research and delegated tasks",
    ),
];

/// Agent.Info wire shape: `{id, name, request, description, mode, hidden,
/// permissions, builtIn}` — the fields the TUI client requires.
fn agent_doc(id: &str, mode: &str, description: &str, built_in: bool) -> J {
    json::o(vec![
        ("id", json::s(id)),
        ("name", json::s(id)),
        ("description", json::s(description)),
        ("mode", json::s(mode)),
        ("hidden", json::b(false)),
        // ProviderRequest: settings/headers/body — all empty for the built-ins.
        (
            "request",
            json::o(vec![
                ("settings", json::o(vec![])),
                ("headers", json::o(vec![])),
                ("body", json::o(vec![])),
            ]),
        ),
        ("permissions", json::a(vec![])),
        ("builtIn", json::b(built_in)),
    ])
}

pub fn agent_exists(id: &str) -> bool {
    BUILTIN_AGENTS.iter().any(|(n, _, _)| *n == id) || id == "expand" || id == "review"
}

/// All registered agents, built-ins first, then config-declared ones.
pub fn agent_list(state: &Arc<AppState>) -> Vec<J> {
    let mut out: Vec<J> = BUILTIN_AGENTS
        .iter()
        .map(|(id, mode, desc)| agent_doc(id, mode, desc, true))
        .collect();
    let data = state.store.data.lock().unwrap();
    if let Some(configured) = data.config.get("agent").and_then(|v| v.as_arr()) {
        for a in configured {
            let id = a
                .get("id")
                .or_else(|| a.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !id.is_empty() && !BUILTIN_AGENTS.iter().any(|(n, _, _)| *n == id) {
                let mut doc = a.clone();
                doc.set("builtIn", J::Bool(false));
                if doc.get("mode").is_none() {
                    doc.set("mode", json::s("subagent"));
                }
                if doc.get("hidden").is_none() {
                    doc.set("hidden", json::b(false));
                }
                if doc.get("request").is_none() {
                    doc.set(
                        "request",
                        json::o(vec![
                            ("settings", json::o(vec![])),
                            ("headers", json::o(vec![])),
                            ("body", json::o(vec![])),
                        ]),
                    );
                }
                if doc.get("permissions").is_none() {
                    doc.set("permissions", json::a(vec![]));
                }
                out.push(doc);
            }
        }
    }
    out
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    // LocationMiddleware: the requested directory must exist
    if let Err(resp) = crate::location::resolve(&crate::location::request_ref(req)) {
        return resp;
    }
    match op {
        "agent.list" => {
            let agents = agent_list(state);
            crate::location::response(&crate::location::request_ref(req).directory, J::Arr(agents))
        }
        "agent.get" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "agentID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            match agent_list(state).into_iter().find(|a| {
                a.get("id").and_then(|v| v.as_str()) == Some(&id)
                    || a.get("name").and_then(|v| v.as_str()) == Some(&id)
            }) {
                Some(a) => {
                    crate::location::response(&crate::location::request_ref(req).directory, a)
                }
                None => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("AgentNotFoundError")),
                        ("message", json::s(format!("Agent not found: {}", id))),
                    ])),
                ),
            }
        }
        _ => Response::empty(404),
    }
}
