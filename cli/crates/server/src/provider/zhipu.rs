//! Zhipu BigModel (CN) — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/zhipu.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "zhipu",
    name: "Zhipu BigModel (CN)",
    kind: Kind::OpenAi,
    base: "https://open.bigmodel.cn/api/paas/v4",
    env: &["BIGMODEL_API_KEY", "ZHIPU_CN_API_KEY"],
    models_path: None,
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "glm-4.6",
        "glm-4.6",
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
        "glm-4.5",
        "glm-4.5",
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
