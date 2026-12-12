//! Thin adapter binding `mcode_runtime::machines::rewind` to [`SavedDraft`].

use super::SavedDraft;

pub use mcode_runtime::machines::rewind::{DOUBT_SECS, TIMEOUT_SECS};

pub type Rollback = mcode_runtime::machines::rewind::Rollback<SavedDraft>;
pub type Operation = mcode_runtime::machines::rewind::Operation<SavedDraft>;
pub type Doubt = mcode_runtime::machines::rewind::Doubt<SavedDraft>;
pub type State = mcode_runtime::machines::rewind::State<SavedDraft>;
pub type SessionRevert = mcode_runtime::machines::rewind::SessionRevert<SavedDraft>;
pub type Event = mcode_runtime::machines::rewind::Event<SavedDraft>;
pub type Effect = mcode_runtime::machines::rewind::Effect<SavedDraft>;
