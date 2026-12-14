//! Xiaomi MiMo — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/xiaomi.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "xiaomi",
    name: "Xiaomi MiMo",
    kind: Kind::OpenAi,
    base: "https://api.xiaomimimo.com/v1",
    env: &["XIAOMI_API_KEY", "MIMO_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "mimo-v2.6-pro",
        "MiMo-V2.6-Pro",
        1048576.0,
        131072.0,
        &["text", "image", "audio", "video"],
        true,
        true,
        Some(0.435),
        Some(0.87),
        "2026-09-22",
    ),
    model!(
        "mimo-v2.6-pro-ultraspeed",
        "MiMo-V2.6-Pro-UltraSpeed",
        1048576.0,
        131072.0,
        &["text", "image", "audio", "video"],
        true,
        true,
        Some(4.35),
        Some(8.7),
        "2026-09-22",
    ),
    model!(
        "mimo-v2.6-flash",
        "MiMo-V2.6-Flash",
        1048576.0,
        131072.0,
        &["text", "image", "audio", "video"],
        true,
        true,
        Some(0.14),
        Some(0.28),
        "2026-09-22",
    ),
];
