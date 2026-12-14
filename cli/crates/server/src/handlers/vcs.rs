//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/vcs.rs`.
//! `server.vcs`: git-backed version control — init/get/base/status/branch/
//! diff, driven by the real `git` CLI when present.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const VCS_GROUP_TAG: &str = "server.vcs";

fn git(directory: &str, args: &[&str]) -> Option<(bool, String)> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(directory)
        .output()
        .ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    ))
}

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
    let dir = dir_ref.directory.clone();
    let is_repo = std::path::PathBuf::from(&dir).join(".git").exists();
    match op {
        "vcs.init" => {
            if is_repo {
                return Response::json(
                    409,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("ConflictError")),
                        ("message", json::s("Project already has version control")),
                    ])),
                );
            }
            let provider = req
                .query
                .get("provider")
                .map(|s| s.as_str())
                .unwrap_or("git");
            if provider != "git" {
                return crate::middleware::schema_error::invalid_request(
                    &format!("Unknown provider: {}", provider),
                    Some("provider"),
                );
            }
            match git(&dir, &["init"]) {
                Some((true, _)) => Response::empty(204),
                Some((false, e)) => Response::json(
                    503,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("ServiceUnavailableError")),
                        (
                            "message",
                            json::s(format!("VCS initialization failed: {}", e.trim())),
                        ),
                    ])),
                ),
                None => Response::json(
                    503,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("ServiceUnavailableError")),
                        (
                            "message",
                            json::s("VCS initialization failed: git not available"),
                        ),
                    ])),
                ),
            }
        }
        "vcs.get" => {
            // VcsInfo: `{provider, branch}` — branch is required by the client.
            let info = if is_repo {
                let current = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"])
                    .filter(|(ok, _)| *ok)
                    .map(|(_, out)| out.trim().to_string())
                    .filter(|s| !s.is_empty());
                let mut branch = json::o(vec![]);
                if let Some(name) = &current {
                    branch.set("current", json::s(name));
                }
                json::o(vec![("provider", json::s("git")), ("branch", branch)])
            } else {
                json::o(vec![
                    ("provider", json::s("none")),
                    ("branch", json::o(vec![])),
                ])
            };
            crate::location::response(&dir, info)
        }
        "vcs.base" => {
            if !is_repo {
                return crate::location::response(&dir, J::Null);
            }
            let base = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"])
                .filter(|(ok, _)| *ok)
                .map(|(_, out)| out.trim().to_string());
            crate::location::response(
                &dir,
                match base {
                    Some(branch) => json::o(vec![
                        ("branch", json::s(&branch)),
                        (
                            "commit",
                            json::s(
                                &git(&dir, &["rev-parse", "HEAD"])
                                    .map(|(_, o)| o.trim().to_string())
                                    .unwrap_or_default(),
                            ),
                        ),
                    ]),
                    None => J::Null,
                },
            )
        }
        "vcs.status" => {
            if !is_repo {
                return crate::location::response(&dir, json::a(vec![]));
            }
            let mut out: Vec<J> = Vec::new();
            if let Some((ok, porcelain)) = git(&dir, &["status", "--porcelain"]) {
                if ok {
                    for line in porcelain.lines() {
                        if line.len() < 4 {
                            continue;
                        }
                        let status = line[..2].to_string();
                        let path = line[3..].to_string();
                        out.push(json::o(vec![
                            ("path", json::s(&path)),
                            ("status", json::s(&status)),
                        ]));
                    }
                }
            }
            crate::location::response(&dir, J::Arr(out))
        }
        "vcs.branch.list" => {
            if !is_repo {
                return crate::location::response(
                    &dir,
                    json::o(vec![("branches", json::a(vec![])), ("current", J::Null)]),
                );
            }
            let search = req
                .query
                .get("search")
                .cloned()
                .unwrap_or_default()
                .to_lowercase();
            let limit = req
                .query
                .get("limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(50)
                .max(1);
            let mut branches: Vec<J> = Vec::new();
            if let Some((ok, out)) = git(&dir, &["branch", "--format=%(refname:short)"]) {
                if ok {
                    for b in out.lines().filter(|l| !l.is_empty()) {
                        if search.is_empty() || b.to_lowercase().contains(&search) {
                            branches.push(json::s(b));
                        }
                        if branches.len() >= limit {
                            break;
                        }
                    }
                }
            }
            let current = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"])
                .map(|(_, o)| o.trim().to_string())
                .unwrap_or_default();
            crate::location::response(
                &dir,
                json::o(vec![
                    ("branches", J::Arr(branches)),
                    ("current", json::s(&current)),
                ]),
            )
        }
        "vcs.diff" => {
            if !is_repo {
                return crate::location::response(&dir, json::a(vec![]));
            }
            let mode = req
                .query
                .get("mode")
                .map(|s| s.as_str())
                .unwrap_or("working");
            let args: Vec<&str> = match mode {
                "committed" => vec!["diff", "HEAD~1", "--unified=0"],
                "branch" => vec!["diff", "--unified=0"],
                _ => vec!["diff", "--unified=0"],
            };
            let diff = git(&dir, &args).map(|(_, out)| out).unwrap_or_default();
            crate::location::response(
                &dir,
                json::a(vec![json::o(vec![
                    ("mode", json::s(mode)),
                    ("diff", json::s(&diff)),
                ])]),
            )
        }
        _ => Response::empty(404),
    }
}
