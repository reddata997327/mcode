//! CometAPI — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/cometapi.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "cometapi",
    name: "CometAPI",
    kind: Kind::OpenAi,
    base: "https://api.cometapi.com/v1",
    env: &["COMETAPI_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
