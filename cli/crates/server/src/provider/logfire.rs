//! Pydantic Logfire AI Gateway — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/logfire.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "logfire",
    name: "Pydantic Logfire AI Gateway",
    kind: Kind::OpenAi,
    base: "https://gateway-us.pydantic.dev/proxy/openai",
    env: &["LOGFIRE_GATEWAY_API_KEY", "PYDANTIC_AI_GATEWAY_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "gpt-5.2",
    "gpt-5.2",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    ""
)];
