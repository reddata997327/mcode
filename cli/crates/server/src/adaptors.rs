//! Native adaptors for the vendored workspaces: `crates/clonecraft`,
//! `crates/craft-anything`,
//! `crates/rea-rust`, `crates/roxbrowser` and `crates/evilginx2`.
//!
//! Each is its own project (Rust workspace or Go module) with its own dependency graph, so the
//! std-only server does not link them. Each tool runs its workspace binary (the same pattern as
//! `remix` and `xampp`) and returns the combined output, so the agent drives the real tool instead
//! of an MCP shim.
//!
//! - `clonecraft` runs `clonecraft <args...>` (record, mirror, serve, snapshot, watch, diff, mask,
//!   status).
//! - `craft_anything` runs `craft-anything-cli <args...>`; every Craft Anything tool is a
//!   subcommand, and `commands` lists them.
//! - `rea` lists or inspects the frozen catalog embedded from its workspace and runs
//!   `rea call <tool> --args '<json>' --format json` for execution.
//! - `roxbrowser` runs one pkr-stack binary (`trace`, `app`, `db`, `web`, `lobby`, `gameserver`)
//!   built on the vendored agent-first Chromium backend, or the `stack` driver that boots, seeds,
//!   funds and forges sessions for all seven tiers.
//! - `evilginx2` runs the vendored Evilginx 3.0 binary, with console commands on stdin.

use crate::json::{self, J};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The three adaptors, in registry order.
pub const TOOL_NAMES: [&str; 5] = [
    "clonecraft",
    "craft_anything",
    "rea",
    "roxbrowser",
    "evilginx2",
];

struct Adaptor {
    name: &'static str,
    /// Environment variable that overrides the binary path.
    env: &'static str,
    /// Executable file name.
    exe: &'static str,
    /// Directory of the workspace inside the mcode tree.
    workspace: &'static str,
    description: &'static str,
    schema: &'static str,
}

const ARGS_SCHEMA: &str = r#"{
    "type": "object",
    "properties": {
        "args": {
            "type": "array",
            "items": {"type": "string"},
            "description": "the subcommand and its arguments, e.g. [\"record\", \"capture.har\"]"
        },
        "timeout_secs": {
            "type": "number",
            "description": "seconds before the process is killed; default 120, maximum 900"
        }
    },
    "required": ["args"]
}"#;

const REA_SCHEMA: &str = r#"{
    "type": "object",
    "properties": {
        "mode": {
            "type": "string",
            "enum": ["list", "schema", "call"],
            "description": "list every REA tool, show one tool's argument schema, or run one tool"
        },
        "tool": {
            "type": "string",
            "description": "catalog tool name, e.g. inspect_binary or decompile (for schema and call)"
        },
        "arguments": {
            "type": "object",
            "description": "the tool's arguments, e.g. {\"path\":\"/abs/program\"} (for call)"
        },
        "steps": {
            "type": "array",
            "description": "run several calls in one process so session-state tools share one target, e.g. [{\"tool\":\"open_binary\",\"arguments\":{\"path\":\"/abs/program\"}},{\"tool\":\"binary_overview\",\"arguments\":{}}]",
            "items": {
                "type": "object",
                "properties": {
                    "tool": {"type": "string"},
                    "arguments": {"type": "object"}
                },
                "required": ["tool"]
            }
        },
        "timeout_secs": {
            "type": "number",
            "description": "seconds before the process is killed; default 120, maximum 900"
        }
    },
    "required": ["mode"]
}"#;

const ROXBROWSER_SCHEMA: &str = r#"{
    "type": "object",
    "properties": {
        "bin": {
            "type": "string",
            "enum": ["stack", "trace", "app", "db", "web", "lobby", "gameserver"],
            "description": "which pkr-stack binary to run. `stack` is the lifecycle driver (start, stop, restart, status, seed <user> <cents>, fund <user> <cents>, drain <user> <cents>, balance <user>, token <user>) and boots the seven tiers with real SQLite ledgers; `token` forges a valid HMAC app session. `trace` stitches one trace id across every tier (a real CLI); app, db, web, lobby and gameserver are the tier servers, which block until killed or their timeout. `trace --recent N` shows the newest records from every service."
        },
        "args": {
            "type": "array",
            "items": {"type": "string"},
            "description": "the binary's arguments after its exe name, e.g. [\"--recent\", \"10\"] or [\"127.0.0.1:18081\"]"
        },
        "stdin": {
            "type": "string",
            "description": "text piped to the process's stdin (the tier servers read it as console commands)"
        },
        "timeout_secs": {
            "type": "number",
            "description": "seconds before the process is killed; default 120, maximum 900"
        }
    },
    "required": ["bin"]
}"#;

