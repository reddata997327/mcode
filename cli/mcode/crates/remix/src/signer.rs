//! rr-signer — secp256k1 signing module (requested explicitly).
//!
//! Built on the pure-Rust `k256` crate:
//! - key generation / import / export
//! - ECDSA sign + verify over keccak256 hashes
//! - public-key recovery (ecrecover semantics)
//! - keccak-based Ethereum address derivation
//! - signing of full transactions (legacy EIP-155, EIP-2930, EIP-1559)
//! - `personal_sign`-style message signatures (`\x19Ethereum Signed Message:`)

use crate::core::{hex_to_bytes, keccak256, CoreError};
use crate::tx::Transaction;
use k256::ecdsa::signature::hazmat::PrehashVerifier;
use k256::ecdsa::{RecoveryId, Signature, SigningKey, VerifyingKey};
use primitive_types::H160;
use rand_core::OsRng;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SignerError {
    #[error("secp256k1 error: {0}")]
    Secp256k1(String),
    #[error("key error: {0}")]
    Key(String),
    #[error("core: {0}")]
    Core(#[from] CoreError),
}

pub type Result<T> = std::result::Result<T, SignerError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SigPacked {
    pub r: [u8; 32],
    pub s: [u8; 32],
    /// ECDSA recovery parity: 0 or 1 (Ethereum "v" is derived from this).
    pub parity: u8,
}

pub struct Wallet {
    sk: SigningKey,
}

impl std::fmt::Debug for Wallet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never print the private key.
        write!(f, "Wallet({:#x})", self.address())
    }
}

impl Wallet {
    /// Generate a cryptographically random key.
    pub fn random() -> Wallet {
        Wallet {
            sk: SigningKey::random(&mut OsRng),
        }
    }

