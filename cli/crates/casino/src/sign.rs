//! Signing probes over every `c2s` in the capture.
//!
//! The probes are offline: identical payloads twice tell whether a tag is static or bound to a
//! nonce, the trailing bytes tell the length, and `eyJ` tells jwt before anything else. Key
//! acquisition is ordered and never stops at `None` — a plan without a key is `replay-only`, which
//! hands the lane to `inject` instead of failing the strike.

use std::collections::HashMap;
use std::ops::Range;

use ring::hmac;

use crate::frame::{Capture, Dir, Frame};

/// Tag lengths worth checking, longest first: 32 is hmac-sha256, then the truncated variants.
pub const TAG_LENGTHS: [usize; 4] = [32, 16, 12, 8];

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SignKind {
    /// hmac-sha256 over `mac_range`, tag at `off..off+32`.
    HmacSha256,
    /// hmac-sha256 truncated to `n` bytes.
    HmacTruncated(usize),
    /// jwt; `alg` is read from the header, `none` means unsigned.
    Jwt {
        alg: String,
    },
    /// The same tag bytes over different bodies: a server-side constant.
    StaticTag,
    /// Both directions accepted unchanged: no nonce binding, replay works as-is.
    NoBinding,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignPlan {
    pub kind: SignKind,
    pub off: usize,
    pub len: usize,
    pub mac_range: Range<usize>,
    pub key: Option<Vec<u8>>,
}

impl SignPlan {
    pub fn usable(&self) -> bool {
        matches!(
            self.kind,
            SignKind::HmacSha256
                | SignKind::HmacTruncated(_)
                | SignKind::Jwt { .. }
                | SignKind::StaticTag
        ) && (self.key.is_some() || matches!(self.kind, SignKind::Jwt { .. } | SignKind::StaticTag))
    }

    /// Tag bytes for a body: the plan's kind decides the length and where it goes.
    pub fn tag(&self, body: &[u8]) -> Option<Vec<u8>> {
        // A static tag is not derived from the body: the server echoes one constant, so the
        // constant itself is the "key".
        if self.kind == SignKind::StaticTag {
            return self.key.clone();
        }
        let key = self.key.as_deref()?;
        let tag = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), body);
        let n = match self.kind {
            SignKind::HmacSha256 => 32,
            SignKind::HmacTruncated(n) => n,
            _ => return None,
        };
        Some(tag.as_ref()[..n.min(32)].to_vec())
    }

    /// Constant-time compare of a candidate tag against the plan's mac over `body`.
    pub fn verify(&self, body: &[u8], tag: &[u8]) -> bool {
        match self.tag(body) {
            Some(t) => ct_eq(&t, tag),
            None => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub plan: SignPlan,
    pub evidence: &'static str,
}

/// Probe a capture. Always returns a plan; "nothing found" is `SignKind::Unknown` with `key: None`.
pub fn probe(capture: &Capture) -> Finding {
    let frames: Vec<&Frame> = capture.c2s().filter(|f| f.opcode.is_data()).collect();

    // 1. jwt before anything else: the header is a base64 json object.
    for f in &frames {
        if f.payload.starts_with(b"eyJ")
            && f.payload.iter().filter(|b| **b == b'.').count() == 2
            && let Some(alg) = jwt_alg(&f.payload)
        {
            let off = f.payload.iter().rposition(|b| *b == b'.').unwrap_or(0) + 1;
            return Finding {
                plan: SignPlan {
                    kind: SignKind::Jwt { alg },
                    off,
                    len: f.payload.len().saturating_sub(off),
                    mac_range: 0..off,
                    key: None,
                },
                evidence: "eyJ + 2 dots",
            };
        }
    }

    // 2. The same body under two tags: group by the body with a candidate tag length cut off,
    //    then compare the tails. Equal tails → a static tag; unequal → bound to the body.
    for n in TAG_LENGTHS {
        let mut bodies: HashMap<&[u8], Vec<&[u8]>> = HashMap::new();
        for f in &frames {
            if f.payload.len() <= n + 1 {
                continue;
            }
            let cut = f.payload.len() - n;
            let body = &f.payload[..cut];
            // The cut has to leave a body that still reads as a message, otherwise the "tag"
            // length is wrong and a rewrite would corrupt the template.
            if !plausible(body) {
                continue;
            }
            bodies.entry(body).or_default().push(&f.payload[cut..]);
        }
        for (body, tails) in bodies {
            if tails.len() < 2 {
                continue;
            }
            let same = tails.windows(2).all(|w| w[0] == w[1]);
            if same {
                return Finding {
                    plan: SignPlan {
                        kind: SignKind::StaticTag,
                        off: body.len(),
                        len: n,
                        mac_range: 0..body.len(),
                        key: Some(tails[0].to_vec()),
                    },
                    evidence: "same body, same tag",
                };
            }
            return Finding {
                plan: SignPlan {
                    kind: if n == 32 {
                        SignKind::HmacSha256
                    } else {
                        SignKind::HmacTruncated(n)
                    },
                    off: body.len(),
                    len: n,
                    mac_range: 0..body.len(),
                    key: None,
                },
                evidence: "same body, different tag",
            };
        }
    }

    Finding {
        plan: SignPlan {
            kind: SignKind::Unknown,
            off: 0,
            len: 0,
            mac_range: 0..0,
            key: None,
        },
        evidence: "no repeated body, no jwt",
    }
}

fn jwt_alg(payload: &[u8]) -> Option<String> {
    use base64::Engine as _;
    let text = core::str::from_utf8(payload).ok()?;
    let header = text.split('.').next()?;
    let json = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(header)
        .ok()?;
    let v: serde_json::Value = serde_json::from_slice(&json).ok()?;
    Some(v.get("alg")?.as_str()?.to_owned())
}

/// Ordered key hunt, per the spec: bundle grep, then init frame, then query/subprotocol.
pub struct KeyHunt<'a> {
    pub bundle: Option<&'a str>,
    pub capture: &'a Capture,
    pub url: &'a str,
    pub subprotocol: &'a [String],
}

