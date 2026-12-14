//! xampp-agent — the built-in, native AI-agent toolbox for the XAMPP
//! build system (no MCP, no external protocol: plain CLI + JSON).
//!
//! Any agent CLI (Claude Code, Cursor, Aider, OpenClaw, …) drives the whole
//! stack through one binary:
//!
//! ```text
//! xampp-agent tools                        list built-in tools (JSON)
//! xampp-agent <tool> key=value ...         one-shot native tool call
//! xampp-agent call <tool> '<json-args>'    one-shot with JSON args
//! xampp-agent console                      persistent JSON-line console (stdio)
//! ```
//!
//! Contract:
//! * stdout carries ONLY the JSON result; all progress/log chatter goes to
//!   stderr (enforced via BITNAMI_STDERR_MESSAGES/BITNAMI_NOCOLOR and by
//!   routing build command output through the message stream)
//! * console mode additionally runs every call in an isolated child process,
//!   so even real builds cannot corrupt the JSON line protocol
//! * exit code 0 = ok, 1 = tool error (error envelope on stdout)
//!
//! Tools (see `xampp-agent tools` for the machine-readable catalog):
//!   doctor, stack_list, stack_info, build_plan, build, service_status,
//!   service_start, service_stop, service_restart, logs_read, http_probe,
//!   db_query, config_read, env_report

use std::io::{BufRead, Write};
use std::process::exit;
use xampp_build_core::actions::{self, Context};
use xampp_build_core::agent::{self, ActionOutcome, ServicePaths};
use xampp_build_core::env::BuildEnvironment;
use xampp_build_core::json::Json;
use xampp_build_core::planner;
use xampp_build_core::registry::Registry;
use xampp_build_core::stacks_xampp::{is_valid_product, php_id_for_product, XamppStackProduct};
use xampp_build_core::versions::{find_root, VersionStore};

const DEFAULT_STACK: &str = "xamppunixinstaller85stack";
const DEFAULT_TARGET: &str = "linux-x64";

fn main() {
    // Agent contract: stdout = JSON results only. Core chatter + child
    // command output are routed to stderr by the message/driver layer.
    std::env::set_var("BITNAMI_STDERR_MESSAGES", "1");
    std::env::set_var("BITNAMI_NOCOLOR", "1");

    let argv: Vec<String> = std::env::args().skip(1).collect();
    let code = match argv.first().map(|s| s.as_str()) {
        None | Some("help") | Some("-h") | Some("--help") => {
            print_help();
            0
        }
        Some("tools") | Some("list") => {
            println!("{}", tools_document().dump_pretty());
            0
        }
        Some("console") => {
            run_console();
            0
        }
        Some("call") => {
            let tool = argv.get(1).cloned().unwrap_or_default();
            if tool.is_empty() {
                eprintln!("usage: xampp-agent call <tool> '<json-args>'");
                1
            } else {
                let joined = if argv.len() > 2 {
                    argv[2..].join(" ")
                } else {
                    String::new()
                };
                run_call(&tool, Some(&joined))
            }
        }
        Some(tool) => {
            let tool = tool.to_string();
            match parse_kv_args(&argv[1..]) {
                Ok(args) => finish(dispatch(&tool, &args)),
                Err(e) => {
                    eprintln!("{e}");
                    1
                }
            }
        }
    };
    exit(code);
}

// ---------------------------------------------------------------------------
// One-shot call
// ---------------------------------------------------------------------------

fn run_call(tool: &str, args_str: Option<&str>) -> i32 {
    let args = match args_str.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => match Json::parse(s) {
            Ok(v) => v,
            Err(e) => {
                println!(
                    "{}",
                    Json::obj(vec![
                        ("ok", Json::b(false)),
                        ("error", Json::s(format!("invalid JSON args: {e}"))),
                    ])
                    .dump_pretty()
                );
                return 1;
            }
        },
        None => Json::obj(vec![]),
    };
    finish(dispatch(tool, &args))
}

fn finish(result: Result<Json, String>) -> i32 {
    match result {
        Ok(v) => {
            println!("{}", v.dump_pretty());
            // Native CLI parity: tools that carry a ctl.sh exit code
            // (service_start/stop/restart: 3 could not start, 4 could not
            // stop, 8 config test) propagate it as the process exit code.
            match v.get("exit_code").and_then(|n| n.as_i64()) {
                Some(c) if c > 0 && c < 256 => c as i32,
                _ => 0,
            }
        }
        Err(e) => {
            println!(
                "{}",
                Json::obj(vec![("ok", Json::b(false)), ("error", Json::s(e))]).dump_pretty()
            );
            1
        }
    }
}

