//! Nous Research — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/nous.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "nous",
    name: "Nous Research",
    kind: Kind::OpenAi,
    base: "https://inference-api.nousresearch.com/v1",
    env: &["NOUS_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "Hermes-4-405B",
    "Hermes-4-405B",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