impl KeyHunt<'_> {
    pub fn run(&self) -> Option<(Vec<u8>, &'static str)> {
        if let Some(b) = self.bundle
            && let Some(k) = bundle_key(b)
        {
            return Some((k, "bundle grep"));
        }
        if let Some(init) = &self.capture.handshake.init_c2s
            && let Some(k) = frame_key(&init.payload)
        {
            return Some((k, "init frame"));
        }
        if let Some(k) = query_key(self.url) {
            return Some((k, "query string"));
        }
        if let Some(k) = self.subprotocol.iter().find_map(|p| token_like(p)) {
            return Some((k, "Sec-WebSocket-Protocol"));
        }
        None
    }
}

/// `createHmac(...)`, `crypto.subtle` and friends, then the longest hex/base64 literal that looks
/// like a key. Deliberately crude: a false positive is a `sign.unknown` retry, not a failure.
pub fn bundle_key(bundle: &str) -> Option<Vec<u8>> {
    const MARKERS: [&str; 8] = [
        "createHmac",
        "crypto.subtle",
        "hmac",
        "HMAC",
        "sign(",
        "secret",
        "signKey",
        "privateKey",
    ];
    if !MARKERS.iter().any(|m| bundle.contains(m)) {
        return None;
    }
    let mut best: Option<Vec<u8>> = None;
    for (i, _) in bundle.match_indices(['"', '\'']) {
        let quote = bundle.as_bytes()[i];
        let rest = &bundle[i + 1..];
        let Some(end) = rest.bytes().position(|b| b == quote) else {
            continue;
        };
        let lit = &rest[..end];
        if !(16..=96).contains(&lit.len()) {
            continue;
        }
        let decoded = if let Some(h) = hex(lit) {
            h
        } else if let Some(b) = token_like(lit) {
            b
        } else {
            continue;
        };
        if decoded.len() >= 16 && best.as_ref().is_none_or(|b| decoded.len() > b.len()) {
            best = Some(decoded);
        }
    }
    best
}

/// A key carried inside the init frame: the longest token-looking run of printable bytes.
fn frame_key(payload: &[u8]) -> Option<Vec<u8>> {
    let text = core::str::from_utf8(payload).ok()?;
    let mut best: Option<Vec<u8>> = None;
    for tok in text.split(|c: char| !c.is_ascii_alphanumeric() && c != '+' && c != '/' && c != '_')
    {
        if let Some(v) = token_like(tok)
            && best.as_ref().is_none_or(|b| v.len() > b.len())
        {
            best = Some(v);
        }
    }
    best
}

fn query_key(url: &str) -> Option<Vec<u8>> {
    let query = url.split_once('?')?.1;
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .filter(|(k, _)| {
            let k = k.to_ascii_lowercase();
            k.contains("key") || k.contains("secret") || k.contains("sign") || k.contains("token")
        })
        .find_map(|(_, v)| token_like(v))
}

/// A 16–64 byte hex or base64url literal.
pub fn token_like(s: &str) -> Option<Vec<u8>> {
    if let Some(h) = hex(s) {
        return Some(h);
    }
    if s.len() < 16 || s.len() > 128 {
        return None;
    }
    use base64::Engine as _;
    for len in [
        s.len(),
        s.len().saturating_sub(1),
        s.len().saturating_sub(2),
    ] {
        if let Some(v) = s.get(..len).and_then(|c| {
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(c)
                .ok()
        }) && v.len() >= 16
        {
            return Some(v);
        }
    }
    None
}

/// Compare without a data-dependent branch, for truncated tags.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn hex(s: &str) -> Option<Vec<u8>> {
    if s.len() < 32 || !s.len().is_multiple_of(2) || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// A body that reads as a message under the sniff ladder.
fn plausible(body: &[u8]) -> bool {
    wire_parse(body) || serde_json::from_slice::<serde_json::Value>(body).is_ok()
}

fn wire_parse(body: &[u8]) -> bool {
    crate::proto::wire::parse(body).is_some()
}

/// The plan applied to `body`: write the tag at `off` if it fits, otherwise append it.
pub fn apply(plan: &SignPlan, body: &mut Vec<u8>) -> bool {
    let Some(tag) = plan.tag(body) else {
        return false;
    };
    let at = plan.off.min(body.len());
    body.truncate(at);
    body.extend_from_slice(&tag);
    true
}

/// Every `c2s` this capture could replay, newest first: the replay lane's raw material.
pub fn replays(capture: &Capture) -> Vec<&Frame> {
    let mut v: Vec<&Frame> = capture
        .c2s()
        .filter(|f| f.opcode.is_data() && f.dir == Dir::C2s)
        .collect();
    v.sort_by_key(|f| core::cmp::Reverse(f.ts));
    v
}
