//! Glama — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/glama.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "glama",
    name: "Glama",
    kind: Kind::OpenAi,
    base: "https://glama.ai/api/gateway/openai/v1",
    env: &["GLAMA_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
