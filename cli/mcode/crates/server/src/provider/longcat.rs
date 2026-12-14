//! Meituan LongCat — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/longcat.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "longcat",
    name: "Meituan LongCat",
    kind: Kind::OpenAi,
    base: "https://api.longcat.chat/openai/v1",
    env: &["LONGCAT_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[
    model!(
        "LongCat-2.0",
        "LongCat-2.0",
        1048576.0,
        131072.0,
        &["text"],
        true,
        true,
        Some(0.3),
        Some(1.2),
        "2026-06-30",
    ),
    model!(
        "LongCat-2.5",
        "LongCat-2.5",
        1048576.0,
        262144.0,
        &["text", "image", "video"],
        true,
        true,
        Some(0.3),
        Some(1.2),
        "2026-11-02",
    ),
    model!(
        "LongCat-Flash-Chat",
        "LongCat-Flash-Chat",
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
