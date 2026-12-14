//! Hyperbolic — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/hyperbolic.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "hyperbolic",
    name: "Hyperbolic",
    kind: Kind::OpenAi,
    base: "https://api.hyperbolic.xyz/v1",
    env: &["HYPERBOLIC_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "meta-llama/Llama-3.3-70B-Instruct",
    "meta-llama/Llama-3.3-70B-Instruct",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
