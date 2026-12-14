//! AI21 Labs — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/ai21.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "ai21",
    name: "AI21 Labs",
    kind: Kind::OpenAi,
    base: "https://api.ai21.com/studio/v1",
    env: &["AI21_API_KEY"],
    models_path: None,
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "jamba-large",
        "jamba-large",
        131072.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        ""
    ),
    model!(
        "jamba-mini",
        "jamba-mini",
        131072.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        ""
    ),
];
