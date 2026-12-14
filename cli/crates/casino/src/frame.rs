//! Frames and the handshake they belong to.
//!
//! A frame is stored byte-exact: `payload` is never normalized, re-serialized or trimmed. The
//! opcode says which decoder reads it (`binary` → schema path, `text` → JSON path) and the
//! ordering per `conn` is what the nonce and seq detectors walk.

use bytes::Bytes;
use serde::{Deserialize, Serialize};

pub type ConnId = u32;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dir {
    C2s,
    S2c,
}

impl Dir {
    pub fn peer(self) -> Self {
        match self {
            Self::C2s => Self::S2c,
            Self::S2c => Self::C2s,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Opcode {
    Text,
    Binary,
    Ping,
    Pong,
    Close,
}

impl Opcode {
    pub fn is_data(self) -> bool {
        matches!(self, Self::Text | Self::Binary)
    }
}

/// One websocket message, exactly as it crossed the socket.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub dir: Dir,
    /// Unix milliseconds, same clock for both directions on a conn.
    pub ts: u64,
    pub opcode: Opcode,
    #[serde(with = "b64")]
    pub payload: Bytes,
    pub conn: ConnId,
}

impl Frame {
    pub fn new(dir: Dir, ts: u64, opcode: Opcode, payload: impl Into<Bytes>, conn: ConnId) -> Self {
        Self {
            dir,
            ts,
            opcode,
            payload: payload.into(),
            conn,
        }
    }

    pub fn text(conn: ConnId, dir: Dir, ts: u64, body: impl Into<Bytes>) -> Self {
        Self::new(dir, ts, Opcode::Text, body, conn)
    }

    pub fn bin(conn: ConnId, dir: Dir, ts: u64, body: impl Into<Bytes>) -> Self {
        Self::new(dir, ts, Opcode::Binary, body, conn)
    }
}

/// The handshake, kept whole: `forge` needs the subprotocol and both init frames, `auth` needs the
/// cookies and headers, and a socket-bound server needs the conn id more than it needs a token.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Handshake {
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub cookies: Vec<(String, String)>,
    pub subprotocol: Vec<String>,
    pub init_c2s: Option<Frame>,
    pub init_s2c: Option<Frame>,
}

impl Handshake {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn cookie(&self, name: &str) -> Option<&str> {
        self.cookies
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

/// Every frame on every conn, in arrival order, with the handshake that opened them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Capture {
    pub handshake: Handshake,
    pub frames: Vec<Frame>,
}

impl Capture {
    pub fn push(&mut self, f: Frame) {
        self.frames.push(f);
    }

    pub fn on(&self, conn: ConnId) -> impl Iterator<Item = &Frame> {
        self.frames.iter().filter(move |f| f.conn == conn)
    }

    pub fn c2s(&self) -> impl Iterator<Item = &Frame> {
        self.frames.iter().filter(|f| f.dir == Dir::C2s)
    }

    pub fn s2c(&self) -> impl Iterator<Item = &Frame> {
        self.frames.iter().filter(|f| f.dir == Dir::S2c)
    }

    pub fn conns(&self) -> Vec<ConnId> {
        let mut v: Vec<ConnId> = self.frames.iter().map(|f| f.conn).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// First data frame in `dir` after `ts` on `conn`, used for "the reply that settles".
    pub fn next_after(&self, conn: ConnId, dir: Dir, ts: u64) -> Option<&Frame> {
        self.frames
            .iter()
            .find(|f| f.conn == conn && f.dir == dir && f.ts >= ts && f.opcode.is_data())
    }

    /// A capture is loadable and replayable when its per-conn ordering survives a round trip.
    pub fn from_jsonl(text: &str) -> Result<Self, serde_json::Error> {
        let mut cap = Self::default();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let f: Frame = serde_json::from_str(line)?;
            cap.push(f);
        }
        Ok(cap)
    }

    pub fn to_jsonl(&self) -> String {
        let mut out = String::new();
        for f in &self.frames {
            out.push_str(&serde_json::to_string(f).expect("frame serializes"));
            out.push('\n');
        }
        out
    }
}

mod b64 {
    use base64::Engine as _;
    use bytes::Bytes;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &Bytes, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(v))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Bytes, D::Error> {
        let s = String::deserialize(d)?;
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(s)
            .map(Bytes::from)
            .map_err(serde::de::Error::custom)
    }
}