    pub fn from_bytes(b: &[u8]) -> Result<Wallet> {
        if b.len() != 32 {
            return Err(SignerError::Key(format!(
                "private key must be 32 bytes, got {}",
                b.len()
            )));
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(b);
        let sk = SigningKey::from_bytes((&arr).into())
            .map_err(|e| SignerError::Key(format!("invalid private key: {e}")))?;
        Ok(Wallet { sk })
    }

    pub fn from_hex(hexkey: &str) -> Result<Wallet> {
        let b = hex_to_bytes(hexkey)?;
        Self::from_bytes(&b)
    }

    /// Raw 32-byte secret (handle with care — never log it).
    pub fn secret_bytes(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        out.copy_from_slice(&self.sk.to_bytes());
        out
    }

    pub fn to_hex(&self) -> String {
        hex::encode(self.secret_bytes())
    }

    pub fn address(&self) -> H160 {
        address_from_verifying_key(self.sk.verifying_key())
    }

    /// Uncompressed public key, 65 bytes (0x04 || X || Y).
    pub fn public_key(&self) -> [u8; 65] {
        let p = self.sk.verifying_key().to_encoded_point(false);
        let mut out = [0u8; 65];
        out.copy_from_slice(p.as_bytes());
        out
    }

    /// Sign a 32-byte hash; returns (r, s, parity).
    pub fn sign_hash(&self, hash: &[u8; 32]) -> Result<SigPacked> {
        let (sig, recid) = self
            .sk
            .sign_prehash_recoverable(hash)
            .map_err(|e| SignerError::Secp256k1(e.to_string()))?;
        if recid.is_x_reduced() {
            // Extremely rare (probability ~2^-128); EVM legacy recovery id
            // cannot express it, so refuse rather than produce a bad signature.
            return Err(SignerError::Secp256k1(
                "x-coordinate overflow during signing".into(),
            ));
        }
        let raw = sig.to_bytes();
        let mut r = [0u8; 32];
        let mut s = [0u8; 32];
        r.copy_from_slice(&raw[0..32]);
        s.copy_from_slice(&raw[32..64]);
        Ok(SigPacked {
            r,
            s,
            parity: recid.is_y_odd() as u8,
        })
    }

    /// Verify a 32-byte hash against a 64-byte (r||s) signature and an
    /// uncompressed 65-byte public key.
    pub fn verify_hash_with_pubkey(
        hash: &[u8; 32],
        r: &[u8; 32],
        s: &[u8; 32],
        pub65: &[u8],
    ) -> Result<bool> {
        let mut buf = [0u8; 64];
        buf[..32].copy_from_slice(r);
        buf[32..].copy_from_slice(s);
        let sig = Signature::from_slice(&buf)
            .map_err(|e| SignerError::Secp256k1(format!("bad signature: {e}")))?;
        let vk = VerifyingKey::from_sec1_bytes(pub65)
            .map_err(|e| SignerError::Key(format!("bad public key: {e}")))?;
        Ok(vk.verify_prehash(hash, &sig).is_ok())
    }

    /// Verify by recovering: the signature is valid iff the recovered
    /// address matches the expected signer address.
    pub fn verify_hash_for_address(
        hash: &[u8; 32],
        sig65: &[u8; 65],
        expected: &H160,
    ) -> Result<bool> {
        match Self::recover_from_sig65(hash, sig65) {
            Ok(a) => Ok(&a == expected),
            Err(_) => Ok(false),
        }
    }

    /// Recover the signer address from (hash, r, s, parity).
    pub fn recover(hash: &[u8; 32], r: &[u8; 32], s: &[u8; 32], parity: u8) -> Result<H160> {
        let mut buf = [0u8; 64];
        buf[..32].copy_from_slice(r);
        buf[32..].copy_from_slice(s);
        let sig = Signature::from_slice(&buf)
            .map_err(|e| SignerError::Secp256k1(format!("bad signature: {e}")))?;
        let recid = RecoveryId::new(parity == 1, false);
        let vk = VerifyingKey::recover_from_prehash(hash, &sig, recid)
            .map_err(|e| SignerError::Secp256k1(format!("recovery failed: {e}")))?;
        Ok(address_from_verifying_key(&vk))
    }

    /// Recover from a 65-byte signature whose last byte is v (0/1 or 27/28).
    pub fn recover_from_sig65(hash: &[u8; 32], sig65: &[u8; 65]) -> Result<H160> {
        let v = sig65[64];
        let parity = match v {
            0 | 1 => v,
            27 | 28 => v - 27,
            other => {
                return Err(SignerError::Key(format!(
                    "invalid recovery id byte: {other}"
                )))
            }
        };
        let mut r = [0u8; 32];
        let mut s = [0u8; 32];
        r.copy_from_slice(&sig65[0..32]);
        s.copy_from_slice(&sig65[32..64]);
        Self::recover(hash, &r, &s, parity)
    }

    /// Sign a full transaction and return the raw broadcastable payload.
    pub fn sign_transaction(&self, tx: &Transaction) -> Result<Vec<u8>> {
        let hash = tx.signing_hash();
        let SigPacked { r, s, parity } = self.sign_hash(&hash)?;
        Ok(tx.encode_signed(parity, &r, &s))
    }

    /// `personal_sign` semantics: keccak("\x19Ethereum Signed Message:\n" + len + msg).
    /// Returns a 65-byte signature with v in {27, 28}.
    pub fn sign_message(&self, msg: &[u8]) -> Result<[u8; 65]> {
        let hash = eth_message_hash(msg);
        let SigPacked { r, s, parity } = self.sign_hash(&hash)?;
        let mut out = [0u8; 65];
        out[..32].copy_from_slice(&r);
        out[32..64].copy_from_slice(&s);
        out[64] = 27 + parity;
        Ok(out)
    }

    /// Verify a `personal_sign`-style 65-byte signature against a message.
    pub fn recover_message(msg: &[u8], sig65: &[u8; 65]) -> Result<H160> {
        let hash = eth_message_hash(msg);
        Self::recover_from_sig65(&hash, sig65)
    }
}

pub fn eth_message_hash(msg: &[u8]) -> [u8; 32] {
    let prefix = format!("\x19Ethereum Signed Message:\n{}", msg.len());
    let mut buf = Vec::with_capacity(prefix.len() + msg.len());
    buf.extend_from_slice(prefix.as_bytes());
    buf.extend_from_slice(msg);
    keccak256(&buf)
}

pub fn address_from_pubkey(pub65: &[u8]) -> Result<H160> {
    if pub65.len() != 65 || pub65[0] != 0x04 {
        return Err(SignerError::Key(
            "expected uncompressed 65-byte public key".into(),
        ));
    }
    let h = keccak256(&pub65[1..]);
    Ok(H160::from_slice(&h[12..]))
}

fn address_from_verifying_key(vk: &VerifyingKey) -> H160 {
    let p = vk.to_encoded_point(false);
    let h = keccak256(&p.as_bytes()[1..]);
    H160::from_slice(&h[12..])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tx::{LegacyTx, TxKind};
    use primitive_types::U256;

    const EIP155_KEY: &str = "0x4646464646464646464646464646464646464646464646464646464646464646";

    /// The canonical EIP-155 signing example.
    #[test]
    fn eip155_exact_signature_bytes() {
        let wallet = Wallet::from_hex(EIP155_KEY).unwrap();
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
        let raw = wallet.sign_transaction(&tx).unwrap();
        assert_eq!(
            crate::core::bytes_to_hex(&raw),
            "f86c098504a817c800825208943535353535353535353535353535353535353535880de0b6b3a76400008025a028ef61340bd939bc2195fe537567866003e1a15d3c71ff63e1590620aa636276a067cbe9d8997f761aecb703304b3800ccf555c9f3dc64214b297fb1966a3b6d83"
        );
    }

    /// Private key 0x...01 derives the well-known address 0x7E5F...5Bdf.
    #[test]
    fn address_from_key_one() {
        let mut key = [0u8; 32];
        key[31] = 1;
        let w = Wallet::from_bytes(&key).unwrap();
        assert_eq!(
            crate::core::to_checksum_address(&w.address()),
            "0x7E5F4552091A69125d5DfCb7b8C2659029395Bdf"
        );
    }

    #[test]
    fn sign_recover_message_roundtrip() {
        let w = Wallet::random();
        let sig = w.sign_message(b"hello remix-rust").unwrap();
        let recovered = Wallet::recover_message(b"hello remix-rust", &sig).unwrap();
        assert_eq!(recovered, w.address());
    }

    #[test]
    fn tx_hash_recover_roundtrip() {
        let w = Wallet::random();
        let tx = Transaction::Legacy(LegacyTx {
            chain_id: Some(1),
            nonce: 0,
            gas_price: 1_000_000_000,
            gas_limit: 21_000,
            to: TxKind::Call(H160::from_low_u64_be(1)),
            value: U256::one(),
            data: vec![0xde, 0xad],
        });
        let raw = w.sign_transaction(&tx).unwrap();
        let hash = tx.signing_hash();
        // recover from the raw payload: r,s,v are the last 65 bytes (legacy rlp)
        let dec = crate::core::decode_rlp(&raw).unwrap();
        if let crate::core::Rlp::List(items) = dec {
            let v = match &items[6] {
                crate::core::Rlp::Bytes(b) => b[0],
                _ => panic!(),
            };
            let parity = if v >= 35 { (v - 35) % 2 } else { v - 27 };
            let r: [u8; 32] = match &items[7] {
                crate::core::Rlp::Bytes(b) => {
                    let mut o = [0u8; 32];
                    o[32 - b.len()..].copy_from_slice(b);
                    o
                }
                _ => panic!(),
            };
            let s: [u8; 32] = match &items[8] {
                crate::core::Rlp::Bytes(b) => {
                    let mut o = [0u8; 32];
                    o[32 - b.len()..].copy_from_slice(b);
                    o
                }
                _ => panic!(),
            };
            let recovered = Wallet::recover(&hash, &r, &s, parity).unwrap();
            assert_eq!(recovered, w.address());
        } else {
            panic!("expected rlp list");
        }
    }
}
