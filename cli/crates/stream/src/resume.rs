//! Resume tokens.
//!
//! ```text
//! b64url( cbor{ v:1, eng:u64, src:u32, table:tstr, cursor:bstr, seq:u64, ts:u64, kid:u8 } )
//! || b64url( hmac[16] )
//! ```
//!
//! The MAC is always the trailing 22 base64 characters (16 bytes, unpadded), so the two halves
//! split without a separator. Issued on attach, consumed on resume: a token is single-attach, and
//! a lost token costs exactly one chunk because every ack mints a new one.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::hmac;

use crate::cbor::{self, CborError, Reader};

/// The floor a token's `seq` must clear: `seq < watermark - 1` is stale, unless `--replay-from`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Watermark(pub u64);

impl Watermark {
    /// `true` when a token at `seq` is allowed through the floor.
    pub fn admits(self, seq: u64, replay_from: bool) -> bool {
        replay_from || self.0 <= 1 || seq + 1 >= self.0
    }

    pub fn advance(&mut self, seq: u64) {
        if seq > self.0 {
            self.0 = seq;
        }
    }
}

/// 24 hours, in seconds, measured by the caller's clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ttl(pub u64);

impl Default for Ttl {
    fn default() -> Self {
        Self(24 * 60 * 60)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResumeToken {
    pub v: u8,
    pub eng: u64,
    pub src: u32,
    pub table: String,
    pub cursor: Vec<u8>,
    pub seq: u64,
    pub ts: u64,
    pub kid: u8,
}

#[derive(Debug, thiserror::Error)]
pub enum ResumeError {
    #[error("resume: token is not base64url")]
    Base64,
    #[error("resume: token is too short to carry a mac")]
    Short,
    #[error("resume: mac does not verify")]
    Mac,
    #[error("resume: payload is not cbor: {0}")]
    Cbor(#[from] CborError),
    #[error("resume: version {0}")]
    Version(u8),
    #[error("resume: unknown key id {0}")]
    KeyId(u8),
    #[error("resume: expired ({age}s > {ttl}s)")]
    Expired { age: u64, ttl: u64 },
    #[error("resume: seq {seq} is behind watermark {watermark}")]
    Stale { seq: u64, watermark: u64 },
    #[error("resume: issued in the future by {0}s")]
    Future(u64),
    #[error("resume: already consumed")]
    Reused,
}

impl ResumeToken {
    pub const V: u8 = 1;

    fn payload(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.cursor.len() + self.table.len());
        // Key order is v, eng, src, table, cursor, seq, ts, kid: older decoders stop at the first
        // key they do not know, so the ones every version reads come first.
        cbor::put_map(&mut out, 8);
        cbor::put_uint(&mut out, 0);
        cbor::put_uint(&mut out, self.v as u64);
        cbor::put_uint(&mut out, 1);
        cbor::put_uint(&mut out, self.eng);
        cbor::put_uint(&mut out, 2);
        cbor::put_uint(&mut out, self.src as u64);
        cbor::put_uint(&mut out, 3);
        cbor::put_tstr(&mut out, &self.table);
        cbor::put_uint(&mut out, 4);
        cbor::put_bstr(&mut out, &self.cursor);
        cbor::put_uint(&mut out, 5);
        cbor::put_uint(&mut out, self.seq);
        cbor::put_uint(&mut out, 6);
        cbor::put_uint(&mut out, self.ts);
        cbor::put_uint(&mut out, 7);
        cbor::put_uint(&mut out, self.kid as u64);
        out
    }

    /// `b64url(cbor) || b64url(hmac16)`, no padding.
    pub fn seal(&self, key: &[u8]) -> String {
        let payload = self.payload();
        let tag = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), &payload);
        let mut token = URL_SAFE_NO_PAD.encode(&payload);
        token.push_str(&URL_SAFE_NO_PAD.encode(&tag.as_ref()[..16]));
        token
    }

