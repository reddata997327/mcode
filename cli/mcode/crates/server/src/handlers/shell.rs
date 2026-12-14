//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers/shell.rs`.
//! `server.shell`: run captured shell commands via std::process::Command
//! (the process.rs spawn stand-in), list/get/output of captured runs.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

pub const SHELL_GROUP_TAG: &str = "server.shell";

/// `run_captured`: run a command through /bin/sh with a timeout, capturing
/// stdout+stderr. Returns (exit_ok, output).
pub fn run_captured(command: &str, timeout_secs: u64) -> (bool, String) {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
    let child = std::process::Command::new(shell)
        .arg("-c")
        .arg(command)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    match child {
        Ok(mut c) => {
            // bounded wait: poll with try_wait up to the timeout
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(timeout_secs);
            loop {
                match c.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => {
                        if std::time::Instant::now() >= deadline {
                            let _ = c.kill();
                            let _ = c.wait();
                            return (false, "[timed out]".to_string());
                        }
                        std::thread::sleep(std::time::Duration::from_millis(50));
                    }
                    Err(_) => return (false, "[spawn error]".to_string()),
                }
            }
            let out = match c.wait_with_output() {
                Ok(o) => {
                    let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
                    let err = String::from_utf8_lossy(&o.stderr).into_owned();
                    if !err.is_empty() {
                        s.push_str(&err);
                    }
                    s
                }
                Err(_) => String::new(),
            };
            (true, out)
        }
        Err(_) => (false, "[spawn failed]".to_string()),
    }
}

fn shell_not_found(id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ShellNotFoundError")),
            (
                "message",
                json::s(format!("Shell command not found: {}", id)),
            ),
        ])),
    )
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
    let id = params
        .iter()
        .find(|(k, _)| k == "id")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    match op {
        "shell.list" => {
            // exited commands are excluded from the listing
            let shells = state.shells.lock().unwrap();
            let mut out: Vec<J> = Vec::new();
            for (sid, doc) in shells.iter() {
                if doc.get("exit").and_then(|v| v.as_f64()) == Some(0.0) {
                    // keep completed-with-success shells out of the live list
                    continue;
                }
                let mut d = doc.clone();
                d.set("id", json::s(sid));
                out.push(d);
            }
            drop(shells);
            crate::location::response(&dir_ref.directory, J::Arr(out))
        }
        "shell.create" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let command = body
                .get("command")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if command.is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "command is required",
                    Some("command"),
                );
            }
            let cwd = body
                .get("cwd")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| dir_ref.directory.clone());
            let shell_id = json::id("shl");
            let (ok, output) = run_captured(&command, 30);
            let doc = json::o(vec![
                ("id", json::s(&shell_id)),
                ("command", json::s(&command)),
                ("cwd", json::s(&cwd)),
                ("exit", json::n(if ok { 0.0 } else { 1.0 })),
                ("time_created", json::n(json::now_ms())),
            ]);
            state
                .shells
                .lock()
                .unwrap()
                .insert(shell_id.clone(), doc.clone());
            crate::location::response(&dir_ref.directory, doc)
        }
        "shell.get" => {
            let shells = state.shells.lock().unwrap();
            match shells.get(&id) {
                Some(doc) => {
                    let mut d = doc.clone();
                    d.set("id", json::s(&id));
                    crate::location::response(&dir_ref.directory, d)
                }
                None => shell_not_found(&id),
            }
        }
        "shell.output" => {
            let shells = state.shells.lock().unwrap();
            match shells.get(&id) {
                Some(doc) => {
                    let output = doc
                        .get("output")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    // paged output: offset/limit query params
                    let offset = req
                        .query
                        .get("offset")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(0);
                    let limit = req
                        .query
                        .get("limit")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(4000);
                    let page: String = output.chars().skip(offset).take(limit).collect();
                    crate::location::response(
                        &dir_ref.directory,
                        json::o(vec![
                            ("output", json::s(&page)),
                            ("offset", json::n(offset as f64)),
                            ("limit", json::n(limit as f64)),
                        ]),
                    )
                }
                None => shell_not_found(&id),
            }
        }
        _ => Response::empty(404),
    }
}
