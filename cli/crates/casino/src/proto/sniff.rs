//! Format sniffing, in the order the spec trusts: json → msgpack → protobuf → flatbuffers →
//! custom-bin → text.
//!
//! Two hits are not resolved: both decoders run and both results are kept. That is why the API
//! returns every guess with its confidence instead of one "detected" format.

use super::wire;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Format {
    Json,
    Msgpack,
    Protobuf,
    Flatbuffers,
    CustomBin,
    Text,
}

impl Format {
    pub fn label(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Msgpack => "msgpack",
            Self::Protobuf => "protobuf",
            Self::Flatbuffers => "flatbuffers",
            Self::CustomBin => "custom-bin",
            Self::Text => "text",
        }
    }

    /// Rank: later wins a tie, because a json body is also printable text.
    fn rank(self) -> u8 {
        match self {
            Self::Json => 6,
            Self::Msgpack => 5,
            Self::Protobuf => 4,
            Self::Flatbuffers => 3,
            Self::CustomBin => 2,
            Self::Text => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guess {
    pub format: Format,
    pub conf: f64,
}

/// All formats that pass their check, highest confidence first. Empty is impossible: text is the
/// fallback and a printable-ratio check always yields a number.
pub fn sniff_all(bytes: &[u8]) -> Vec<Guess> {
    let mut out = Vec::new();

    if let Some(conf) = json_check(bytes) {
        out.push(Guess {
            format: Format::Json,
            conf,
        });
    }
    if let Some(conf) = msgpack_check(bytes) {
        out.push(Guess {
            format: Format::Msgpack,
            conf,
        });
    }
    if let Some(conf) = protobuf_check(bytes) {
        out.push(Guess {
            format: Format::Protobuf,
            conf,
        });
    }
    if wire::flatbuffers_root(bytes).is_some() {
        out.push(Guess {
            format: Format::Flatbuffers,
            conf: 0.8,
        });
    }
    if let Some(conf) = custom_check(bytes) {
        out.push(Guess {
            format: Format::CustomBin,
            conf,
        });
    }
    // Only a payload nothing else claimed falls back to text/custom-bin; otherwise the
    // printable ratio would outrank a real protobuf or msgpack body.
    if out.is_empty() {
        let printable = printable_ratio(bytes);
        out.push(Guess {
            format: if printable > 0.95 {
                Format::Text
            } else {
                Format::CustomBin
            },
            conf: printable.clamp(0.0, 0.99),
        });
    }

    out.sort_by(|a, b| {
        b.conf
            .partial_cmp(&a.conf)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then(b.format.rank().cmp(&a.format.rank()))
    });
    out.dedup_by_key(|g| g.format);
    out
}

/// The single best guess, for logs and for a lane that only needs one decoder.
pub fn sniff(bytes: &[u8]) -> Guess {
    sniff_all(bytes).into_iter().next().unwrap_or(Guess {
        format: Format::CustomBin,
        conf: 0.0,
    })
}

fn json_check(bytes: &[u8]) -> Option<f64> {
    let first = *bytes.iter().find(|b| !b.is_ascii_whitespace())?;
    if first != b'{' && first != b'[' {
        return None;
    }
    let tail = bytes.iter().rev().find(|b| !b.is_ascii_whitespace())?;
    if *tail != b'}' && *tail != b']' {
        return None;
    }
    let text = core::str::from_utf8(bytes).ok()?;
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let conf = match value {
        serde_json::Value::Object(m) => {
            if m.len() > 1 {
                0.95
            } else {
                0.7
            }
        }
        serde_json::Value::Array(a) => {
            if a.is_empty() {
                0.5
            } else {
                0.9
            }
        }
        _ => 0.3,
    };
    Some(conf)
}

fn msgpack_check(bytes: &[u8]) -> Option<f64> {
    let b = *bytes.first()?;
    // fixmap 0x80..=0x8f, fixarray 0x90..=0x9f, or a map16/32 head.
    let conf = match b {
        0x80..=0x8f => 0.92,
        0xde | 0xdf => 0.85,
        0x90..=0x9f => 0.7,
        _ => return None,
    };
    // A json body starts with `{` (0x7b), which is below the fixmap range, so no overlap.
    Some(conf)
}

fn protobuf_check(bytes: &[u8]) -> Option<f64> {
    let fields = wire::parse(bytes)?;
    let named = fields.len();
    let depth = fields.iter().filter(|f| f.children.is_some()).count();
    Some((0.55 + 0.03 * named as f64 + 0.05 * depth as f64).min(0.95))
}

fn custom_check(bytes: &[u8]) -> Option<f64> {
    let frames = wire::custom_frames(bytes)?;
    let mut ops: Vec<u16> = frames.iter().map(|(op, _)| *op).collect();
    ops.dedup();
    // The framing is believed when there is more than one frame and the op set is small:
    // one frame is indistinguishable from a lucky length, a hundred opcodes is noise.
    if frames.len() < 2 || ops.len() > 16 {
        return None;
    }
    Some(if ops.len() <= 4 { 0.85 } else { 0.65 })
}

pub fn printable_ratio(bytes: &[u8]) -> f64 {
    if bytes.is_empty() {
        return 0.0;
    }
    let printable = bytes
        .iter()
        .filter(|b| **b == b'\n' || **b == b'\r' || **b == b'\t' || (0x20..0x7f).contains(*b))
        .count();
    printable as f64 / bytes.len() as f64
}
