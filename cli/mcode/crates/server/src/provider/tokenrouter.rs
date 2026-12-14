//! TokenRouter — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/tokenrouter.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "tokenrouter",
    name: "TokenRouter",
    kind: Kind::OpenAi,
    base: "https://api.tokenrouter.com/v1",
    env: &["TOKENROUTER_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "deepseek/deepseek-v4.1-flash-1017-free",
    "DeepSeek V4.1 Flash (free)",
    131072.0,
    8192.0,
    &["text"],
    true,
    true,
    Some(0.0),
    Some(0.0),
    "",
)];
