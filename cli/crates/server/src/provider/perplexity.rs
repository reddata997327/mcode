//! Perplexity — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/perplexity.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "perplexity",
    name: "Perplexity",
    kind: Kind::OpenAi,
    base: "https://api.perplexity.ai",
    env: &["PERPLEXITY_API_KEY"],
    models_path: None,
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "sonar-deep-research",
        "Perplexity Sonar Deep Research",
        128000.0,
        32768.0,
        &["text"],
        false,
        true,
        Some(2.0),
        Some(8.0),
        "2025-02-01",
    ),
    model!(
        "sonar-reasoning-pro",
        "Sonar Reasoning Pro",
        128000.0,
        4096.0,
        &["text", "image"],
        false,
        true,
        Some(2.0),
        Some(8.0),
        "2024-01-01",
    ),
    model!(
        "sonar-pro",
        "Sonar Pro",
        200000.0,
        8192.0,
        &["text", "image"],
        false,
        false,
        Some(3.0),
        Some(15.0),
        "2025-01-21",
    ),
    model!(
        "sonar",
        "Sonar",
        128000.0,
        4096.0,
        &["text"],
        false,
        false,
        Some(1.0),
        Some(1.0),
        "2025-01-21",
    ),
    model!(
        "sonar-reasoning",
        "sonar-reasoning",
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
