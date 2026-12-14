//! Avian — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/avian.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "avian",
    name: "Avian",
    kind: Kind::OpenAi,
    base: "https://api.avian.io/v1",
    env: &["AVIAN_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