/// `key=value` parsing for one-shot calls: values that parse as JSON
/// (numbers, booleans, objects) are typed, everything else is a string.
fn parse_kv_args(pairs: &[String]) -> Result<Json, String> {
    let mut out: Vec<(String, Json)> = Vec::new();
    for p in pairs {
        let (k, v) = p
            .split_once('=')
            .ok_or_else(|| format!("expected key=value, got '{p}'"))?;
        let val = match Json::parse(v) {
            Ok(parsed) if !matches!(parsed, Json::Str(_)) => parsed,
            _ => Json::s(v),
        };
        out.push((k.to_string(), val));
    }
    Ok(Json::Obj(out))
}

// ---------------------------------------------------------------------------
// Console (persistent JSON-line protocol on stdio)
// ---------------------------------------------------------------------------

fn run_console() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let trimmed = line.trim().to_string();
        if trimmed.is_empty() {
            continue;
        }
        let (resp, exit_now) = handle_console_line(&trimmed);
        let _ = writeln!(out, "{resp}");
        let _ = out.flush();
        if exit_now {
            break;
        }
    }
}

fn handle_console_line(line: &str) -> (String, bool) {
    let req = match Json::parse(line) {
        Ok(r) => r,
        Err(e) => {
            return (
                envelope(Json::Null, Err(format!("invalid json: {e}"))).dump(),
                false,
            );
        }
    };
    if let Some(cmd) = req.get("cmd").and_then(|c| c.as_str()) {
        if matches!(cmd, "exit" | "quit" | "shutdown") {
            let id = req.get("id").cloned().unwrap_or(Json::Null);
            return (
                envelope(id, Ok(Json::obj(vec![("bye", Json::b(true))]))).dump(),
                true,
            );
        }
    }
    let id = req.get("id").cloned().unwrap_or(Json::Null);
    let tool = match req.get("tool").and_then(|t| t.as_str()) {
        Some(t) => t.to_string(),
        None => {
            return (
                envelope(id, Err("missing 'tool' field".to_string())).dump(),
                false,
            );
        }
    };
    let args = req
        .get("args")
        .cloned()
        .unwrap_or_else(|| Json::obj(vec![]));
    // Console isolation: every call runs in a child process whose stdout
    // carries only the result JSON — even real builds cannot pollute the
    // protocol stream (their output goes to this process's stderr).
    let result = spawn_self_tool(&tool, &args.dump());
    (envelope(id, result).dump(), false)
}

fn envelope(id: Json, result: Result<Json, String>) -> Json {
    match result {
        Ok(r) => Json::obj(vec![("id", id), ("ok", Json::b(true)), ("result", r)]),
        Err(e) => Json::obj(vec![
            ("id", id),
            ("ok", Json::b(false)),
            ("error", Json::s(e)),
        ]),
    }
}

fn spawn_self_tool(tool: &str, args_json: &str) -> Result<Json, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("cannot locate xampp-agent executable: {e}"))?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("call").arg(tool).arg(args_json);
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::inherit());
    cmd.env("BITNAMI_STDERR_MESSAGES", "1");
    cmd.env("BITNAMI_NOCOLOR", "1");
    let child = cmd
        .spawn()
        .map_err(|e| format!("failed to spawn tool subprocess: {e}"))?;
    let output = child
        .wait_with_output()
        .map_err(|e| format!("tool subprocess failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    match Json::parse(stdout.trim()) {
        Ok(v) => {
            if v.get("ok").and_then(|b| b.as_bool()) == Some(false) && v.get("error").is_some() {
                // tool error envelope: {"ok":false,"error":"..."}
                let err = v
                    .get("error")
                    .and_then(|e| e.as_str())
                    .unwrap_or("tool failed")
                    .to_string();
                Err(err)
            } else {
                // structured result (ok:true, or ok:false + exit_code from
                // the service tools' ctl.sh parity) — pass through verbatim
                Ok(v)
            }
        }
        Err(_) => {
            let code = output.status.code().unwrap_or(-1);
            let snippet: String = stdout.chars().take(400).collect();
            Err(format!(
                "tool subprocess produced invalid JSON (exit {code}): {snippet}"
            ))
        }
    }
}

// ---------------------------------------------------------------------------
// Dispatch — the built-in tool registry
// ---------------------------------------------------------------------------

