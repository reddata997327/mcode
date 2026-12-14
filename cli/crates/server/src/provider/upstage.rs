//! Upstage — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/upstage.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "upstage",
    name: "Upstage",
    kind: Kind::OpenAi,
    base: "https://api.upstage.ai/v1",
    env: &["UPSTAGE_API_KEY"],
    models_path: None,
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "solar-pro4",
        "Solar Pro 4",
        524288.0,
        131072.0,
        &["text"],
        true,
        true,
        Some(0.3),
        Some(1.2),
        "2026-08-06",
    ),
    model!(
        "solar-mini4",
        "Solar Mini 4",
        524288.0,
        131072.0,
        &["text"],
        true,
        true,
        Some(0.1),
        Some(0.4),
        "2026-09-22",
    ),
    model!(
        "solar-pro2",
        "solar-pro2",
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
