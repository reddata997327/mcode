//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/reference.rs`.
//! `server.reference`: reference inventory (local | git tagged union, minus
//! description/hidden). The mini server lists the location's instruction
//! and rules files.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const REFERENCE_GROUP_TAG: &str = "server.reference";

pub static REFERENCE_FILES: &[&str] = &[
    "MCODE.md",
    "AGENTS.md",
    "CLAUDE.md",
    ".mcode/instructions.md",
];

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let dir_ref = crate::location::request_ref(req);
    if let Err(resp) = crate::location::resolve(&dir_ref) {
        return resp;
    }
    match op {
        "reference.list" => {
            let mut out: Vec<J> = Vec::new();
            for name in REFERENCE_FILES {
                let full = std::path::PathBuf::from(&dir_ref.directory).join(name);
                if full.is_file() {
                    out.push(json::o(vec![
                        ("type", json::s("local")),
                        ("path", json::s(name)),
                    ]));
                }
            }
            // git references
            if std::path::PathBuf::from(&dir_ref.directory)
                .join(".git")
                .exists()
            {
                out.push(json::o(vec![
                    ("type", json::s("git")),
                    ("path", json::s(".git")),
                ]));
            }
            crate::location::response(&dir_ref.directory, J::Arr(out))
        }
        _ => Response::empty(404),
    }
}
