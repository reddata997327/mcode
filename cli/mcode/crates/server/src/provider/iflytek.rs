//! iFlytek Spark — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/iflytek.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "iflytek",
    name: "iFlytek Spark",
    kind: Kind::OpenAi,
    base: "https://spark-api-open.xf-yun.com/v1",
    env: &["SPARK_API_PASSWORD"],
    models_path: None,
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "generalv3.5",
        "generalv3.5",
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
        "4.0Ultra",
        "4.0Ultra",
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
