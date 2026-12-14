//! Tencent Hunyuan — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/hunyuan.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "hunyuan",
    name: "Tencent Hunyuan",
    kind: Kind::OpenAi,
    base: "https://api.hunyuan.cloud.tencent.com/v1",
    env: &["HUNYUAN_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "hunyuan-turbos-latest",
    "hunyuan-turbos-latest",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