fn dispatch(tool: &str, args: &Json) -> Result<Json, String> {
    match tool {
        "doctor" => tool_doctor(),
        "stack_list" => tool_stack_list(),
        "stack_info" => tool_stack_info(args),
        "build_plan" => tool_build_plan(args),
        "build" => tool_build(args),
        "service_status" => tool_service_status(args),
        "service_start" => tool_service_action(args, "start"),
        "service_stop" => tool_service_action(args, "stop"),
        "service_restart" => tool_service_action(args, "restart"),
        "logs_read" => tool_logs_read(args),
        "http_probe" => tool_http_probe(args),
        "db_query" => tool_db_query(args),
        "config_read" => tool_config_read(args),
        "env_report" => tool_env_report(args),
        other => Err(format!(
            "unknown tool '{other}' — run `xampp-agent tools` for the catalog"
        )),
    }
}

// --- helpers ---------------------------------------------------------------

fn find_root_or_err() -> Result<std::path::PathBuf, String> {
    find_root().ok_or_else(|| {
        "build system root not found (set BITNAMI_ROOT or run from the workspace; needed for stack/build tools)".to_string()
    })
}

fn arg_str<'a>(args: &'a Json, name: &str) -> Option<&'a str> {
    args.get(name).and_then(|v| v.as_str())
}

fn required_str(args: &Json, name: &str) -> Result<String, String> {
    match args.get(name) {
        Some(Json::Str(s)) => Ok(s.clone()),
        Some(Json::Num(n)) => Ok(if n.fract() == 0.0 {
            format!("{}", *n as i64)
        } else {
            format!("{n}")
        }),
        Some(Json::Bool(b)) => Ok(b.to_string()),
        _ => Err(format!("missing required argument: {name}")),
    }
}

/// Temporarily set an env var for a Context::new() call, then restore it.
struct EnvGuard {
    var: &'static str,
    prev: Option<std::ffi::OsString>,
}

impl EnvGuard {
    fn new(var: &'static str, value: Option<&Json>) -> Option<EnvGuard> {
        let val = value?.as_str()?;
        let prev = std::env::var_os(var);
        std::env::set_var(var, val);
        Some(EnvGuard { var, prev })
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.var, v),
            None => std::env::remove_var(self.var),
        }
    }
}

/// Validated stack context + base tarball name (non-fatal resolution, so a
/// missing base_tarballs.ini entry is a clean tool error, not a process exit).
fn agent_context(
    stack: &str,
    build_type: &str,
    output_dir: Option<&Json>,
) -> Result<(Context, String), String> {
    if !is_valid_product(stack) {
        return Err(format!("Stack {stack} does not exist"));
    }
    let root = find_root_or_err()?;
    let vs = VersionStore::load(&root).map_err(|e| e.to_string())?;
    let php_id = php_id_for_product(stack).unwrap_or_default();
    let probe = XamppStackProduct::create(stack, &vs, DEFAULT_TARGET).map_err(|e| e.to_string())?;
    let base = agent::base_tarball_safe(
        &root,
        &probe.base_name_for_platform,
        php_id,
        DEFAULT_TARGET,
    )
    .ok_or_else(|| {
        format!(
            "no base tarball entry for {stack} ({}) on {DEFAULT_TARGET} in metadata/versions/base_tarballs.ini",
            probe.base_name_for_platform
        )
    })?;
    let _guard = EnvGuard::new("BITNAMI_OUTPUT_DIR", output_dir);
    let ctx = Context::new(stack, DEFAULT_TARGET, build_type).map_err(|e| e.to_string())?;
    Ok((ctx, base))
}

fn validate_build_type(build_type: &str) -> Result<(), String> {
    if matches!(
        build_type,
        "fromTarball" | "fromSource" | "fromSourceComplete" | "continueAt"
    ) {
        Ok(())
    } else {
        Err(format!(
            "invalid build_type '{build_type}' (fromTarball|fromSource|fromSourceComplete|continueAt)"
        ))
    }
}

fn map_to_json(map: std::collections::BTreeMap<String, String>) -> Json {
    Json::Obj(map.into_iter().map(|(k, v)| (k, Json::s(v))).collect())
}

// --- tool: doctor ----------------------------------------------------------

