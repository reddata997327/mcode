//! Digests from `ring` (the same `ring` that TLS links), as lowercase hex.

use ring::digest;

pub fn sha256_hex(data: &[u8]) -> String {
    digest::digest(&digest::SHA256, data)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
