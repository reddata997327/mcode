//! Clarifai — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/clarifai.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "clarifai",
    name: "Clarifai",
    kind: Kind::OpenAi,
    base: "https://api.clarifai.com/v2/ext/openai/v1",
    env: &["CLARIFAI_PAT", "CLARIFAI_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