fn tool_doctor() -> Result<Json, String> {
    let p = ServicePaths::new();
    let checks = agent::doctor(&p);
    let critical_ok = checks.iter().filter(|c| c.critical).all(|c| c.ok);
    let installed = p.install_dir.is_dir();
    let root = find_root();
    Ok(Json::obj(vec![
        ("ok", Json::b(critical_ok)),
        ("install_dir", Json::s(p.install_dir.display().to_string())),
        // What is installed and what is only buildable. Without this an agent sees a failing
        // `install-dir` check and reaches for the distribution packages, which are not XAMPP.
        (
            "runtime",
            Json::obj(vec![
                ("installed", Json::b(installed)),
                ("install_dir", Json::s(p.install_dir.display().to_string())),
                (
                    "hint",
                    Json::s(if installed {
                        "A runtime tree is present; use service_* and logs_read against it."
                    } else {
                        "No XAMPP runtime is installed. Build one with build_plan -> build (base tarballs + gcc/make), or install the official XAMPP installer; do not substitute a distribution Apache/MariaDB."
                    }),
                ),
            ]),
        ),
        (
            "build_system",
            Json::obj(vec![
                (
                    "root",
                    root.as_ref()
                        .map(|r| Json::s(r.display().to_string()))
                        .unwrap_or(Json::Null),
                ),
                (
                    "source_tree",
                    Json::s("crates/xampp/upstream (full ApacheFriends source: build-system, control-panel-windows, legacy)"),
                ),
            ]),
        ),
        (
            "summary",
            Json::obj(vec![
                ("checks", Json::i(checks.len() as i64)),
                (
                    "failed",
                    Json::i(checks.iter().filter(|c| !c.ok).count() as i64),
                ),
            ]),
        ),
        ("checks", Json::arr(checks.iter().map(|c| c.to_json()).collect())),
    ]))
}

// --- tool: stack_list ------------------------------------------------------

fn tool_stack_list() -> Result<Json, String> {
    let root = find_root_or_err()?;
    let vs = VersionStore::load(&root).map_err(|e| e.to_string())?;
    let mut stacks = Vec::new();
    for (product, php_id) in xampp_build_core::stacks_xampp::STACK_PRODUCTS {
        let entry = match XamppStackProduct::create(product, &vs, DEFAULT_TARGET) {
            Ok(p) => Json::obj(vec![
                ("stack", Json::s(*product)),
                ("php", Json::s(format!("php{php_id}"))),
                ("version", Json::s(&p.version)),
                ("revision", Json::s(&p.rev)),
                (
                    "installer_name",
                    Json::s(p.installer_name(DEFAULT_TARGET).name),
                ),
            ]),
            Err(e) => Json::obj(vec![
                ("stack", Json::s(*product)),
                ("php", Json::s(format!("php{php_id}"))),
                ("error", Json::s(e.to_string())),
            ]),
        };
        stacks.push(entry);
    }
    Ok(Json::obj(vec![
        ("count", Json::i(stacks.len() as i64)),
        ("stacks", Json::arr(stacks)),
    ]))
}

// --- tool: stack_info ------------------------------------------------------

fn tool_stack_info(args: &Json) -> Result<Json, String> {
    let stack = required_str(args, "stack")?;
    if !is_valid_product(&stack) {
        return Err(format!("Stack {stack} does not exist"));
    }
    let root = find_root_or_err()?;
    let vs = VersionStore::load(&root).map_err(|e| e.to_string())?;
    let php_id = php_id_for_product(&stack).unwrap_or_default();
    let p = XamppStackProduct::create(&stack, &vs, DEFAULT_TARGET).map_err(|e| e.to_string())?;
    let base = agent::base_tarball_safe(&root, &p.base_name_for_platform, php_id, DEFAULT_TARGET);
    let mut registry = Registry::new(vs.clone(), &root);
    let components = p
        .stack
        .materialize(&mut registry)
        .map_err(|e| e.to_string())?;
    let comps: Vec<Json> = components
        .iter()
        .map(|c| {
            Json::obj(vec![
                ("class", Json::s(&c.class_name)),
                ("name", Json::s(&c.name)),
                ("version", Json::s(&c.version)),
                ("kind", Json::s(format!("{:?}", c.kind).to_lowercase())),
            ])
        })
        .collect();
    Ok(Json::obj(vec![
        ("stack", Json::s(&stack)),
        ("php", Json::s(format!("php{php_id}"))),
        ("version", Json::s(&p.version)),
        ("revision", Json::s(&p.rev)),
        (
            "installer_name",
            Json::s(p.installer_name(DEFAULT_TARGET).name),
        ),
        ("base_tarball", base.map(Json::s).unwrap_or(Json::Null)),
        ("components_count", Json::i(comps.len() as i64)),
        ("components", Json::arr(comps)),
    ]))
}

