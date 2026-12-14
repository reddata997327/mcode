//! Reka — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/reka.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "reka",
    name: "Reka",
    kind: Kind::OpenAi,
    base: "https://api.reka.ai/v1",
    env: &["REKA_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "reka-flash",
    "reka-flash",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    ""
)];
