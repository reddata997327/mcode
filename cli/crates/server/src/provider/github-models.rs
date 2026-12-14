//! GitHub Models — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/github-models.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "github-models",
    name: "GitHub Models",
    kind: Kind::OpenAi,
    base: "https://models.github.ai/inference",
    env: &["GITHUB_TOKEN"],
    models_path: None,
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "openai/gpt-4.1",
        "openai/gpt-4.1",
        1047576.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        "",
    ),
    model!(
        "meta/llama-3.3-70b-instruct",
        "meta/llama-3.3-70b-instruct",
        131072.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        "",
    ),
];