// --- tool: build_plan ------------------------------------------------------

fn tool_build_plan(args: &Json) -> Result<Json, String> {
    let stack = arg_str(args, "stack").unwrap_or(DEFAULT_STACK).to_string();
    let build_type = arg_str(args, "build_type")
        .unwrap_or("fromTarball")
        .to_string();
    validate_build_type(&build_type)?;
    let (ctx, base) = agent_context(&stack, &build_type, args.get("output_dir"))?;
    let (_p, components) = ctx
        .components_to_build(&stack, &build_type)
        .map_err(|e| e.to_string())?;
    let plan = planner::plan_build(&ctx.be, &components, &build_type, "", false)
        .map_err(|e| e.to_string())?;

    let steps: Vec<Json> = plan
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let c = &s.component;
            Json::obj(vec![
                ("n", Json::i(i as i64 + 1)),
                ("class", Json::s(&c.class_name)),
                ("name", Json::s(&c.name)),
                ("version", Json::s(&c.version)),
                (
                    "tarball",
                    if s.tarball.as_os_str().is_empty() {
                        Json::Null
                    } else {
                        Json::s(s.tarball.display().to_string())
                    },
                ),
                ("srcdir", Json::s(s.srcdir.display().to_string())),
                (
                    "commands",
                    Json::arr(
                        s.recipe
                            .steps
                            .iter()
                            .map(|rs| {
                                Json::obj(vec![
                                    ("label", Json::s(rs.label)),
                                    ("command", Json::s(&rs.command)),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ])
        })
        .collect();

    Ok(Json::obj(vec![
        ("stack", Json::s(&stack)),
        ("build_type", Json::s(&build_type)),
        ("base_tarball", Json::s(&base)),
        ("output_dir", Json::s(ctx.be.output.display().to_string())),
        ("src_dir", Json::s(ctx.be.src.display().to_string())),
        (
            "tarballs_dir",
            Json::s(ctx.be.tarballs.display().to_string()),
        ),
        (
            "base_tarballs_dir",
            Json::s(ctx.be.base_tarballs.display().to_string()),
        ),
        ("steps_count", Json::i(plan.steps.len() as i64)),
        ("env", map_to_json(ctx.be.set_compilation_variables())),
        ("steps", Json::arr(steps)),
    ]))
}

// --- tool: build -----------------------------------------------------------

fn tool_build(args: &Json) -> Result<Json, String> {
    let simulate = args
        .get("simulate")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let stack = arg_str(args, "stack").unwrap_or(DEFAULT_STACK).to_string();
    let build_type = arg_str(args, "build_type")
        .unwrap_or("fromTarball")
        .to_string();
    validate_build_type(&build_type)?;

    if simulate {
        let mut j = tool_build_plan(args)?;
        j.set("simulated", Json::b(true));
        j.set(
            "note",
            Json::s("dry-run only (default); call again with simulate=false to execute"),
        );
        return Ok(j);
    }

    let (ctx, _base) = agent_context(&stack, &build_type, args.get("output_dir"))?;
    let started = std::time::Instant::now();
    let code = actions::build(&ctx, &stack).map_err(|e| e.to_string())?;
    Ok(Json::obj(vec![
        ("ok", Json::b(code == 0)),
        ("exit_code", Json::i(code as i64)),
        ("stack", Json::s(&stack)),
        ("build_type", Json::s(&build_type)),
        ("output_dir", Json::s(ctx.be.output.display().to_string())),
        ("seconds", Json::f(started.elapsed().as_secs_f64())),
        (
            "note",
            Json::s("build executed; per-command output went to stderr"),
        ),
    ]))
}

// --- tools: services -------------------------------------------------------

fn tool_service_status(args: &Json) -> Result<Json, String> {
    let p = ServicePaths::new();
    // the catalog documents `all` as the default; absence and `all` mean the same three services
    match args
        .get("service")
        .and_then(|v| v.as_str())
        .filter(|s| !matches!(*s, "all" | ""))
    {
        None => {
            let all = agent::status_all(&p);
            Ok(Json::obj(vec![
                (
                    "services",
                    Json::arr(all.iter().map(|s| s.to_json()).collect()),
                ),
                ("any_running", Json::b(all.iter().any(|s| s.running))),
                ("all_running", Json::b(all.iter().all(|s| s.running))),
            ]))
        }
        Some(s) => {
            if !agent::is_known_service(s) {
                return Err(format!("unrecognized service {s}"));
            }
            agent::status_one(&p, s)
                .map(|st| st.to_json())
                .ok_or_else(|| format!("unrecognized service {s}"))
        }
    }
}

fn step_json(service: &str, action: &str, o: &ActionOutcome) -> Json {
    Json::obj(vec![
        ("service", Json::s(service)),
        ("action", Json::s(action)),
        ("code", Json::i(o.code as i64)),
        ("ok", Json::b(o.ok())),
        ("message", Json::s(&o.line)),
        ("detail", Json::s(&o.detail)),
    ])
}

fn tool_service_action(args: &Json, action: &str) -> Result<Json, String> {
    let p = ServicePaths::new();
    let services: Vec<String> = match args
        .get("service")
        .and_then(|v| v.as_str())
        .filter(|s| !matches!(*s, "all" | ""))
    {
        Some(s) => vec![s.to_string()],
        None => agent::SERVICE_ORDER.iter().map(|s| s.to_string()).collect(),
    };
    let mut overall = 0i32;
    let mut results: Vec<Json> = Vec::new();
    for s in &services {
        if !agent::is_known_service(s) {
            return Err(format!("unrecognized service {s}"));
        }
        let norm = agent::normalize_service(s);
        match action {
            "restart" => {
                let (stop, start) = agent::service_restart(&p, norm)?;
                results.push(step_json(s, "stop", &stop));
                results.push(step_json(s, "start", &start));
                overall |= start.code;
            }
            "start" => {
                let o = agent::service_start(&p, norm)?;
                results.push(step_json(s, action, &o));
                overall |= o.code;
            }
            "stop" => {
                let o = agent::service_stop(&p, norm)?;
                results.push(step_json(s, action, &o));
                overall |= o.code;
            }
            _ => unreachable!(),
        }
    }
    Ok(Json::obj(vec![
        ("ok", Json::b(overall == 0)),
        ("exit_code", Json::i(overall as i64)),
        ("results", Json::arr(results)),
    ]))
}

// --- tool: logs_read -------------------------------------------------------

fn tool_logs_read(args: &Json) -> Result<Json, String> {
    let service = required_str(args, "service")?;
    let lines = args
        .get("lines")
        .and_then(|v| v.as_i64())
        .unwrap_or(50)
        .clamp(1, 1000) as usize;
    let p = ServicePaths::new();
    agent::tail_log(&p, &service, lines).map(|t| t.to_json())
}

// --- tool: http_probe ------------------------------------------------------

fn tool_http_probe(args: &Json) -> Result<Json, String> {
    let host = arg_str(args, "host").unwrap_or("127.0.0.1").to_string();
    let port = args.get("port").and_then(|v| v.as_i64()).unwrap_or(80) as u16;
    let path = arg_str(args, "path").unwrap_or("/").to_string();
    let timeout_ms = args
        .get("timeout_ms")
        .and_then(|v| v.as_i64())
        .unwrap_or(2000) as u64;
    Ok(agent::http_probe(&host, port, &path, timeout_ms).to_json())
}

// --- tool: db_query --------------------------------------------------------

fn tool_db_query(args: &Json) -> Result<Json, String> {
    if std::env::var_os("XAMPP_AGENT_DISABLE_DB").is_some() {
        return Err("db_query disabled via XAMPP_AGENT_DISABLE_DB".to_string());
    }
    let sql = required_str(args, "sql")?;
    let database = arg_str(args, "database").map(|s| s.to_string());
    let p = ServicePaths::new();
    agent::db_query(&p, &sql, database.as_deref()).map(|d| d.to_json())
}

// --- tool: config_read -----------------------------------------------------

fn tool_config_read(args: &Json) -> Result<Json, String> {
    let path = required_str(args, "path")?;
    let p = ServicePaths::new();
    let content = agent::read_install_file(&p, &path)?;
    Ok(Json::obj(vec![
        ("path", Json::s(&path)),
        ("install_dir", Json::s(p.install_dir.display().to_string())),
        ("content", Json::s(content)),
    ]))
}

// --- tool: env_report ------------------------------------------------------

fn tool_env_report(args: &Json) -> Result<Json, String> {
    let stack = arg_str(args, "stack").unwrap_or(DEFAULT_STACK);
    if !is_valid_product(stack) {
        return Err(format!("Stack {stack} does not exist"));
    }
    let be = BuildEnvironment::new(stack, DEFAULT_TARGET, "fromSource");
    let search_dirs: Vec<Json> = be
        .tarball_search_dirs()
        .iter()
        .map(|d| Json::s(d.display().to_string()))
        .collect();
    Ok(Json::obj(vec![
        ("stack", Json::s(stack)),
        ("target", Json::s(DEFAULT_TARGET)),
        ("output_dir", Json::s(be.output.display().to_string())),
        ("src_dir", Json::s(be.src.display().to_string())),
        ("builddep_dir", Json::s(be.builddep.display().to_string())),
        ("tarballs_dir", Json::s(be.tarballs.display().to_string())),
        (
            "base_tarballs_dir",
            Json::s(be.base_tarballs.display().to_string()),
        ),
        (
            "compiled_tarballs_dir",
            Json::s(be.compiled_tarballs.display().to_string()),
        ),
        ("tmp_dir", Json::s(be.tmp_dir.display().to_string())),
        ("tarball_search_dirs", Json::arr(search_dirs)),
        ("base_env", map_to_json(be.setup_environment_vars())),
        ("compile_env", map_to_json(be.set_compilation_variables())),
    ]))
}

// ---------------------------------------------------------------------------
// Tool catalog (machine-readable)
// ---------------------------------------------------------------------------

fn arg_def(name: &str, kind: &str, required: bool, default: &str, desc: &str) -> Json {
    Json::obj(vec![
        ("name", Json::s(name)),
        ("type", Json::s(kind)),
        ("required", Json::b(required)),
        (
            "default",
            if default.is_empty() {
                Json::Null
            } else {
                Json::s(default)
            },
        ),
        ("description", Json::s(desc)),
    ])
}

fn tool_def(name: &str, desc: &str, args: Vec<Json>) -> Json {
    Json::obj(vec![
        ("name", Json::s(name)),
        ("description", Json::s(desc)),
        ("args", Json::arr(args)),
    ])
}

fn tools_document() -> Json {
    let tools = vec![
        tool_def(
            "doctor",
            "Environment readiness report: install layout, service states, ports, build toolchain, build system root, tarball pools",
            vec![],
        ),
        tool_def(
            "stack_list",
            "List every XAMPP stack product with version, revision and installer filename",
            vec![],
        ),
        tool_def(
            "stack_info",
            "Full component list (class, name, version, kind) of one stack",
            vec![arg_def(
                "stack",
                "string",
                true,
                "",
                "stack product, e.g. xamppunixinstaller85stack",
            )],
        ),
        tool_def(
            "build_plan",
            "Compute the ordered build plan for a stack WITHOUT executing: per-component tarball, srcdir and recipe commands + compile env",
            vec![
                arg_def("stack", "string", false, DEFAULT_STACK, "stack product"),
                arg_def(
                    "build_type",
                    "string",
                    false,
                    "fromTarball",
                    "fromTarball|fromSource|fromSourceComplete|continueAt",
                ),
                arg_def(
                    "output_dir",
                    "string",
                    false,
                    "",
                    "override the output directory (BITNAMI_OUTPUT_DIR)",
                ),
            ],
        ),
        tool_def(
            "build",
            "Build a stack. simulate=true (default) returns the plan only; simulate=false extracts the base tarball and executes the recipes via gcc/make",
            vec![
                arg_def("stack", "string", false, DEFAULT_STACK, "stack product"),
                arg_def("simulate", "bool", false, "true", "dry-run flag"),
                arg_def(
                    "build_type",
                    "string",
                    false,
                    "fromTarball",
                    "fromTarball|fromSource|fromSourceComplete|continueAt",
                ),
                arg_def(
                    "output_dir",
                    "string",
                    false,
                    "",
                    "override the output directory (BITNAMI_OUTPUT_DIR)",
                ),
            ],
        ),
        tool_def(
            "service_status",
            "Pidfile-based status of the services (apache, mysql/mariadb, proftpd/ftp)",
            vec![arg_def(
                "service",
                "string",
                false,
                "all",
                "apache|mysql|mariadb|proftpd|ftp",
            )],
        ),
        tool_def(
            "service_start",
            "Start a service (or all three, ctlscript.sh order). Exit-code parity: 3 = could not start",
            vec![arg_def(
                "service",
                "string",
                false,
                "all",
                "apache|mysql|mariadb|proftpd|ftp",
            )],
        ),
        tool_def(
            "service_stop",
            "Stop a service (or all three). Exit-code parity: 4 = could not stop",
            vec![arg_def(
                "service",
                "string",
                false,
                "all",
                "apache|mysql|mariadb|proftpd|ftp",
            )],
        ),
        tool_def(
            "service_restart",
            "Restart a service (or all three): stop (errors ignored) then start",
            vec![arg_def(
                "service",
                "string",
                false,
                "all",
                "apache|mysql|mariadb|proftpd|ftp",
            )],
        ),
        tool_def(
            "logs_read",
            "Tail the log file of a service (apache error/access log, mariadb error log, proftpd start.err)",
            vec![
                arg_def(
                    "service",
                    "string",
                    true,
                    "",
                    "apache|mysql|mariadb|proftpd|ftp",
                ),
                arg_def("lines", "number", false, "50", "1-1000 lines"),
            ],
        ),
        tool_def(
            "http_probe",
            "Raw HTTP GET against the local web server to verify it actually serves (no dependencies)",
            vec![
                arg_def("host", "string", false, "127.0.0.1", "target host"),
                arg_def("port", "number", false, "80", "target port"),
                arg_def("path", "string", false, "/", "request path"),
                arg_def("timeout_ms", "number", false, "2000", "connect timeout"),
            ],
        ),
        tool_def(
            "db_query",
            "One-shot SQL through the bundled bin/mysql client over the local socket (--batch tab-separated output). Disable with XAMPP_AGENT_DISABLE_DB=1",
            vec![
                arg_def("sql", "string", true, "", "SQL to execute"),
                arg_def("database", "string", false, "", "default database"),
            ],
        ),
        tool_def(
            "config_read",
            "Read a file inside the install dir safely (traversal rejected, output capped at 1 MB)",
            vec![arg_def(
                "path",
                "string",
                true,
                "",
                "relative path, e.g. etc/httpd.conf",
            )],
        ),
        tool_def(
            "env_report",
            "Build environment report for a stack: directories, tarball search paths, CFLAGS/LDFLAGS and PATH exactly as the recipes will see them",
            vec![arg_def("stack", "string", false, DEFAULT_STACK, "stack product")],
        ),
    ];
    Json::obj(vec![
        ("protocol", Json::s("native-json-v1")),
        ("binary", Json::s("xampp-agent")),
        (
            "modes",
            Json::arr(vec![
                Json::s("one-shot: xampp-agent <tool> key=value ..."),
                Json::s("one-shot JSON: xampp-agent call <tool> '<json>'"),
                Json::s("persistent: xampp-agent console (JSON lines on stdio)"),
            ]),
        ),
        (
            "contract",
            Json::s("stdout = JSON result only; progress/logs = stderr; exit 0 ok, 1 error"),
        ),
        ("count", Json::i(tools.len() as i64)),
        ("tools", Json::arr(tools)),
    ])
}

fn print_help() {
    println!("xampp-agent — native AI-agent toolbox for the XAMPP build system (pure Rust)");
    println!();
    println!("usage:");
    println!("  xampp-agent tools                       list built-in tools (JSON)");
    println!("  xampp-agent <tool> key=value ...        one-shot native tool call");
    println!("  xampp-agent call <tool> '<json-args>'   one-shot tool call with JSON args");
    println!("  xampp-agent console                     persistent JSON-line console (stdio)");
    println!("  xampp-agent help                        this help");
    println!();
    println!("examples:");
    println!("  xampp-agent doctor");
    println!("  xampp-agent stack_info stack=xamppunixinstaller85stack");
    println!("  xampp-agent build_plan stack=xamppunixinstaller86stack");
    println!("  xampp-agent build stack=xamppunixinstaller85stack simulate=true");
    println!("  xampp-agent service_start service=apache");
    println!("  xampp-agent http_probe port=8080 path=/dashboard/");
    println!("  xampp-agent call db_query '{{\"sql\":\"SHOW DATABASES\"}}'");
    println!();
    println!("console protocol (one JSON object per line):");
    println!("  -> {{\"id\":1,\"tool\":\"doctor\",\"args\":{{}}}}");
    println!("  <- {{\"id\":1,\"ok\":true,\"result\":{{...}}}}");
    println!("  -> {{\"id\":2,\"tool\":\"nope\"}}");
    println!("  <- {{\"id\":2,\"ok\":false,\"error\":\"unknown tool 'nope' ...\"}}");
    println!();
    println!("contract: stdout carries only JSON results; all progress/log output goes to stderr.");
    println!("exit codes: 0 ok, 1 tool error; service tools mirror ctl.sh (3 could not start, 4 could not stop).");
    println!("env: XAMPP_INSTALLDIR (install root), XAMPP_AGENT_DISABLE_DB=1 (disable db_query).");
}
