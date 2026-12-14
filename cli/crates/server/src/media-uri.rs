//! Rust counterpart of the TypeScript module `mcode/packages/server/src/media-uri.rs`.
//! `wantsMediaRefs(request)`: detect the experimental-media-uri capability.

#![allow(dead_code)]

use crate::httpd::Request;

pub const CAPABILITIES_HEADER: &str = "x-mcode-capabilities";
pub const MEDIA_URI_CAPABILITY: &str = "experimental-media-uri";

/// True iff the capabilities header contains the comma-token
/// (trimmed, lowercased) `experimental-media-uri`.
pub fn wants_media_refs(request: &Request) -> bool {
    match request.header(CAPABILITIES_HEADER) {
        Some(raw) => raw
            .split(',')
            .any(|t| t.trim().to_ascii_lowercase() == MEDIA_URI_CAPABILITY),
        None => false,
    }
}
