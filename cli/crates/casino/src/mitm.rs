//! The interception surface.
//!
//! Terminating TLS and speaking websocket are outside this crate: the tap is a local CA, a WS
//! proxy and a REST proxy, and what this module owns is the contract — a [`Tap`] hands over
//! frames byte-exact, and a capture round-trips through jsonl so an offline pass sees the same
//! ordering as the live one.

use crate::frame::{Capture, Frame};

/// A live tap. Implementors terminate TLS; the recorder here just stores what it is given.
pub trait Tap: Send + Sync {
    fn frames(&self) -> &[Frame];
    fn handshake(&self) -> &crate::frame::Handshake;
}

/// What the proxy needs to start: the CA it presents and where it listens.
#[derive(Clone, Debug)]
pub struct Mitm {
    pub listen: String,
    /// Path to the local CA the client must trust. `None` means pinning is off.
    pub ca: Option<String>,
    /// Whether certificate pinning was detected in the bundle.
    pub pinned: bool,
}

impl Default for Mitm {
    fn default() -> Self {
        Self {
            listen: "127.0.0.1:8443".into(),
            ca: None,
            pinned: false,
        }
    }
}

/// A recorder: append-only, per-conn ordering preserved.
#[derive(Debug, Default)]
pub struct Recorder {
    capture: Capture,
}

impl Recorder {
    pub fn new(handshake: crate::frame::Handshake) -> Self {
        Self {
            capture: Capture {
                handshake,
                frames: Vec::new(),
            },
        }
    }

    pub fn push(&mut self, f: Frame) {
        self.capture.push(f);
    }

    pub fn capture(&self) -> &Capture {
        &self.capture
    }

    pub fn into_capture(self) -> Capture {
        self.capture
    }

    /// Save with the payloads base64url-encoded by `Frame`'s own serde impl.
    pub fn jsonl(&self) -> String {
        self.capture.to_jsonl()
    }
}
