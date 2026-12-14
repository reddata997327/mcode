//! Featherless AI — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/featherless.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "featherless",
    name: "Featherless AI",
    kind: Kind::OpenAi,
    base: "https://api.featherless.ai/v1",
    env: &["FEATHERLESS_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "meta-llama/Meta-Llama-3.1-8B-Instruct",
    "meta-llama/Meta-Llama-3.1-8B-Instruct",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
