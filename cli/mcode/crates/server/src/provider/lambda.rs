//! Lambda — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/lambda.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "lambda",
    name: "Lambda",
    kind: Kind::OpenAi,
    base: "https://api.lambda.ai/v1",
    env: &["LAMBDA_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[model!(
    "llama3.3-70b-instruct-fp8",
    "llama3.3-70b-instruct-fp8",
    131072.0,
    8192.0,
    &["text"],
    true,
    false,
    None,
    None,
    "",
)];
