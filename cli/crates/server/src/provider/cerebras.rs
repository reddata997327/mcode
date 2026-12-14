//! Cerebras — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/cerebras.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "cerebras",
    name: "Cerebras",
    kind: Kind::OpenAi,
    base: "https://api.cerebras.ai/v1",
    env: &["CEREBRAS_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "qwen-3.8-27b",
        "Qwen3.8 27B",
        131072.0,
        40960.0,
        &["text", "image"],
        true,
        true,
        Some(0.99),
        Some(1.49),
        "2026-08-14",
    ),
    model!(
        "gpt-oss-120b",
        "GPT OSS 120B",
        131072.0,
        40960.0,
        &["text"],
        true,
        true,
        Some(0.35),
        Some(0.75),
        "2025-08-05",
    ),
    model!(
        "llama-3.3-70b",
        "llama-3.3-70b",
        131072.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        "",
    ),
    model!(
        "qwen-3-32b",
        "qwen-3-32b",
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
