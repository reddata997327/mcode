//! Rust counterpart of the TypeScript module
//! `mcode/packages/server/src/middleware/defect-response.rs`.
//! Global router middleware: replaces empty 500 responses with an
//! `UnknownError` JSON body `{message, ref}`.

#![allow(dead_code)]

use crate::httpd::{Request, Response};
use crate::json;
use crate::request_tracing;

/// Defects (unhandled failures) become a 500 `UnknownError` with a fresh
/// `err_XXXXXXXX` reference; the original cause stays in the logs.
pub fn defect_response(
    request: &Request,
    trace: &request_tracing::Trace,
    cause: Option<&str>,
) -> Response {
    let message = cause.map(|c| c.to_string()).unwrap_or_else(|| {
        "Server failed to handle the request. Check server logs for details.".to_string()
    });
    let body = json::o(vec![
        ("_tag", json::s("UnknownError")),
        ("message", json::s(&message)),
        ("ref", json::s(&trace.ref_)),
    ]);
    crate::note!(
        "request failed {{\"ref\":\"{}\",\"route\":\"{} {}\"}}",
        trace.ref_,
        request.method,
        request.path
    );
    Response::json_v(500, &body)
}

/// `StorageFailure.message(cause)` parity: surface io error strings.
pub fn storage_failure_message(err: &std::io::Error) -> String {
    format!("storage failure: {}", err)
}