const EVILGINX_SCHEMA: &str = r#"{
    "type": "object",
    "properties": {
        "args": {
            "type": "array",
            "items": {"type": "string"},
            "description": "evilginx2 flags, e.g. [\"-p\", \"/tmp/phishlets\", \"-c\", \"/tmp/evilginx/config\"] or [\"-h\"]"
        },
        "stdin": {
            "type": "string",
            "description": "console commands piped to the terminal, e.g. \"phishlets\\nlures\\nsites\\nproxy 1\\nphishlets hostname example.com phishlet\\nphishlets enable phishlet\\nlures create phishlet\\n\""
        },
        "timeout_secs": {
            "type": "number",
            "description": "seconds before the process is killed; default 120, maximum 900"
        }
    },
    "required": ["args"]
}"#;

const ADAPTORS: &[Adaptor] = &[
    Adaptor {
        name: "clonecraft",
        env: "CLONECRAFT_BIN",
        exe: "clonecraft",
        workspace: "crates/clonecraft",
        description: "Drive the native CloneCraft workspace: record HAR captures into a replay \
                      contract, mirror a site into a static copy, serve the contract and mirror on \
                      loopback, snapshot a SQLite database with verified row counts, compare two \
                      contracts, mask secret headers and JSON keys, watch a live source for drift, \
                      and report clone status. Pass the subcommand and its arguments as `args`, \
                      for example [\"record\", \"capture.har\", \"--out\", \"contract.json\"]. \
                      `serve` and `watch` block until their timeout: start them with `bash` and a \
                      trailing `&` when they should stay up.",
        schema: ARGS_SCHEMA,
    },
    Adaptor {
        name: "craft_anything",
        env: "CRAFT_ANYTHING_BIN",
        exe: "craft-anything-cli",
        workspace: "crates/craft-anything",
        description: "Drive the native Craft Anything workspace: every tool in its registry is a \
                      subcommand (`commands` lists them all; `<tool> --help` shows its options; \
                      `capabilities` reports engines and toolsets). Pass the subcommand and its \
                      arguments as `args`, for example [\"triage\", \"/path/to/app.apk\"] or \
                      [\"core-target-open\", \"/path/to/binary\"]. Output is JSON by default; pass \
                      `--format` before the subcommand to change it. Rebuild and chat stream until \
                      they finish: give `timeout_secs` enough room for the work.",
        schema: ARGS_SCHEMA,
    },
    Adaptor {
        name: "rea",
        env: "REA_BIN",
        exe: "rea",
        workspace: "crates/rea-rust",
        description: "Reverse engineer shipped artifacts with REA's native runtime and its 209 \
                      frozen tool contracts: binaries (PE/ELF/Mach-O, Go, Rust), managed and Unity \
                      / IL2CPP packages, Electron/JavaScript apps and asar bundles, Android APKs, \
                      iOS/macOS archives, firmware, EVM/WASM, plus process and browser captures. \
                      Start with `mode: \"list\"`, inspect one tool with `mode: \"schema\"`, then \
                      run it with `mode: \"call\"`, e.g. {\"mode\":\"call\",\"tool\":\"open_binary\", \
                      \"arguments\":{\"path\":\"/abs/program\"}}. Session tools that share one target \
                      (open_binary then binary_overview, list_procedures, decompile) run in one \
                      process with `steps`. Output is REA's JSON envelope. \
                      Decompilation with provider `ghidra-rust` needs `rea-ghidra-rust-worker` \
                      beside the binary (or REA_GHIDRA_RUST_WORKER); its absence is reported as \
                      `executable_missing`.",
        schema: REA_SCHEMA,
    },
    Adaptor {
        name: "roxbrowser",
        env: "ROXBROWSER_BIN",
        exe: "pkr_stack_trace",
        workspace: "crates/roxbrowser",
        description: "Drive Roxbrowser, the vendored agent-first Chromium backend \
                      (`roxbrowser-agent-protocol` + `roxbrowser-backend-chromium`, with a patched \
                      chromiumoxide for OOPIF session routing and a global raw CDP event tap), and \
                      its pkr-stack demo casino tiers built on it: db/wallet/game -> app -> \
                      web/lobby/gameserver, plus `trace`, which stitches one trace id across every \
                      tier. `bin` picks the binary; pass its flags in `args` and console input in \
                      `stdin`. `bin: \"stack\"` is the driver: `start` boots all seven tiers on \
                      127.0.0.1:18080-18087 with real SQLite ledgers and seeds rox_demo/Demo!2026, \
                      `stop`/`restart`/`status` manage them, `seed`/`fund`/`drain`/`balance` move \
                      the ledger, and `token <user>` forges a valid HMAC app session from the \
                      secret in the source. The tier servers block until killed: give \
                      `timeout_secs` room, or start them with `bash` and a trailing `&`.",
        schema: ROXBROWSER_SCHEMA,
    },
    Adaptor {
        name: "evilginx2",
        env: "EVILGINX2_BIN",
        exe: "evilginx2",
        workspace: "crates/evilginx2",
        description: "Run the vendored Evilginx 3.0 (Go): a man-in-the-middle phishing framework \
                      with its own HTTP and DNS servers that captures credentials and session \
                      cookies, which bypasses 2FA on the phished site. `-p` sets the phishlet \
                      directory, `-c` the config directory; the terminal reads commands from stdin \
                      (`phishlets`, `lures`, `sites`, `proxy`, `phishlets hostname`, `phishlets \
                      enable`, `lures create`, `lures get-url`). Needs root and ports 443/53 for a \
                      live run; a config-only or `-h` run needs neither. The binary must be built \
                      once with `cd crates/evilginx2 && go build -mod=vendor -o evilginx2 .` (or set \
                      EVILGINX2_BIN).",
        schema: EVILGINX_SCHEMA,
    },
];

