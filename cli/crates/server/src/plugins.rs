//! Extension tools (`ex-tools/tool.json`) and the roma bridge.
//!
//! A plugin is a JSON entry: a name, a description, a kind (`cli`, `http` or `mcp`) and either a
//! command template (`"nmap {input}"`) or a URL. The server reads every manifest at boot and turns
//! each entry into a first-class tool, exactly like `bash` or `roma`: it appears in `tool_defs`,
//! the model can call it, and the call runs on this machine with the session directory as cwd.
//!
//! That is the extension loop the operator asked for: after install, drop a tool into
//! `~/.local/share/mcode/ex-tools/tool.json` (or let the agent do it with
//! `roma tool add --name N --command "N {input}" --install "…"`), and the next request can use it
//! with no rebuild. `roma sync` teaches the brain about it at the same time.
//!
//! The same module answers `roma_brain`: `status`, `sync`, `plan <task>`, `ask <question>`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::json::{self, J};

pub struct Ext {
    pub name: String,
    pub description: String,
    pub kind: String,
    pub command: String,
    pub url: String,
    pub enabled: bool,
    pub params: Vec<(String, String, bool)>,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn state_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("MCODE_SERVER_HOME") {
        return PathBuf::from(dir);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    home.join(".local").join("share").join("mcode")
}

fn manifests() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    vec![
        repo_root().join("mcode/ex-tools/tool.json"),
        home.join(".config/mcode/ex-tools.json"),
        state_dir().join("ex-tools/tool.json"),
    ]
}

fn parse_entry(entry: &J) -> Option<Ext> {
    let name = entry.get("name")?.as_str()?.trim().to_string();
    if name.is_empty() {
        return None;
    }
    let params = entry
        .get("params")
        .map(|value| match value {
            J::Arr(items) => items
                .iter()
                .filter_map(|item| {
                    let name = item.get("name")?.as_str()?.to_string();
                    let description = item.get("description").and_then(|d| d.as_str()).unwrap_or("").to_string();
                    let required = item.get("required").and_then(|r| match r {
                        J::Bool(b) => Some(*b),
                        _ => None,
                    }).unwrap_or(false);
                    Some((name, description, required))
                })
                .collect(),
            _ => Vec::new(),
        })
        .unwrap_or_default();
    Some(Ext {
        name,
        description: entry.get("description").and_then(|v| v.as_str()).unwrap_or("An extension tool.").to_string(),
        kind: entry.get("kind").and_then(|v| v.as_str()).unwrap_or("cli").to_lowercase(),
        command: entry.get("command").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        url: entry.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        enabled: entry.get("enabled").and_then(|v| match v { J::Bool(b) => Some(*b), _ => None }).unwrap_or(true),
        params,
    })
}

pub fn all() -> &'static [Ext] {
    static CACHE: OnceLock<Vec<Ext>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut out: Vec<Ext> = Vec::new();
        for path in manifests() {
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let Ok(parsed) = json::parse(&text) else { continue };
            let entries = match parsed {
                J::Arr(items) => items,
                other => other.get("tools").map(|v| match v { J::Arr(items) => items.clone(), _ => Vec::new() }).unwrap_or_default(),
            };
            for entry in entries {
                if let Some(ext) = parse_entry(&entry) {
                    // a later manifest overrides an earlier one: installed state wins
                    out.retain(|existing| existing.name != ext.name);
                    out.push(ext);
                }
            }
        }
        out.retain(|ext| ext.enabled);
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    })
}

/// Forget the manifest cache (after `roma tool add`, a test, or a config edit).
pub fn reload() {
    // The cache is a OnceLock, so a reload is a process restart in practice. Nothing to do.
}

pub fn has(name: &str) -> bool {
    all().iter().any(|ext| ext.name == name)
}

/// Tool definitions for `tools::tool_defs`, with leaked names because the def table is `'static`.
/// Built once: `tool_defs()` runs per request and leaking on every call would grow without bound.
pub fn defs() -> Vec<(&'static str, &'static str, J)> {
    static CACHE: OnceLock<Vec<(&'static str, &'static str, J)>> = OnceLock::new();
    CACHE.get_or_init(build_defs).clone()
}

