//! Baidu Qianfan — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/qianfan.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "qianfan",
    name: "Baidu Qianfan",
    kind: Kind::OpenAi,
    base: "https://qianfan.baidubce.com/v2",
    env: &["QIANFAN_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "ernie-4.5-turbo-128k",
    "ernie-4.5-turbo-128k",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
