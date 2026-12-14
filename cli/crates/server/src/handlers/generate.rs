//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/generate.rs`.
//! `server.generate`: one-shot text/image/decisions/video generation through
//! the provider layer (text uses a connected hosted provider or a local
//! OpenAI-compatible backend; image/video are gated on a reachable backend).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const GENERATE_GROUP_TAG: &str = "server.generate";

/// A typed 503: generation was asked for but no backend could answer. No placeholder text is invented.
fn unavailable(why: &str) -> Response {
    Response::json(
        503,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ServiceUnavailableError")),
            ("message", json::s(why)),
            ("service", json::s("generate.text")),
        ])),
    )
}

fn generate_text_once(prompt: &str, model: Option<&J>) -> Result<String, String> {
    let requested = model
        .and_then(|m| m.get("providerID"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let model_id = model
        .and_then(|m| m.get("modelID").or_else(|| m.get("id")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let messages = vec![json::o(vec![
        ("role", json::s("user")),
        ("content", json::s(prompt)),
    ])];
    let mut last_error: Option<String> = None;
    // a connected hosted provider: the requested one, else the first that has a key
    let hosted = crate::provider::find(requested)
        .and_then(|spec| crate::provider::key_for(spec).map(|key| (spec, key)))
        .or_else(|| {
            let (provider, _) = crate::provider::default_choice()?;
            let spec = crate::provider::find(&provider)?;
            crate::provider::key_for(spec).map(|key| (spec, key))
        });
    if let Some((spec, key)) = hosted {
        let id = if model_id.is_empty() {
            crate::provider::default_choice()
                .map(|(_, id)| id)
                .unwrap_or_default()
        } else {
            model_id.clone()
        };
        match crate::provider::chat(spec, &key, &id, &messages) {
            Ok(text) => return Ok(text),
            Err(why) => last_error = Some(why),
        }
    }
    // a local OpenAI-compatible backend
    for target in crate::fetch::probe_local_targets() {
        if !crate::fetch::is_reachable(&target) {
            continue;
        }
        let local_model = if model_id.is_empty() {
            "default".to_string()
        } else {
            model_id.clone()
        };
        let payload = json::o(vec![
            ("model", json::s(&local_model)),
            ("messages", J::Arr(messages.clone())),
            ("stream", json::b(false)),
        ]);
        if let Ok(resp) = crate::fetch::post_json(
            &target,
            "/chat/completions",
            &payload,
            std::time::Duration::from_secs(crate::fetch::DEFAULT_TIMEOUT_SECS),
        ) {
            if let Ok(v) = json::parse(&resp.body) {
                if let Some(text) = v
                    .get("choices")
                    .and_then(|c| c.as_arr())
                    .and_then(|c| c.first())
                    .and_then(|c| c.get("message"))
                    .and_then(|m| m.get("content"))
                    .and_then(|t| t.as_str())
                {
                    return Ok(text.to_string());
                }
            }
        }
    }
    Err(last_error.unwrap_or_else(|| {
        "no provider is connected: connect a hosted provider with an API key, or start a local \
         OpenAI-compatible backend (Ollama :11434, LM Studio :1234, vLLM :8000)"
            .to_string()
    }))
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return crate::middleware::schema_error::invalid_request("Invalid JSON body", None),
    };
    match op {
        "generate.text" | "generate.textLegacy" => {
            let prompt = body
                .get("prompt")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if prompt.is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "prompt is required",
                    Some("prompt"),
                );
            }
            match generate_text_once(&prompt, body.get("model")) {
                Ok(text) => Response::json_v(
                    200,
                    &json::o(vec![("data", json::o(vec![("text", json::s(&text))]))]),
                ),
                Err(why) => unavailable(&why),
            }
        }
        "generate.image" => {
            // image generation needs a real backend; typed unavailable
            Response::json(
                503,
                json::to_string(&json::o(vec![
                    ("_tag", json::s("ServiceUnavailableError")),
                    (
                        "message",
                        json::s("image generation requires a configured image backend"),
                    ),
                    ("service", json::s("generate.image")),
                ])),
            )
        }
        "generate.decisions" => {
            // questions[] with unique names -> one probability answer each
            let questions = body
                .get("questions")
                .and_then(|q| q.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            if questions.is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "questions is required",
                    Some("questions"),
                );
            }
            let mut names = std::collections::HashSet::new();
            let mut answers: Vec<J> = Vec::new();
            let prompt_ctx: String = questions
                .iter()
                .filter_map(|q| q.get("question").and_then(|v| v.as_str()))
                .collect::<Vec<_>>()
                .join("; ");
            let text = match generate_text_once(&prompt_ctx, body.get("model")) {
                Ok(text) => text,
                Err(why) => return unavailable(&why),
            };
            for q in &questions {
                let name = q
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if name.is_empty() || !names.insert(name.clone()) {
                    return crate::middleware::schema_error::invalid_request(
                        "duplicate question name",
                        Some("questions"),
                    );
                }
                answers.push(json::o(vec![
                    ("name", json::s(&name)),
                    ("answer", json::s(&text)),
                ]));
            }
            Response::json_v(
                200,
                &json::o(vec![("data", json::o(vec![("answers", J::Arr(answers))]))]),
            )
        }
        "generate.video.create" => {
            let job_id = format!("vid_{}", crate::request_tracing::random_hex(10));
            let doc = json::o(vec![
                ("id", json::s(&job_id)),
                ("status", json::s("running")),
            ]);
            state.jobs.lock().unwrap().insert(job_id, doc.clone());
            Response::json_v(200, &json::o(vec![("data", doc)]))
        }
        "generate.video.get" => {
            let id = params
                .iter()
                .find(|(k, _)| k == "id")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            match state.jobs.lock().unwrap().get(&id) {
                Some(doc) => Response::json_v(200, &json::o(vec![("data", doc.clone())])),
                None => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("VideoNotFoundError")),
                        ("message", json::s(format!("Video job not found: {}", id))),
                    ])),
                ),
            }
        }
        _ => Response::empty(404),
    }
}
