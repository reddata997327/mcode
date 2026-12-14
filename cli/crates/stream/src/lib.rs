//! Shared stream framing for a table that is resumed, not restarted.
//!
//! Two wire shapes live here and both are keyed by the same table:
//!
//! - [`Envelope`] — the chunk. Magic `RC`, version 1, then `eng`, `src`, `table`, `cursor`,
//!   `seq`, `rows`, and a 32-byte MAC over everything before it. The magic is deliberately two
//!   printable bytes so a stray frame in a heap dump can be found with `grep -a RC`.
//! - [`ResumeToken`] — the opaque single-attach token. `b64url(cbor payload) || b64url(hmac16)`,
//!   with the MAC always the trailing 22 base64 characters so it splits without a separator.
//!
//! Neither shape normalizes on write: a cursor is bytes, a row is bytes, and a decoder that
//! re-encodes a chunk produces the same bytes it read or fails the MAC.

pub mod cbor;
pub mod envelope;
pub mod resume;

pub use envelope::{Envelope, Flags, HEADER_MIN, MAGIC, VERSION};
pub use resume::{Keyring, ResumeError, ResumeToken, Ttl, Watermark};

/// Everything a chunk carries that is not a row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    /// Server → client: `s2c`.
    Server,
    /// Client → server: `c2s`.
    Client,
}
