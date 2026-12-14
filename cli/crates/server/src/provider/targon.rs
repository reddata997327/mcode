//! Targon — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/targon.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "targon",
    name: "Targon",
    kind: Kind::OpenAi,
    base: "https://api.targon.com/v1",
    env: &["TARGON_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