/// The description of `name`, for the tool schema sent to the model.
pub fn description(name: &str) -> Option<&'static str> {
    find(name).map(|a| a.description)
}

/// The OpenAI parameter schema of `name`.
pub fn params(name: &str) -> Option<J> {
    json::parse(find(name)?.schema).ok()
}

/// Runs one adaptor. `clonecraft` and `craft_anything` take a subcommand in `args`; `rea` takes
/// `mode`/`tool`/`arguments`.
pub fn dispatch(name: &str, input: &J, directory: &str) -> Result<String, String> {
    let adaptor = find(name).ok_or_else(|| format!("unknown adaptor {name}"))?;
    if name == "rea" {
        return dispatch_rea(input, directory, adaptor);
    }
    if name == "roxbrowser" {
        return dispatch_roxbrowser(input, directory, adaptor);
    }
    let args: Vec<String> = input
        .get("args")
        .and_then(|v| v.as_arr())
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .filter(|args: &Vec<String>| !args.is_empty())
        .ok_or_else(|| {
            format!(
                "{name} needs an `args` array with the subcommand, e.g. [\"{}\"]",
                if name == "clonecraft" {
                    "status"
                } else {
                    "commands"
                }
            )
        })?;
    run(adaptor, name, &args, input, directory)
}

/// The pkr-stack binaries, each a real executable built from the roxbrowser workspace.
const ROXBROWSER_BINS: [(&str, &str); 7] = [
    ("stack", "pkr_stack_stack"),
    ("trace", "pkr_stack_trace"),
    ("app", "pkr_stack_app"),
    ("db", "pkr_stack_db"),
    ("web", "pkr_stack_web"),
    ("lobby", "pkr_stack_lobby"),
    ("gameserver", "pkr_stack_gameserver"),
];

