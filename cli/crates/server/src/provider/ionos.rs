//! IONOS AI Model Hub — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/ionos.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "ionos",
    name: "IONOS AI Model Hub",
    kind: Kind::OpenAi,
    base: "https://openai.inference.de-txl.ionos.com/v1",
    env: &["IONOS_API_TOKEN"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