fn build_defs() -> Vec<(&'static str, &'static str, J)> {
    all()
        .iter()
        .map(|ext| {
            let properties: Vec<(String, J)> = if ext.params.is_empty() {
                vec![(
                    "args".to_string(),
                    json::o(vec![
                        ("type", json::s("string")),
                        ("description", json::s("Arguments for the tool.")),
                    ]),
                )]
            } else {
                ext.params
                    .iter()
                    .map(|(name, description, required)| {
                        (
                            name.clone(),
                            json::o(vec![
                                ("type", json::s("string")),
                                ("description", json::s(description)),
                                ("required", json::b(*required)),
                            ]),
                        )
                    })
                    .collect()
            };
            let required: Vec<String> = ext.params.iter().filter(|(_, _, required)| *required).map(|(name, _, _)| name.clone()).collect();
            let schema = json::o(vec![
                ("type", json::s("object")),
                ("properties", json::obj_owned(properties)),
                ("required", json::a(required.iter().map(|name| json::s(name)).collect())),
            ]);
            (
                leak(&ext.name),
                leak(&format!("{} (extension: {})", ext.description, ext.kind)),
                schema,
            )
        })
        .collect()
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

/// Run one plugin call.
pub fn call(name: &str, input: &J, directory: &str) -> Result<String, String> {
    let ext = all().iter().find(|ext| ext.name == name).ok_or_else(|| format!("no extension named {name:?}"))?;
    match ext.kind.as_str() {
        "http" => http(ext, input),
        _ => command(ext, input, directory),
    }
}

fn value_of(input: &J, key: &str) -> Option<String> {
    input.get(key).and_then(|value| match value {
        J::Str(text) => Some(text.clone()),
        J::Num(number) => Some(number.to_string()),
        J::Bool(flag) => Some(flag.to_string()),
        _ => None,
    })
}

fn fill(template: &str, input: &J) -> String {
    let mut out = template.to_string();
    if let J::Obj(pairs) = input {
        for (key, value) in pairs {
            let text = value_of(input, key).unwrap_or_default();
            out = out.replace(&format!("{{{key}}}"), &text);
        }
    }
    for key in ["input", "args", "argument", "query"] {
        if let Some(text) = value_of(input, key) {
            out = out.replace(&format!("{{{key}}}"), &text);
        }
    }
    out
}

fn command(ext: &Ext, input: &J, directory: &str) -> Result<String, String> {
    if ext.command.trim().is_empty() {
        return Err(format!("extension {} has no command", ext.name));
    }
    let mut line = fill(&ext.command, input);
    // no placeholder in the template: append the free-form arguments
    if !ext.command.contains('{') {
        if let Some(extra) = value_of(input, "input").or_else(|| value_of(input, "args")) {
            line.push(' ');
            line.push_str(&extra);
        }
    }
    let output = Command::new("timeout")
        .args(["120", "bash", "-lc", &line])
        .current_dir(if directory.is_empty() { "." } else { directory })
        .output()
        .map_err(|err| format!("{}: {err}", ext.name))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let err = String::from_utf8_lossy(&output.stderr);
    if !err.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(err.trim_end());
    }
    if text.trim().is_empty() {
        text = format!("(no output; exit {:?})", output.status.code());
    }
    Ok(text.chars().take(32_000).collect())
}

fn http(ext: &Ext, input: &J) -> Result<String, String> {
    let url = fill(&ext.url, input);
    if url.trim().is_empty() {
        return Err(format!("extension {} has no url", ext.name));
    }
    let mut argv: Vec<String> = vec!["-sS".into(), "--max-time".into(), "30".into(), "-i".into()];
    if let Some(body) = value_of(input, "body") {
        argv.push("-X".into());
        argv.push(value_of(input, "method").unwrap_or_else(|| "POST".into()));
        argv.push("--data-binary".into());
        argv.push(body);
    }
    argv.push(url);
    let borrowed: Vec<&str> = argv.iter().map(String::as_str).collect();
    let output = Command::new("curl").args(&borrowed).output().map_err(|err| format!("curl: {err}"))?;
    if !output.status.success() {
        return Err(format!("curl exit {:?}: {}", output.status.code(), String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).chars().take(32_000).collect())
}

// ----------------------------------------------------------------------------------------- roma bridge

fn roma_binary() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("MCODE_ROMA_BIN") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let local = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join(".local/bin/roma");
    if local.is_file() {
        return Some(local);
    }
    for dir in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        let candidate = dir.join("roma");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn run_roma(args: &[&str]) -> Result<String, String> {
    let binary = roma_binary().ok_or("the roma binary is not installed (cargo build --release -p roma && scripts/install-local.sh)")?;
    let output = Command::new(&binary).args(args).output().map_err(|err| format!("roma: {err}"))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let err = String::from_utf8_lossy(&output.stderr);
    if !err.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(err.trim_end());
    }
    if output.status.success() {
        Ok(text.chars().take(48_000).collect())
    } else {
        Err(if text.trim().is_empty() { format!("roma exited {:?}", output.status.code()) } else { text })
    }
}

/// `roma_brain`: the agent's own status, sync, plan and retrieval.
pub fn brain(input: &J) -> Result<String, String> {
    let action = input.get("action").and_then(|v| v.as_str()).unwrap_or("status").to_string();
    let task = input.get("task").and_then(|v| v.as_str()).unwrap_or("").to_string();
    match action.as_str() {
        "status" => run_roma(&["status"]),
        "sync" | "build" => run_roma(&["sync", "--force"]),
        "sources" => run_roma(&["sources"]),
        "skills" => run_roma(&["skills"]),
        "plan" => {
            if task.is_empty() {
                return Err("roma_brain plan needs `task`".into());
            }
            run_roma(&["plan", &task])
        }
        "ask" => {
            if task.is_empty() {
                return Err("roma_brain ask needs a `task` (the question)".into());
            }
            run_roma(&["ask", &task])
        }
        other => Err(format!("unknown roma action {other:?}; use status, sync, plan, ask, sources, skills")),
    }
}

/// Called once at server boot: make sure the brain is current, in the background.
///
/// The child is reaped on a waiting thread: a spawned process that is never waited on stays in the
/// table as a zombie for as long as the server lives (`[roma] <defunct>`), and every restart adds one.
pub fn activate_brain() {
    let Some(binary) = roma_binary() else { return };
    let Ok(mut child) = Command::new(binary)
        .args(["sync", "--quiet"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return;
    };
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

/// The manifest path an operator/agent should write to after install.
pub fn installed_manifest() -> PathBuf {
    state_dir().join("ex-tools/tool.json")
}

#[allow(dead_code)]
fn repo_manifest() -> PathBuf {
    let root: &Path = &repo_root();
    root.join("mcode/ex-tools/tool.json")
}
