//! Nscale — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/nscale.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "nscale",
    name: "Nscale",
    kind: Kind::OpenAi,
    base: "https://inference.api.nscale.com/v1",
    env: &["NSCALE_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
