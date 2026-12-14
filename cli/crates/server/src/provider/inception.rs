//! Inception Labs — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/inception.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "inception",
    name: "Inception Labs",
    kind: Kind::OpenAi,
    base: "https://api.inceptionlabs.ai/v1",
    env: &["INCEPTION_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "mercury-3",
        "Mercury 3",
        1000000.0,
        131072.0,
        &["text"],
        true,
        true,
        Some(0.1),
        Some(0.35),
        "2026-10-16",
    ),
    model!(
        "mercury-2.5",
        "Mercury 2.5",
        260000.0,
        65536.0,
        &["text"],
        true,
        true,
        Some(0.2),
        Some(0.75),
        "2026-09-08",
    ),
    model!(
        "mercury-2",
        "Mercury 2",
        128000.0,
        50000.0,
        &["text"],
        true,
        true,
        Some(0.25),
        Some(0.75),
        "2026-02-24",
    ),
    model!(
        "mercury-edit-2",
        "Mercury Edit 2",
        32000.0,
        8192.0,
        &["text"],
        false,
        false,
        Some(0.25),
        Some(0.75),
        "2026-03-30",
    ),
    model!(
        "mercury",
        "mercury",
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
        "mercury-coder",
        "mercury-coder",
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