    pub fn open(token: &str, keys: &Keyring, now: u64, ttl: Ttl) -> Result<Self, ResumeError> {
        // 16 bytes is 22 unpadded base64 characters; the mac is always the tail.
        if token.len() <= 22 {
            return Err(ResumeError::Short);
        }
        let (head, tail) = token.split_at(token.len() - 22);
        let payload = URL_SAFE_NO_PAD
            .decode(head)
            .map_err(|_| ResumeError::Base64)?;
        let mac = URL_SAFE_NO_PAD
            .decode(tail)
            .map_err(|_| ResumeError::Base64)?;
        let parsed = Self::from_payload(&payload)?;
        let key = keys.get(parsed.kid).ok_or(ResumeError::KeyId(parsed.kid))?;
        let tag = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), &payload);
        if !ct_eq(&tag.as_ref()[..16], &mac) {
            return Err(ResumeError::Mac);
        }

        if now > parsed.ts {
            let age = now - parsed.ts;
            if age > ttl.0 {
                return Err(ResumeError::Expired { age, ttl: ttl.0 });
            }
        } else if parsed.ts > now {
            return Err(ResumeError::Future(parsed.ts - now));
        }
        Ok(parsed)
    }

    fn from_payload(payload: &[u8]) -> Result<Self, ResumeError> {
        let mut r = Reader::new(payload);
        let pairs = r.map_len()?;
        let mut out = Self {
            v: 0,
            eng: 0,
            src: 0,
            table: String::new(),
            cursor: Vec::new(),
            seq: 0,
            ts: 0,
            kid: 0,
        };
        let mut seen = 0u8;
        for _ in 0..pairs {
            let key = r.uint()?;
            match key {
                0 => {
                    out.v = u8::try_from(r.uint()?).unwrap_or(0);
                    seen |= 1;
                }
                1 => {
                    out.eng = r.uint()?;
                    seen |= 2;
                }
                2 => {
                    out.src = u32::try_from(r.uint()?).unwrap_or(0);
                    seen |= 4;
                }
                3 => {
                    out.table = r.tstr()?.to_owned();
                    seen |= 8;
                }
                4 => {
                    out.cursor = r.bstr()?.to_vec();
                    seen |= 16;
                }
                5 => {
                    out.seq = r.uint()?;
                    seen |= 32;
                }
                6 => {
                    out.ts = r.uint()?;
                    seen |= 64;
                }
                7 => {
                    out.kid = u8::try_from(r.uint()?).unwrap_or(0);
                    seen |= 128;
                }
                // Forward-compatible: a field a newer writer adds is skipped, not fatal.
                _ => r.skip()?,
            }
        }
        r.finish()?;
        if seen != u8::MAX {
            return Err(ResumeError::Cbor(CborError::WrongKind(0)));
        }
        if out.v != Self::V {
            return Err(ResumeError::Version(out.v));
        }
        Ok(out)
    }
}

/// Compare without a data-dependent branch, for the truncated tag `hmac::verify` cannot take.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// `kid -> key`, with ids above the list treated as unknown rather than zero.
#[derive(Clone, Debug, Default)]
pub struct Keyring {
    keys: Vec<Option<Vec<u8>>>,
}

impl Keyring {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, kid: u8, key: impl Into<Vec<u8>>) -> &mut Self {
        let at = kid as usize;
        if self.keys.len() <= at {
            self.keys.resize(at + 1, None);
        }
        self.keys[at] = Some(key.into());
        self
    }

    pub fn get(&self, kid: u8) -> Option<&[u8]> {
        self.keys.get(kid as usize)?.as_deref()
    }
}

/// Server-side bookkeeping: what is attached, what was consumed, where the floor sits.
#[derive(Debug)]
pub struct Attached {
    pub token: ResumeToken,
    pub consumed: bool,
}

#[derive(Debug, Default)]
pub struct Attachment {
    pub watermark: Watermark,
    alive: Vec<Attached>,
}

impl Attachment {
    /// Mint a token on attach. Also advances the watermark to the issued seq.
    pub fn issue(&mut self, token: ResumeToken) -> ResumeToken {
        self.watermark.advance(token.seq);
        self.alive.push(Attached {
            token: token.clone(),
            consumed: false,
        });
        token
    }

    /// Consume on resume. Single-attach: the second use of the same token fails.
    pub fn consume(
        &mut self,
        token: &str,
        keys: &Keyring,
        now: u64,
        ttl: Ttl,
        replay_from: bool,
    ) -> Result<ResumeToken, ResumeError> {
        let parsed = ResumeToken::open(token, keys, now, ttl)?;
        if !self.watermark.admits(parsed.seq, replay_from) {
            return Err(ResumeError::Stale {
                seq: parsed.seq,
                watermark: self.watermark.0,
            });
        }
        let mut found = false;
        for a in &mut self.alive {
            if a.token.seq == parsed.seq && a.token.ts == parsed.ts {
                if a.consumed {
                    return Err(ResumeError::Reused);
                }
                a.consumed = true;
                found = true;
                break;
            }
        }
        if !found {
            return Err(ResumeError::Reused);
        }
        Ok(parsed)
    }

    pub fn live(&self) -> usize {
        self.alive.iter().filter(|a| !a.consumed).count()
    }
}
