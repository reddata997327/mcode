//! Z.AI Coding Plan — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/zai-coding.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "zai-coding",
    name: "Z.AI Coding Plan",
    kind: Kind::OpenAi,
    base: "https://api.z.ai/api/coding/paas/v4",
    env: &["ZAI_API_KEY"],
    models_path: None,
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "glm-4.6",
        "glm-4.6",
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
        "glm-4.5",
        "glm-4.5",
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
