//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/voice.rs`.
//! `server.voice`: model listing (static inventory) + session creation
//! (the WebRTC/WebSocket realtime broker is typed 501/503 — no provider
//! credentials or SDP broker exist in the std-only mini server).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const VOICE_GROUP_TAG: &str = "server.experimental";

fn voice_model(id: &str, name: &str, engine: &str, provider: &str, default: bool) -> J {
    json::o(vec![
        ("model", json::s(id)),
        ("name", json::s(name)),
        ("engine", json::s(engine)),
        ("provider", json::s(provider)),
        (
            "transports",
            json::a(vec![json::s("webrtc"), json::s("websocket")]),
        ),
        ("available", json::b(false)),
        ("default", json::b(default)),
    ])
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "voice.models" => {
            let models = json::a(vec![voice_model(
                "gpt-4o-realtime",
                "GPT-4o Realtime",
                "realtime",
                "openai",
                true,
            )]);
            Response::json_v(
                200,
                &json::o(vec![(
                    "data",
                    json::o(vec![
                        ("models", models),
                        ("default", json::s("gpt-4o-realtime")),
                    ]),
                )]),
            )
        }
        "voice.session" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let model = body
                .get("model")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if model.is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "model is required",
                    Some("model"),
                );
            }
            // the realtime broker needs provider credentials + SDP: typed 503
            Response::json(
                503,
                json::to_string(&json::o(vec![
                    ("_tag", json::s("ServiceUnavailableError")),
                    (
                        "message",
                        json::s("voice realtime broker is not available in the mini server"),
                    ),
                    ("service", json::s("voice")),
                ])),
            )
        }
        _ => Response::empty(404),
    }
}
