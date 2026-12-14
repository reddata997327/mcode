//! SambaNova — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/sambanova.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "sambanova",
    name: "SambaNova",
    kind: Kind::OpenAi,
    base: "https://api.sambanova.ai/v1",
    env: &["SAMBANOVA_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "gpt-oss-120b",
        "GPT OSS 120B",
        131072.0,
        131072.0,
        &["text"],
        true,
        true,
        Some(0.22),
        Some(0.59),
        "2025-08-05",
    ),
    model!(
        "GLM-5.3",
        "GLM-5.3",
        1048576.0,
        1048576.0,
        &["text"],
        true,
        true,
        Some(2.8),
        Some(8.8),
        "2026-08-14",
    ),
    model!(
        "MiniMax-M3.1-Flash",
        "MiniMax-M3.1-Flash",
        1048576.0,
        1048576.0,
        &["text", "image"],
        true,
        true,
        Some(0.3),
        Some(1.2),
        "2026-10-19",
    ),
    model!(
        "gemma-4-31B-it",
        "Gemma 4 31B IT",
        131072.0,
        131072.0,
        &["text", "image", "video"],
        true,
        true,
        Some(0.38),
        Some(1.15),
        "2026-04-02",
    ),
    model!(
        "Meta-Llama-3.3-70B-Instruct",
        "Meta-Llama-3.3-70B-Instruct",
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
