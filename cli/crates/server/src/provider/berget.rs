//! Berget AI — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/berget.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "berget",
    name: "Berget AI",
    kind: Kind::OpenAi,
    base: "https://api.berget.ai/v1",
    env: &["BERGET_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "moonshotai/Kimi-K3.1-Pro",
        "Kimi K3.1 Pro",
        327680.0,
        32768.0,
        &["text", "image"],
        true,
        true,
        Some(3.2967),
        Some(10.989),
        "2026-10-23",
    ),
    model!(
        "google/gemma-4-31B-it",
        "Gemma 4 31B Instruct",
        128000.0,
        8192.0,
        &["audio", "image", "text", "video"],
        true,
        true,
        Some(0.280375),
        Some(0.56075),
        "2026-04-02",
    ),
    model!(
        "zai-org/GLM-5.3-Flash",
        "GLM-5.3-Flash",
        1048576.0,
        16384.0,
        &["text", "image", "video"],
        true,
        true,
        Some(0.29),
        Some(0.58),
        "2026-08-26",
    ),
    model!(
        "mistralai/Mistral-Small-3.2-24B-Instruct-2506",
        "Mistral Small 3.2 24B Instruct 2506",
        32000.0,
        8192.0,
        &["text"],
        true,
        true,
        Some(0.33645),
        Some(0.33645),
        "2025-06-20",
    ),
];
