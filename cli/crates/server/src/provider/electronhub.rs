//! Electron Hub — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/electronhub.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "electronhub",
    name: "Electron Hub",
    kind: Kind::OpenAi,
    base: "https://api.electronhub.ai/v1",
    env: &["ELECTRONHUB_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