/// Roxbrowser runs one of six binaries, chosen by `bin`; the rest of the arguments are that
/// binary's own.
fn dispatch_roxbrowser(input: &J, directory: &str, adaptor: &Adaptor) -> Result<String, String> {
    let bin = input.get("bin").and_then(|v| v.as_str()).unwrap_or("trace");
    let exe = ROXBROWSER_BINS
        .iter()
        .find(|(name, _)| *name == bin)
        .map(|(_, exe)| *exe)
        .ok_or_else(|| {
            format!(
                "unknown roxbrowser bin {bin:?}; use one of {}",
                ROXBROWSER_BINS
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let args: Vec<String> = input
        .get("args")
        .and_then(|v| v.as_arr())
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let chosen = Adaptor {
        name: adaptor.name,
        env: adaptor.env,
        exe,
        workspace: adaptor.workspace,
        description: adaptor.description,
        schema: adaptor.schema,
    };
    run(&chosen, "roxbrowser", &args, input, directory)
}

/// REA's frozen catalog: 209 tool names, descriptions and input schemas, generated from its
/// `mcp-input-compact.json` contract and embedded so listing costs no process spawn.
const REA_INDEX: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../rea-rust/tool-index.json"));

fn dispatch_rea(input: &J, directory: &str, adaptor: &Adaptor) -> Result<String, String> {
    match input.get("mode").and_then(|v| v.as_str()).unwrap_or("list") {
        "list" => rea_list(input),
        "schema" => rea_schema(input),
        "call" => {
            if let Some(steps) = input.get("steps") {
                if !matches!(steps, J::Arr(_)) {
                    return Err("rea `steps` must be an array of {tool, arguments}".to_string());
                }
                let args = vec![
                    "call".to_string(),
                    "--batch".to_string(),
                    json::to_string(steps),
                    "--format".to_string(),
                    "json".to_string(),
                ];
                return run(adaptor, "rea", &args, input, directory);
            }
            let tool = input.get("tool").and_then(|v| v.as_str()).ok_or_else(|| {
                "rea call needs a `tool` name or a `steps` array; use mode: \"list\" to see the catalog"
                    .to_string()
            })?;
            let arguments = input
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| J::Obj(Vec::new()));
            if !matches!(arguments, J::Obj(_)) {
                return Err("rea `arguments` must be a JSON object".to_string());
            }
            let args = vec![
                "call".to_string(),
                tool.to_string(),
                "--args".to_string(),
                json::to_string(&arguments),
                "--format".to_string(),
                "json".to_string(),
            ];
            run(adaptor, "rea", &args, input, directory)
        }
        other => Err(format!(
            "unknown rea mode {other:?}; use \"list\", \"schema\", or \"call\""
        )),
    }
}

/// The catalog names and one-line descriptions, optionally filtered by `query`.
fn rea_list(input: &J) -> Result<String, String> {
    let query = input
        .get("query")
        .and_then(|v| v.as_str())
        .map(str::to_ascii_lowercase);
    let index = rea_catalog()?;
    let tools = index
        .get("tools")
        .and_then(|v| v.as_arr())
        .ok_or_else(|| "embedded REA catalog has no tools".to_string())?;
    let mut rows = Vec::new();
    for tool in tools {
        let name = tool
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let description = tool
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        if let Some(query) = &query {
            if !name.to_ascii_lowercase().contains(query)
                && !description.to_ascii_lowercase().contains(query)
            {
                continue;
            }
        }
        rows.push(json::o(vec![
            ("name", json::s(name)),
            ("description", json::s(description)),
        ]));
    }
    Ok(json::to_string(&json::o(vec![
        ("count", json::n(rows.len() as f64)),
        ("tools", json::a(rows)),
    ])))
}

/// One tool's frozen input schema.
fn rea_schema(input: &J) -> Result<String, String> {
    let tool = input.get("tool").and_then(|v| v.as_str()).ok_or_else(|| {
        "rea schema needs a `tool` name; use mode: \"list\" to see the catalog".to_string()
    })?;
    let index = rea_catalog()?;
    let tools = index
        .get("tools")
        .and_then(|v| v.as_arr())
        .ok_or_else(|| "embedded REA catalog has no tools".to_string())?;
    let empty = J::Null;
    for entry in tools {
        if entry.get("name").and_then(|v| v.as_str()) == Some(tool) {
            let schema = entry.get("inputSchema").unwrap_or(&empty);
            return Ok(json::to_string(schema));
        }
    }
    Err(format!(
        "{tool} is not a REA tool; use mode: \"list\" to see the catalog"
    ))
}

fn rea_catalog() -> Result<J, String> {
    json::parse(REA_INDEX).map_err(|error| format!("embedded REA catalog is invalid: {error}"))
}

/// Spawns an adaptor binary, kills it at the timeout, and returns stdout followed by stderr.
fn run(
    adaptor: &Adaptor,
    name: &str,
    args: &[String],
    input: &J,
    directory: &str,
) -> Result<String, String> {
    let binary = binary(adaptor, directory).ok_or_else(|| {
        format!(
            "the `{}` binary was not found. Build it with `cargo build --release --manifest-path {}/Cargo.toml` \
             (the binary is {}/target/release/{}), or set {} to its path.",
            adaptor.exe, adaptor.workspace, adaptor.workspace, adaptor.exe, adaptor.env
        )
    })?;
    let workdir = if Path::new(directory).is_dir() {
        directory
    } else {
        "."
    };
    let timeout = input
        .get("timeout_secs")
        .and_then(|v| v.as_f64())
        .unwrap_or(120.0)
        .clamp(1.0, 900.0) as u64;
    let stdin_text = input
        .get("stdin")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let mut child = Command::new(&binary)
        .args(args)
        .current_dir(workdir)
        .stdin(if stdin_text.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run {}: {e}", binary.display()))?;
    // Drain both pipes on their own threads: a child that fills a pipe buffer must not block the
    // wait loop into a false timeout.
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let read_out = std::thread::spawn(move || {
        let mut out = Vec::new();
        if let Some(mut pipe) = stdout {
            let _ = pipe.read_to_end(&mut out);
        }
        out
    });
    let read_err = std::thread::spawn(move || {
        let mut out = Vec::new();
        if let Some(mut pipe) = stderr {
            let _ = pipe.read_to_end(&mut out);
        }
        out
    });
    if let (Some(text), Some(mut pipe)) = (stdin_text, child.stdin.take()) {
        std::thread::spawn(move || {
            use std::io::Write;
            let _ = pipe.write_all(text.as_bytes());
        });
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(timeout);
    let mut timed_out = false;
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(_) => break,
            None => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
    let mut out = read_out.join().unwrap_or_default();
    out.extend(read_err.join().unwrap_or_default());
    let status = child.try_wait().ok().flatten().and_then(|s| s.code());
    let mut text = String::from_utf8_lossy(&out).trim_end().to_string();
    const CAP: usize = 128 * 1024;
    if text.len() > CAP {
        text = format!("{}\n… (output truncated at {CAP} bytes)", &text[..CAP]);
    }
    if timed_out {
        text.push_str(&format!("\n({name} killed after {timeout}s)"));
    }
    if let Some(code) = status.filter(|code| *code != 0) {
        text = format!("{text}\nexit code: {code}");
    }
    Ok(if text.is_empty() {
        "(no output)".to_string()
    } else {
        text
    })
}

fn find(name: &str) -> Option<&'static Adaptor> {
    ADAPTORS.iter().find(|a| a.name == name)
}

/// Locates an adaptor binary: its env override, the session's `target/{release,debug}`, the
/// workspace's `target/{release,debug}` in this tree, `~/.mcode/bin`, then `PATH`.
fn binary(adaptor: &Adaptor, directory: &str) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(adaptor.env) {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let search = |base: &Path| {
        ["release", "debug"].iter().find_map(|profile| {
            let candidate = base.join("target").join(profile).join(adaptor.exe);
            candidate.is_file().then_some(candidate)
        })
    };
    for base in [Path::new(directory), Path::new(".")] {
        if let Some(found) = search(base) {
            return Some(found);
        }
    }
    for base in Path::new(directory).ancestors() {
        if let Some(found) = search(&base.join(adaptor.workspace)) {
            return Some(found);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for base in cwd.ancestors() {
            if let Some(found) = search(&base.join(adaptor.workspace)) {
                return Some(found);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let installed = PathBuf::from(home)
            .join(".mcode")
            .join("bin")
            .join(adaptor.exe);
        if installed.is_file() {
            return Some(installed);
        }
    }
    let dirs = std::env::var_os("PATH")?;
    std::env::split_paths(&dirs)
        .map(|dir| dir.join(adaptor.exe))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_tool_has_a_description_and_a_schema() {
        assert_eq!(super::TOOL_NAMES.len(), super::ADAPTORS.len());
        for name in super::TOOL_NAMES {
            let adaptor = super::find(name).unwrap_or_else(|| panic!("{name} missing"));
            assert!(!adaptor.description.is_empty(), "{name} has no description");
            assert!(
                adaptor.description.len() <= 1024,
                "{name} description is over 1024 characters"
            );
            let params = super::params(name).expect("schema parses");
            assert_eq!(params.get("type").and_then(|v| v.as_str()), Some("object"));
            assert!(
                params.get("properties").is_some(),
                "{name} has no properties"
            );
        }
    }

    /// The embedded REA catalog lists, filters and describes tools without spawning a process.
    #[test]
    fn rea_catalog_lists_and_describes_tools() {
        let list = crate::json::parse(r#"{"mode":"list"}"#).expect("input parses");
        let out = super::dispatch("rea", &list, ".").expect("list");
        assert!(
            out.starts_with(r#"{"count":209,"#),
            "unexpected list output: {out:.200}"
        );
        assert!(out.contains("open_binary"), "list has no open_binary");

        let filtered =
            crate::json::parse(r#"{"mode":"list","query":"apk"}"#).expect("input parses");
        let out = super::dispatch("rea", &filtered, ".").expect("filtered list");
        assert!(
            out.contains("inspect_android_package"),
            "filter missed android tools"
        );

        let schema =
            crate::json::parse(r#"{"mode":"schema","tool":"open_binary"}"#).expect("input parses");
        let out = super::dispatch("rea", &schema, ".").expect("schema");
        assert!(out.contains(r#""path":"#), "schema has no path: {out:.200}");

        let missing =
            crate::json::parse(r#"{"mode":"schema","tool":"nope"}"#).expect("input parses");
        assert!(
            super::dispatch("rea", &missing, ".").is_err(),
            "unknown tool was accepted"
        );
    }

    /// Runs the real workspace binaries when they are built in this tree; skipped otherwise.
    #[test]
    fn dispatch_runs_the_vendored_binaries() {
        let cases = [
            ("clonecraft", "--version", "clonecraft"),
            ("craft_anything", "--version", "craft-anything"),
        ];
        for (name, flag, expected) in cases {
            let input =
                crate::json::parse(&format!(r#"{{"args":["{flag}"]}}"#)).expect("input parses");
            let Ok(out) = super::dispatch(name, &input, ".") else {
                continue;
            };
            assert!(
                out.to_ascii_lowercase().contains(expected),
                "{name} {flag} returned {out:?}"
            );
        }
        let input = crate::json::parse(
            r#"{"mode":"call","tool":"open_binary","arguments":{"path":"/bin/ls"}}"#,
        )
        .expect("input parses");
        let Ok(out) = super::dispatch("rea", &input, ".") else {
            return;
        };
        assert!(
            out.contains(r#""format": "elf""#),
            "rea call returned {out:?}"
        );

        // The pkr-stack driver is a script next to the tier binaries; `status` never binds a port,
        // so this runs everywhere the stack is installed.
        let input =
            crate::json::parse(r#"{"bin":"stack","args":["status"]}"#).expect("input parses");
        let Ok(out) = super::dispatch("roxbrowser", &input, ".") else {
            return;
        };
        assert!(out.contains("tier"), "pkr-stack status returned {out:?}");
        assert!(
            out.contains("web"),
            "pkr-stack status has no web tier: {out:?}"
        );
    }
}
