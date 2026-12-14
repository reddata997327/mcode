//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/worktree.rs`.
//! `server.worktree`: worktree list/create/remove/refresh with the
//! WorktreeError message catalog (real `git worktree` when available).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const WORKTREE_GROUP_TAG: &str = "server.worktree";

fn project_not_found(project_id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ProjectNotFoundError")),
            (
                "message",
                json::s(format!("Project not found: {}", project_id)),
            ),
        ])),
    )
}

fn worktree_error(message: &str, force_required: bool) -> Response {
    let body = json::o(vec![
        ("_tag", json::s("WorktreeError")),
        ("message", json::s(message)),
        ("forceRequired", json::b(force_required)),
    ]);
    Response::json_v(400, &body)
}

fn git_in(directory: &str, args: &[&str]) -> Option<(bool, String)> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(directory)
        .output()
        .ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "worktree.list" => {
            let project_id = req.query.get("projectID").cloned().unwrap_or_default();
            if project_id.is_empty() {
                return project_not_found("");
            }
            if !std::path::PathBuf::from(&project_id).join(".git").exists() {
                return project_not_found(&project_id);
            }
            let mut worktrees: Vec<J> = Vec::new();
            if let Some((ok, out)) = git_in(&project_id, &["worktree", "list", "--porcelain"]) {
                if ok {
                    let mut current: Vec<(String, String)> = Vec::new();
                    for line in out.lines() {
                        if let Some(path) = line.strip_prefix("worktree ") {
                            if !current.is_empty() {
                                worktrees.push(make_wt(&current));
                                current.clear();
                            }
                            current.push(("path".into(), path.to_string()));
                        } else if let Some(head) = line.strip_prefix("HEAD ") {
                            current.push(("head".into(), head.to_string()));
                        } else if let Some(branch) = line.strip_prefix("branch ") {
                            current.push(("branch".into(), branch.to_string()));
                        }
                    }
                    if !current.is_empty() {
                        worktrees.push(make_wt(&current));
                    }
                }
            }
            Response::json_v(200, &json::o(vec![("data", J::Arr(worktrees))]))
        }
        "worktree.create" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let project_id = body
                .get("projectID")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if project_id.is_empty() {
                return project_not_found("");
            }
            let source = body
                .get("directory")
                .and_then(|v| v.as_str())
                .unwrap_or(&project_id)
                .to_string();
            let destination = body
                .get("destination")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if source.is_empty() || !std::path::PathBuf::from(&source).join(".git").exists() {
                return worktree_error(
                    &format!("Cannot create a worktree from {}: it is not a checkout of this project that supports worktrees, such as a git repository", source),
                    false,
                );
            }
            if destination.is_empty() {
                return worktree_error(
                    &format!("Worktree directory unavailable: {}", destination),
                    false,
                );
            }
            if std::path::PathBuf::from(&destination).exists() {
                let force = body.get("force").and_then(|v| v.as_bool()).unwrap_or(false);
                if !force {
                    return worktree_error(
                        &format!("Worktree destination already exists: {}", destination),
                        true,
                    );
                }
            }
            let branch = body
                .get("branch")
                .and_then(|v| v.as_str())
                .unwrap_or("worktree")
                .to_string();
            match git_in(&source, &["worktree", "add", &destination, "-b", &branch]) {
                Some((true, _)) => {
                    let doc = json::o(vec![
                        ("path", json::s(&destination)),
                        ("branch", json::s(&branch)),
                        ("projectID", json::s(&project_id)),
                    ]);
                    Response::json_v(200, &doc)
                }
                Some((false, out)) => worktree_error(
                    &format!("Worktree strategy unavailable: {}", out.trim()),
                    false,
                ),
                None => worktree_error("Worktree strategy unavailable: git not available", false),
            }
        }
        "worktree.remove" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let project_id = body
                .get("projectID")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if project_id.is_empty() {
                return project_not_found("");
            }
            let directory = body
                .get("directory")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            match git_in(&project_id, &["worktree", "remove", &directory]) {
                Some((true, _)) => Response::empty(204),
                Some((false, out)) => worktree_error(
                    &format!("Worktree directory unavailable: {}", out.trim()),
                    false,
                ),
                None => worktree_error("Worktree directory unavailable: git not available", false),
            }
        }
        "worktree.refresh" => Response::empty(204),
        _ => Response::empty(404),
    }
}

fn make_wt(pairs: &[(String, String)]) -> J {
    let get = |k: &str| {
        pairs
            .iter()
            .find(|(pk, _)| pk == k)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    json::o(vec![
        ("path", json::s(&get("path"))),
        ("branch", json::s(&get("branch"))),
        ("head", json::s(&get("head"))),
    ])
}
