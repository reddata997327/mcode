//! Parasail — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/parasail.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "parasail",
    name: "Parasail",
    kind: Kind::OpenAi,
    base: "https://api.parasail.io/v1",
    env: &["PARASAIL_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
