//! 01.AI (Yi) — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/yi.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "yi",
    name: "01.AI (Yi)",
    kind: Kind::OpenAi,
    base: "https://api.lingyiwanwu.com/v1",
    env: &["YI_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "yi-lightning",
    "yi-lightning",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
