//! Mistral Codestral — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/codestral.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "codestral",
    name: "Mistral Codestral",
    kind: Kind::OpenAi,
    base: "https://codestral.mistral.ai/v1",
    env: &["CODESTRAL_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "codestral-latest",
    "codestral-latest",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
