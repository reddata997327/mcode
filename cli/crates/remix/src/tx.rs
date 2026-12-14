//! rr-tx — Ethereum transaction types and encoding (pure Rust).
//!
//! Covers legacy transactions with EIP-155 replay protection,
//! typed transactions EIP-2930 (access lists) and EIP-1559 (fee market).
//! Signing happens in `rr-signer`; broadcasting on a real network happens
//! through `rr-rpc` (`eth_sendRawTransaction`).

use crate::core::{keccak256, Rlp};
use primitive_types::{H160, H256, U256};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccessItem {
    pub address: H160,
    pub keys: Vec<H256>,
}

pub type AccessList = Vec<AccessItem>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxKind {
    Call(H160),
    Create,
}

impl TxKind {
    fn to_rlp(&self) -> Rlp {
        match self {
            TxKind::Call(a) => Rlp::Bytes(a.0.to_vec()),
            TxKind::Create => Rlp::Bytes(Vec::new()),
        }
    }
    pub fn is_create(&self) -> bool {
        matches!(self, TxKind::Create)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyTx {
    pub chain_id: Option<u64>,
    pub nonce: u64,
    pub gas_price: u128,
    pub gas_limit: u64,
    pub to: TxKind,
    pub value: U256,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eip2930Tx {
    pub chain_id: u64,
    pub nonce: u64,
    pub gas_price: u128,
    pub gas_limit: u64,
    pub to: TxKind,
    pub value: U256,
    pub data: Vec<u8>,
    pub access_list: AccessList,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eip1559Tx {
    pub chain_id: u64,
    pub nonce: u64,
    pub max_priority_fee_per_gas: u128,
    pub max_fee_per_gas: u128,
    pub gas_limit: u64,
    pub to: TxKind,
    pub value: U256,
    pub data: Vec<u8>,
    pub access_list: AccessList,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transaction {
    Legacy(LegacyTx),
    Eip2930(Eip2930Tx),
    Eip1559(Eip1559Tx),
}

fn rlp_u64(v: u64) -> Rlp {
    Rlp::u64(v)
}

fn rlp_u128(v: u128) -> Rlp {
    if v <= u64::MAX as u128 {
        Rlp::u64(v as u64)
    } else {
        Rlp::u256(&U256::from(v))
    }
}

fn access_list_rlp(al: &AccessList) -> Rlp {
    Rlp::List(
        al.iter()
            .map(|item| {
                Rlp::List(vec![
                    Rlp::Bytes(item.address.0.to_vec()),
                    Rlp::List(item.keys.iter().map(|k| Rlp::Bytes(k.0.to_vec())).collect()),
                ])
            })
            .collect(),
    )
}

impl Transaction {
    pub fn chain_id(&self) -> Option<u64> {
        match self {
            Transaction::Legacy(t) => t.chain_id,
            Transaction::Eip2930(t) => Some(t.chain_id),
            Transaction::Eip1559(t) => Some(t.chain_id),
        }
    }

    pub fn nonce(&self) -> u64 {
        match self {
            Transaction::Legacy(t) => t.nonce,
            Transaction::Eip2930(t) => t.nonce,
            Transaction::Eip1559(t) => t.nonce,
        }
    }

    pub fn gas_limit(&self) -> u64 {
        match self {
            Transaction::Legacy(t) => t.gas_limit,
            Transaction::Eip2930(t) => t.gas_limit,
            Transaction::Eip1559(t) => t.gas_limit,
        }
    }

    pub fn to(&self) -> &TxKind {
        match self {
            Transaction::Legacy(t) => &t.to,
            Transaction::Eip2930(t) => &t.to,
            Transaction::Eip1559(t) => &t.to,
        }
    }

    pub fn value(&self) -> &U256 {
        match self {
            Transaction::Legacy(t) => &t.value,
            Transaction::Eip2930(t) => &t.value,
            Transaction::Eip1559(t) => &t.value,
        }
    }

    pub fn data(&self) -> &[u8] {
        match self {
            Transaction::Legacy(t) => &t.data,
            Transaction::Eip2930(t) => &t.data,
            Transaction::Eip1559(t) => &t.data,
        }
    }

    pub fn tx_type(&self) -> &'static str {
        match self {
            Transaction::Legacy(_) => "legacy",
            Transaction::Eip2930(_) => "eip2930",
            Transaction::Eip1559(_) => "eip1559",
        }
    }

    /// Bytes whose keccak hash is signed (EIP-155 / EIP-2718 / EIP-1559 rules).
    pub fn signing_payload(&self) -> Vec<u8> {
        match self {
            Transaction::Legacy(t) => {
                let mut fields = vec![
                    rlp_u64(t.nonce),
                    rlp_u128(t.gas_price),
                    rlp_u64(t.gas_limit),
                    t.to.to_rlp(),
                    Rlp::u256(&t.value),
                    Rlp::Bytes(t.data.clone()),
                ];
                if let Some(cid) = t.chain_id {
                    fields.push(Rlp::u64(cid));
                    fields.push(Rlp::u64(0));
                    fields.push(Rlp::u64(0));
                }
                Rlp::List(fields).encode()
            }
            Transaction::Eip2930(t) => {
                let mut out = vec![0x01u8];
                out.extend_from_slice(
                    &Rlp::List(vec![
                        Rlp::u64(t.chain_id),
                        rlp_u64(t.nonce),
                        rlp_u128(t.gas_price),
                        rlp_u64(t.gas_limit),
                        t.to.to_rlp(),
                        Rlp::u256(&t.value),
                        Rlp::Bytes(t.data.clone()),
                        access_list_rlp(&t.access_list),
                    ])
                    .encode(),
                );
                out
            }
            Transaction::Eip1559(t) => {
                let mut out = vec![0x02u8];
                out.extend_from_slice(
                    &Rlp::List(vec![
                        Rlp::u64(t.chain_id),
                        rlp_u64(t.nonce),
                        rlp_u128(t.max_priority_fee_per_gas),
                        rlp_u128(t.max_fee_per_gas),
                        rlp_u64(t.gas_limit),
                        t.to.to_rlp(),
                        Rlp::u256(&t.value),
                        Rlp::Bytes(t.data.clone()),
                        access_list_rlp(&t.access_list),
                    ])
                    .encode(),
                );
                out
            }
        }
    }

    pub fn signing_hash(&self) -> [u8; 32] {
        keccak256(&self.signing_payload())
    }

    /// Encode a signed transaction.
    ///
    /// `v` is the ECDSA recovery parity (0 or 1). For legacy transactions with
    /// a chain id this becomes `35 + 2*chain_id + parity` (EIP-155); without a
    /// chain id it becomes `27 + parity`.
    pub fn encode_signed(&self, v: u8, r: &[u8; 32], s: &[u8; 32]) -> Vec<u8> {
        let rr = Rlp::u256_32(r);
        let ss = Rlp::u256_32(s);
        match self {
            Transaction::Legacy(t) => {
                let vid = match t.chain_id {
                    Some(cid) => 35 + 2 * cid + v as u64,
                    None => 27 + v as u64,
                };
                Rlp::List(vec![
                    rlp_u64(t.nonce),
                    rlp_u128(t.gas_price),
                    rlp_u64(t.gas_limit),
                    t.to.to_rlp(),
                    Rlp::u256(&t.value),
                    Rlp::Bytes(t.data.clone()),
                    Rlp::u64(vid),
                    rr,
                    ss,
                ])
                .encode()
            }
            Transaction::Eip2930(t) => {
                let mut out = vec![0x01u8];
                out.extend_from_slice(
                    &Rlp::List(vec![
                        Rlp::u64(t.chain_id),
                        rlp_u64(t.nonce),
                        rlp_u128(t.gas_price),
                        rlp_u64(t.gas_limit),
                        t.to.to_rlp(),
                        Rlp::u256(&t.value),
                        Rlp::Bytes(t.data.clone()),
                        access_list_rlp(&t.access_list),
                        Rlp::u64(v as u64),
                        rr,
                        ss,
                    ])
                    .encode(),
                );
                out
            }
            Transaction::Eip1559(t) => {
                let mut out = vec![0x02u8];
                out.extend_from_slice(
                    &Rlp::List(vec![
                        Rlp::u64(t.chain_id),
                        rlp_u64(t.nonce),
                        rlp_u128(t.max_priority_fee_per_gas),
                        rlp_u128(t.max_fee_per_gas),
                        rlp_u64(t.gas_limit),
                        t.to.to_rlp(),
                        Rlp::u256(&t.value),
                        Rlp::Bytes(t.data.clone()),
                        access_list_rlp(&t.access_list),
                        Rlp::u64(v as u64),
                        rr,
                        ss,
                    ])
                    .encode(),
                );
                out
            }
        }
    }
}

/// keccak hash of a raw signed transaction (the usual "transaction hash").
pub fn tx_hash(signed_raw: &[u8]) -> H256 {
    H256::from(keccak256(signed_raw))
}

/// Detect the transaction envelope type from a raw signed payload.
pub fn detect_tx_type(raw: &[u8]) -> &'static str {
    match raw.first() {
        Some(0x01) => "eip2930",
        Some(0x02) => "eip1559",
        _ => "legacy",
    }
}

/// Decode a typed (EIP-2718) signed transaction payload back into its RLP fields.
pub fn decode_typed_rlp_fields(raw: &[u8]) -> Option<Vec<Rlp>> {
    let body = match raw.first() {
        Some(0x01) | Some(0x02) => &raw[1..],
        _ => return None,
    };
    match crate::core::decode_rlp(body) {
        Ok(crate::core::Rlp::List(items)) => Some(items),
        _ => None,
    }
}

/// Convenience: build a U256 from its minimal-be representation.
pub fn u256_from_minimal_be(b: &[u8]) -> U256 {
    if b.is_empty() {
        return U256::zero();
    }
    let mut buf = [0u8; 32];
    let start = 32 - b.len();
    buf[start..].copy_from_slice(b);
    U256::from_big_endian(&buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_signing_payload_eip155() {
        let tx = Transaction::Legacy(LegacyTx {
            chain_id: Some(1),
            nonce: 9,
            gas_price: 20_000_000_000,
            gas_limit: 21_000,
            to: TxKind::Call(H160::from_slice(&[
                0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35, 0x35,
                0x35, 0x35, 0x35, 0x35, 0x35, 0x35,
            ])),
            value: U256::from(1_000_000_000_000_000_000u64),
            data: Vec::new(),
        });
        let payload = tx.signing_payload();
        assert_eq!(payload[0], 0xec);
        let h = tx.signing_hash();
        assert_eq!(h.len(), 32);
    }

    #[test]
    fn typed_prefixes() {
        let tx = Transaction::Eip1559(Eip1559Tx {
            chain_id: 1,
            nonce: 0,
            max_priority_fee_per_gas: 1,
            max_fee_per_gas: 2,
            gas_limit: 21_000,
            to: TxKind::Create,
            value: U256::zero(),
            data: vec![],
            access_list: vec![],
        });
        assert_eq!(tx.signing_payload()[0], 0x02);
        let signed = tx.encode_signed(1, &[0u8; 32], &[1u8; 32]);
        assert_eq!(signed[0], 0x02);
        assert_eq!(detect_tx_type(&signed), "eip1559");
        assert!(decode_typed_rlp_fields(&signed).is_some());
    }
}
