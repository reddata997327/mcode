//! Rust counterpart of the TypeScript module `mcode/packages/server/src/request-tracing.rs`.
//! Each request gets its own trace root (`withoutParentSpan`): the mini server
//! materializes this as a fresh `err_XXXXXXXX` reference pool per request.

#![allow(dead_code)]

use crate::json;

/// `ref = "err_" + crypto.randomUUID().slice(0, 8)` — defect reference ids
/// used by middleware/defect-response and middleware/schema-error.
pub fn err_ref() -> String {
    format!("err_{}", random_hex(8))
}

pub fn random_hex(len: usize) -> String {
    // xorshift seeded from time + address entropy (std-only).
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64 ^ d.as_secs())
        .unwrap_or(0x9E3779B97F4A7C15)
        ^ (&err_ref as *const _ as u64);
    let mut x = seed | 1;
    let mut out = String::with_capacity(len);
    for _ in 0..len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push_str(&format!("{:x}", (x >> 8) & 0xF));
    }
    out
}

/// Per-request trace context handed through the middleware chain.
#[derive(Debug, Clone)]
pub struct Trace {
    pub ref_: String,
    pub route: String,
}

impl Trace {
    pub fn new(method: &str, url: &str) -> Trace {
        Trace {
            ref_: err_ref(),
            route: format!("{} {}", method, url),
        }
    }
}

/// `json::J` helpers used by tracing logs are provided by the json module.
pub fn log_request_failed(trace: &Trace) {
    crate::note!(
        "request failed {{\"ref\":\"{}\",\"route\":\"{}\"}}",
        trace.ref_,
        trace.route
    );
}

pub fn _assert_exports() {
    let _ = json::to_string(&json::J::Null);
}
