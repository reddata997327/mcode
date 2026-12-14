//! Inference.net — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/inference-net.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "inference-net",
    name: "Inference.net",
    kind: Kind::OpenAi,
    base: "https://api.inference.net/v1",
    env: &["INFERENCE_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
