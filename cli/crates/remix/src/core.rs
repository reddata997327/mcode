//! rr-core — foundational Ethereum primitives in pure Rust.
//!
//! Equivalent of the low-level utility layer of Remix's `remix-lib`
//! (crypto, RLP encoding, address handling). No simulator, no local chain —
//! these are plain primitives used by the real-network tools.

use primitive_types::{H160, H256, U256};
use thiserror::Error;
use tiny_keccak::{Hasher, Keccak};

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    #[error("hex error: {0}")]
    Hex(String),
    #[error("RLP error: {0}")]
    Rlp(String),
    #[error("number error: {0}")]
    Num(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

// ---------------------------------------------------------------------------
// keccak256
// ---------------------------------------------------------------------------

/// keccak256 as used by Ethereum (NOT the NIST SHA3 variant).
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut k = Keccak::v256();
    k.update(data);
    let mut out = [0u8; 32];
    k.finalize(&mut out);
    out
}

pub fn keccak256_h256(data: &[u8]) -> H256 {
    H256::from(keccak256(data))
}

// ---------------------------------------------------------------------------
// hex helpers
// ---------------------------------------------------------------------------

pub fn strip_0x(s: &str) -> &str {
    s.strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s)
}

pub fn hex_to_bytes(s: &str) -> Result<Vec<u8>> {
    let t = strip_0x(s);
    if t.len() % 2 != 0 {
        return Err(CoreError::Hex(format!("odd-length hex string: {s}")));
    }
    hex::decode(t).map_err(|e| CoreError::Hex(format!("bad hex {s:?}: {e}")))
}

pub fn bytes_to_hex(b: &[u8]) -> String {
    hex::encode(b)
}

/// Parse a U256 from a `0x`-prefixed hex string or a decimal string.
pub fn u256_from_str(s: &str) -> Result<U256> {
    if s.starts_with("0x") || s.starts_with("0X") {
        U256::from_str_radix(strip_0x(s), 16).map_err(|e| CoreError::Num(format!("{s}: {e}")))
    } else {
        U256::from_dec_str(s).map_err(|e| CoreError::Num(format!("{s}: {e}")))
    }
}

pub fn parse_address(s: &str) -> Result<H160> {
    let b = hex_to_bytes(s)?;
    if b.len() != 20 {
        return Err(CoreError::Hex(format!(
            "address must be 20 bytes, got {}: {s}",
            b.len()
        )));
    }
    Ok(H160::from_slice(&b))
}

pub fn parse_h256(s: &str) -> Result<H256> {
    let b = hex_to_bytes(s)?;
    if b.len() != 32 {
        return Err(CoreError::Hex(format!(
            "hash must be 32 bytes, got {}: {s}",
            b.len()
        )));
    }
    Ok(H256::from_slice(&b))
}

/// EIP-55 mixed-case checksum encoding of an address.
pub fn to_checksum_address(addr: &H160) -> String {
    let lower = hex::encode(addr.0);
    let hash = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");
    for (i, c) in lower.chars().enumerate() {
        if c.is_ascii_digit() {
            out.push(c);
            continue;
        }
        let nib = if i % 2 == 0 {
            hash[i / 2] >> 4
        } else {
            hash[i / 2] & 0x0f
        };
        if nib >= 8 {
            out.push(c.to_ascii_uppercase());
        } else {
            out.push(c);
        }
    }
    out
}

pub fn is_checksum_valid(s: &str) -> bool {
    match parse_address(s) {
        Ok(a) => to_checksum_address(&a) == s,
        Err(_) => false,
    }
}

// ---------------------------------------------------------------------------
// RLP (Recursive Length Prefix) — encode + decode, per the Ethereum spec
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rlp {
    Bytes(Vec<u8>),
    List(Vec<Rlp>),
}

/// Minimal big-endian encoding of a u64 (no leading zeros, empty for 0).
pub fn minimal_be_u64(v: u64) -> Vec<u8> {
    if v == 0 {
        return Vec::new();
    }
    let be = v.to_be_bytes();
    let start = be.iter().position(|&x| x != 0).unwrap();
    be[start..].to_vec()
}

/// Minimal big-endian encoding of a U256 (no leading zeros, empty for 0).
pub fn minimal_be_u256(v: &U256) -> Vec<u8> {
    let buf = v.to_big_endian();
    match buf.iter().position(|&x| x != 0) {
        None => Vec::new(),
        Some(s) => buf[s..].to_vec(),
    }
}

/// Minimal big-endian encoding of a fixed 32-byte value.
pub fn minimal_be_32(v: &[u8; 32]) -> Vec<u8> {
    match v.iter().position(|&x| x != 0) {
        None => Vec::new(),
        Some(s) => v[s..].to_vec(),
    }
}

impl Rlp {
    pub fn bytes(b: impl Into<Vec<u8>>) -> Rlp {
        Rlp::Bytes(b.into())
    }

    pub fn u64(v: u64) -> Rlp {
        Rlp::Bytes(minimal_be_u64(v))
    }

    pub fn u128(v: u128) -> Rlp {
        Rlp::Bytes(
            minimal_be_u64(v as u64)
                .into_iter()
                .chain(
                    if v > u64::MAX as u128 {
                        minimal_be_u256(&U256::from(v))
                    } else {
                        Vec::new()
                    }
                    .into_iter(),
                )
                .collect::<Vec<u8>>(),
        )
    }

    pub fn u256(v: &U256) -> Rlp {
        Rlp::Bytes(minimal_be_u256(v))
    }

    pub fn u256_32(v: &[u8; 32]) -> Rlp {
        Rlp::Bytes(minimal_be_32(v))
    }

