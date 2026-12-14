//! Casino strike: five lanes on one target, first proof wins.
//!
//! The crate is deliberately network-free. `discover` fills a [`card::Card`] through the
//! [`discover::Probes`] seam, every lane talks through [`lane::Transport`], and `mem` reads
//! through [`lane::Memory`]. That is what lets the whole strike run in a test against a scripted
//! server, and what keeps the TLS tap ([`mitm`]) a separate, replaceable piece.
//!
//! Reading order: `frame` → `card` → `proto::sniff` → `proto::schema` → `sign` → `auth` →
//! `lane` → `strike` → `verify` → `pipelines`.

pub mod auth;
pub mod card;
pub mod discover;
pub mod error;
pub mod frame;
pub mod lane;
pub mod mitm;
pub mod pipelines;
pub mod proto;
pub mod sign;
pub mod strike;
pub mod verify;

pub use card::{Card, Engine, Game, Storage, Target};
pub use error::StrikeError;
pub use frame::{Capture, ConnId, Dir, Frame, Handshake, Opcode};
pub use lane::{Lane, LaneOutcome, Memory, Proof, Race, StrikeCtx, Transport};
pub use proto::schema::{FieldStat, FieldType, Schema, Settle};
pub use proto::sniff::Format;
pub use sign::{SignKind, SignPlan};
pub use strike::Strike;
pub use verify::{Balance, EXIT_FAIL, Gate, Verdict};
