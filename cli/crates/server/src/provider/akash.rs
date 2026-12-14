//! Akash Chat — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/akash.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "akash",
    name: "Akash Chat",
    kind: Kind::OpenAi,
    base: "https://chatapi.akash.network/api/v1",
    env: &["AKASH_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
