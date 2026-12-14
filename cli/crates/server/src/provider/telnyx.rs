//! Telnyx — endpoint, key variables and the model catalog.
//!
//! Full details: `provider/telnyx.md` (endpoint, requirements, every model).

use crate::provider::{model, Kind, Model, Spec};

pub const SPEC: Spec = Spec {
    id: "telnyx",
    name: "Telnyx",
    kind: Kind::OpenAi,
    base: "https://api.telnyx.com/v2/ai/openai",
    env: &["TELNYX_API_KEY"],
    models_path: Some("/models"),
    models: MODELS,
};

pub const MODELS: &[Model] = &[];
