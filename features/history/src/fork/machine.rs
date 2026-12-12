//! Thin adapter binding `mcode_runtime::machines::fork` to [`crate::rewind::SavedDraft`].

use crate::rewind::SavedDraft;

pub use mcode_runtime::machines::fork::{Surface, TIMEOUT_SECS, Target};

pub type Boundary = mcode_runtime::machines::fork::Boundary<SavedDraft>;
pub type State = mcode_runtime::machines::fork::State<SavedDraft>;
pub type Fork = mcode_runtime::machines::fork::Fork<SavedDraft>;
pub type Event = mcode_runtime::machines::fork::Event<SavedDraft>;
pub type Effect = mcode_runtime::machines::fork::Effect<SavedDraft>;
