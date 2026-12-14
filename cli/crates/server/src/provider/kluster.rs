//! kluster.ai — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/kluster.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "kluster",
    name: "kluster.ai",
    kind: Kind::OpenAi,
    base: "https://api.kluster.ai/v1",
    env: &["KLUSTER_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "klusterai/Meta-Llama-3.3-70B-Instruct-Turbo",
    "klusterai/Meta-Llama-3.3-70B-Instruct-Turbo",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