    pub fn encode(&self) -> Vec<u8> {
        match self {
            Rlp::Bytes(b) => encode_bytes(b),
            Rlp::List(items) => {
                let mut payload = Vec::new();
                for i in items {
                    payload.extend_from_slice(&i.encode());
                }
                encode_length(&payload, 0xc0)
            }
        }
    }
}

fn encode_bytes(b: &[u8]) -> Vec<u8> {
    if b.len() == 1 && b[0] < 0x80 {
        vec![b[0]]
    } else {
        encode_length(b, 0x80)
    }
}

fn encode_length(payload: &[u8], offset: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 9);
    if payload.len() < 56 {
        out.push(offset + payload.len() as u8);
    } else {
        let be = (payload.len() as u64).to_be_bytes();
        let start = be.iter().position(|&x| x != 0).unwrap();
        let l = 8 - start;
        out.push(offset + 55 + l as u8);
        out.extend_from_slice(&be[start..]);
    }
    out.extend_from_slice(payload);
    out
}

/// Decode a single RLP item; errors if there are trailing bytes.
pub fn decode_rlp(data: &[u8]) -> Result<Rlp> {
    let (item, consumed) = decode_item(data, 0)?;
    if consumed != data.len() {
        return Err(CoreError::Rlp(format!(
            "trailing bytes: {} of {}",
            data.len() - consumed,
            data.len()
        )));
    }
    Ok(item)
}

fn decode_item(data: &[u8], pos: usize) -> Result<(Rlp, usize)> {
    if pos >= data.len() {
        return Err(CoreError::Rlp("unexpected end of input".into()));
    }
    let b = data[pos];
    if b < 0x80 {
        Ok((Rlp::Bytes(vec![b]), 1))
    } else if b <= 0xb7 {
        let l = (b - 0x80) as usize;
        if pos + 1 + l > data.len() {
            return Err(CoreError::Rlp("short string".into()));
        }
        Ok((Rlp::Bytes(data[pos + 1..pos + 1 + l].to_vec()), 1 + l))
    } else if b <= 0xbf {
        let ll = (b - 0xb7) as usize;
        if ll > 8 {
            return Err(CoreError::Rlp("length prefix too large".into()));
        }
        let l = read_len(data, pos, ll)?;
        let total = 1 + ll + l;
        if pos + total > data.len() {
            return Err(CoreError::Rlp("short long string".into()));
        }
        Ok((Rlp::Bytes(data[pos + 1 + ll..pos + total].to_vec()), total))
    } else if b <= 0xf7 {
        let l = (b - 0xc0) as usize;
        if pos + 1 + l > data.len() {
            return Err(CoreError::Rlp("short list".into()));
        }
        let items = decode_list_payload(&data[pos + 1..pos + 1 + l])?;
        Ok((Rlp::List(items), 1 + l))
    } else {
        let ll = (b - 0xf7) as usize;
        if ll > 8 {
            return Err(CoreError::Rlp("length prefix too large".into()));
        }
        let l = read_len(data, pos, ll)?;
        let total = 1 + ll + l;
        if pos + total > data.len() {
            return Err(CoreError::Rlp("short long list".into()));
        }
        let items = decode_list_payload(&data[pos + 1 + ll..pos + total])?;
        Ok((Rlp::List(items), total))
    }
}

fn read_len(data: &[u8], pos: usize, ll: usize) -> Result<usize> {
    if pos + 1 + ll > data.len() {
        return Err(CoreError::Rlp("bad length prefix".into()));
    }
    let mut l = 0usize;
    for &x in &data[pos + 1..pos + 1 + ll] {
        l = (l << 8) | x as usize;
    }
    Ok(l)
}

fn decode_list_payload(payload: &[u8]) -> Result<Vec<Rlp>> {
    let mut items = Vec::new();
    let mut pos = 0;
    while pos < payload.len() {
        let (item, used) = decode_item(payload, pos)?;
        items.push(item);
        pos += used;
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keccak_empty() {
        assert_eq!(
            bytes_to_hex(&keccak256(b"")),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
    }

    #[test]
    fn keccak_abc() {
        assert_eq!(
            bytes_to_hex(&keccak256(b"abc")),
            "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
        );
    }

    #[test]
    fn rlp_known_vectors() {
        assert_eq!(bytes_to_hex(&Rlp::bytes(b"dog").encode()), "83646f67");
        assert_eq!(
            bytes_to_hex(&Rlp::List(vec![Rlp::bytes(b"cat"), Rlp::bytes(b"dog")]).encode()),
            "c88363617483646f67"
        );
        assert_eq!(bytes_to_hex(&Rlp::u64(0).encode()), "80");
        assert_eq!(bytes_to_hex(&Rlp::u64(15).encode()), "0f");
        assert_eq!(bytes_to_hex(&Rlp::u64(1024).encode()), "820400");
        assert_eq!(bytes_to_hex(&Rlp::List(vec![]).encode()), "c0");
        let lorem: &[u8] = b"Lorem ipsum dolor sit amet, consectetur adipisicing elit";
        assert_eq!(lorem.len(), 56);
        let enc = Rlp::bytes(lorem).encode();
        assert_eq!(&enc[0..2], &[0xb8, 0x38]);
    }

    #[test]
    fn rlp_roundtrip() {
        let item = Rlp::List(vec![
            Rlp::u64(9),
            Rlp::bytes(b"hello"),
            Rlp::List(vec![Rlp::u64(0x1024), Rlp::bytes(vec![])]),
        ]);
        let enc = item.encode();
        let dec = decode_rlp(&enc).unwrap();
        assert_eq!(item, dec);
    }

    #[test]
    fn checksum_eip55() {
        assert_eq!(
            to_checksum_address(
                &parse_address("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed").unwrap()
            ),
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"
        );
        assert_eq!(
            to_checksum_address(
                &parse_address("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap()
            ),
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
        );
    }
}
