//! Protocol reading: what the bytes are (sniff) and what the fields mean (schema).

pub mod schema;
pub mod sniff;
pub mod wire;

pub use schema::{FieldStat, FieldType, Labels, Schema, Settle};
pub use sniff::{Format, Guess};
pub use wire::{Edit, RawField, Wire};
