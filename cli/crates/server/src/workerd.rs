//! Rust counterpart of the TypeScript module `mcode/packages/server/src/workerd.rs`.
//! The workerd / Cloudflare Durable Object runtime profile: builds the same
//! routes with workerd-specific replacements (Durable Object storage,
//! alarms, WebSocket hibernation). None of that is portable to std-only
//! Rust — this module documents the profile and gates its handler.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

/// TAG of the workerd machine-link hibernation attachment.
pub const WORKERD_TAG: &str = "mcode-machine-link";

/// `serverOptions(options)` — the workerd profile overrides:
/// fs.filewatcher off, events.persist forced on, config injected as content.
pub fn profile_options() -> &'static str {
    "fs.filewatcher:false; events.persist:true; config injected as content; models.fetch:false unless overridden"
}

/// The workerd handler object: machine-link upgrade + routes + alarm()
/// (`workspace.suspendIdle`). std-only Rust cannot provide the Durable
/// Object runtime, so the profile answers typed unsupported.
pub fn handler() -> crate::httpd::Response {
    crate::httpd::Response::json(
        501,
        crate::json::to_string(&crate::json::o(vec![
            ("_tag", crate::json::s("UnknownError")),
            (
                "message",
                crate::json::s("The workerd runtime profile requires Durable Object storage, alarms and WebSocket hibernation; not available in the std-only mini server"),
            ),
        ])),
    )
}

/// `alarm()` parity: suspend idle workspaces (no-op without the runtime).
pub fn alarm() {}
