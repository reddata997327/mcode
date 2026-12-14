//! Logfare — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/logfare.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "logfare",
    name: "Logfare",
    kind: Kind::OpenAi,
    base: "https://logfare.ai/v1",
    env: &["LOGFARE_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "logfare/auto",
        "logfare/auto",
        131072.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        "",
    ),
    model!(
        "minimax-m3.1-flash",
        "minimax-m3.1-flash",
        1000000.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        "",
    ),
    model!(
        "deepseek-v4.1-flash",
        "deepseek-v4.1-flash",
        131072.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        "",
    ),
    model!(
        "deepseek-v3.2",
        "deepseek-v3.2",
        131072.0,
        8192.0,
        &["text"],
        true,
        false,
        None,
        None,
        "",
    ),
    model!(
        "stealth/psychotic-killer",
        "stealth/psychotic-killer",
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
