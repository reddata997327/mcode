//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/middleware/schema-error.rs`.
//! Decode/encode schema failures: 400 `InvalidRequestError` on decode,
//! 500 `UnknownError` with a fresh ref on response encode failure.

#![allow(dead_code)]

pub const REASON_LIMIT: usize = 1024;

/// `truncateReason`: append `"... (N more chars)"` past the limit.
pub fn truncate_reason(reason: &str) -> String {
    if reason.len() <= REASON_LIMIT {
        return reason.to_string();
    }
    let cut = REASON_LIMIT.saturating_sub(20);
    let truncated: String = reason[..cut].to_string();
    format!("{}... ({} more chars)", truncated, reason.len() - cut)
}

/// Request decoding failure -> log "schema rejection" + 400 InvalidRequestError.
pub fn invalid_request(reason: &str, field: Option<&str>) -> crate::httpd::Response {
    crate::note!(
        "schema rejection {{\"kind\":\"Body\",\"reason\":\"{}\"}}",
        truncate_reason(reason)
    );
    let mut pairs = vec![
        ("_tag", crate::json::s("InvalidRequestError")),
        ("message", crate::json::s(reason)),
    ];
    if let Some(f) = field {
        pairs.push(("field", crate::json::s(f)));
    }
    crate::httpd::Response::json_v(400, &crate::json::o(pairs))
}

/// Response ENCODING failure -> log + 500 `{_tag:"UnknownError", message, ref}`.
pub fn encode_failure(endpoint: &str, method: &str, path: &str) -> crate::httpd::Response {
    let ref_ = crate::request_tracing::err_ref();
    crate::note!(
        "failed to encode response {{\"ref\":\"{}\",\"kind\":\"ResponseHeaders\",\"endpoint\":\"{}\",\"route\":\"{} {}\"}}",
        ref_, endpoint, method, path
    );
    let body = crate::json::o(vec![
        ("_tag", crate::json::s("UnknownError")),
        (
            "message",
            crate::json::s("Server failed to encode its response. Check server logs for details."),
        ),
        ("ref", crate::json::s(&ref_)),
    ]);
    crate::httpd::Response::json_v(500, &body)
}
