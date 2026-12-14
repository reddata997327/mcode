//! The native XAMPP toolset: the `xampp-agent` crate's fourteen tools.
//!
//! The server is std-only and does not link the build system; each call runs the `xampp-agent`
//! binary (`xampp-agent call <tool> <json>`) and returns its JSON result, the same way the `ffrust`
//! and `remix` tools run their crates. The schemas sit beside this file, one JSON document per tool,
//! generated from the crate's own registry (`xampp-agent tools`).
//!
//! The build system's data (`metadata/versions/*.ini`, component recipes) is not a compile-time
//! input: it is located at run time and passed to the binary as `BITNAMI_ROOT`.

use crate::json::{self, J};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The fourteen tools, in the order the crate lists them.
pub const TOOL_NAMES: [&str; 14] = [
    "xampp_doctor",
    "xampp_stack_list",
    "xampp_stack_info",
    "xampp_build_plan",
    "xampp_build",
    "xampp_service_status",
    "xampp_service_start",
    "xampp_service_stop",
    "xampp_service_restart",
    "xampp_logs_read",
    "xampp_http_probe",
    "xampp_db_query",
    "xampp_config_read",
    "xampp_env_report",
];

/// One tool: the agent name it maps to, the description the model reads, and the OpenAI schema.
struct Tool {
    name: &'static str,
    agent: &'static str,
    description: &'static str,
    schema: &'static str,
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "xampp_doctor",
        agent: "doctor",
        description: "Readiness report for the XAMPP install (default /opt/lampp, override with \
                      XAMPP_INSTALLDIR): install directories, service binaries and configs, running \
                      states, listening ports, the build toolchain, the build-system root and the \
                      tarball pools. Run it first in a new session; a failing critical check means \
                      the stack cannot be started or built until it is fixed.",
        schema: include_str!("xampp/tools/xampp_doctor.json"),
    },
    Tool {
        name: "xampp_stack_list",
        agent: "stack_list",
        description: "List every XAMPP stack product the build system knows with its version, \
                      revision and installer filename. Use the `stack` field of an entry in the \
                      other stack tools.",
        schema: include_str!("xampp/tools/xampp_stack_list.json"),
    },
    Tool {
        name: "xampp_stack_info",
        agent: "stack_info",
        description: "Full ordered component list of one stack (class, name, version, kind), read \
                      from metadata/versions and the component registry. Use it to see what a \
                      build will produce before planning it.",
        schema: include_str!("xampp/tools/xampp_stack_info.json"),
    },
    Tool {
        name: "xampp_build_plan",
        agent: "build_plan",
        description: "Compute the ordered build plan for a stack WITHOUT executing anything: per \
                      component the base tarball, source directory and recipe commands plus the \
                      compile environment. This is the dry run to show before a real build.",
        schema: include_str!("xampp/tools/xampp_build_plan.json"),
    },
    Tool {
        name: "xampp_build",
        agent: "build",
        description: "Build a stack. `simulate` defaults to true and returns the plan only; set \
                      simulate=false to extract the base tarball and run the real component \
                      recipes (gcc/make), which writes the output tree on disk. Pick build_type \
                      fromTarball (default), fromSource, fromSourceComplete or continueAt.",
        schema: include_str!("xampp/tools/xampp_build.json"),
    },
    Tool {
        name: "xampp_service_status",
        agent: "service_status",
        description: "Pidfile-based status of the stack services: apache, mysql/mariadb, \
                      proftpd/ftp, or all three (default). Returns each service's running state, \
                      pid and the ctl.sh-compatible status line.",
        schema: include_str!("xampp/tools/xampp_service_status.json"),
    },
    Tool {
        name: "xampp_service_start",
        agent: "service_start",
        description: "Start a service, or all three in ctlscript.sh order when `service` is \
                      omitted. Exit-code parity with ctl.sh: 3 means a service could not start. \
                      Apache, MariaDB and ProFTPD come from the XAMPP install directory.",
        schema: include_str!("xampp/tools/xampp_service_start.json"),
    },
    Tool {
        name: "xampp_service_stop",
        agent: "service_stop",
        description: "Stop a service, or all three when `service` is omitted. Exit-code parity \
                      with ctl.sh: 4 means a service could not stop.",
        schema: include_str!("xampp/tools/xampp_service_stop.json"),
    },
    Tool {
        name: "xampp_service_restart",
        agent: "service_restart",
        description: "Restart a service, or all three: stop (errors ignored) then start, with the \
                      same ctl.sh exit codes as start and stop.",
        schema: include_str!("xampp/tools/xampp_service_restart.json"),
    },
    Tool {
        name: "xampp_logs_read",
        agent: "logs_read",
        description: "Tail the log file of a service: Apache error/access log, MariaDB error log, \
                      or the ProFTPD start log. `lines` defaults to 50 (1-1000).",
        schema: include_str!("xampp/tools/xampp_logs_read.json"),
    },
    Tool {
        name: "xampp_http_probe",
        agent: "http_probe",
        description: "Raw dependency-free HTTP GET against the local web server to verify it \
                      actually serves: status line, headers and a capped body. Defaults are \
                      127.0.0.1:80 on /, with a 2 s connect timeout.",
        schema: include_str!("xampp/tools/xampp_http_probe.json"),
    },
    Tool {
        name: "xampp_db_query",
        agent: "db_query",
        description: "One-shot SQL through the bundled bin/mysql client over the local socket \
                      (batch mode), returning rows and a summary. Give `database` to select it.",
        schema: include_str!("xampp/tools/xampp_db_query.json"),
    },
    Tool {
        name: "xampp_config_read",
        agent: "config_read",
        description: "Read a file inside the XAMPP install directory safely: paths escaping the \
                      install root (../ traversal) are rejected and output is capped.",
        schema: include_str!("xampp/tools/xampp_config_read.json"),
    },
    Tool {
        name: "xampp_env_report",
        agent: "env_report",
        description: "Build environment report for a stack: output/source directories, tarball \
                      search paths, CFLAGS/CXXFLAGS/LDFLAGS and the compiler it resolves.",
        schema: include_str!("xampp/tools/xampp_env_report.json"),
    },
];

/// The description of `name`, for the tool schema sent to the model.
pub fn description(name: &str) -> Option<&'static str> {
    find(name).map(|tool| tool.description)
}

/// The OpenAI parameter schema of `name`: an object with `type`, `properties` and `required`.
pub fn params(name: &str) -> Option<J> {
    json::parse(find(name)?.schema).ok()
}

/// Runs one tool as `xampp-agent call <agent-tool> <args-json>` and returns its JSON result.
pub fn dispatch(name: &str, args: &J, directory: &str) -> Result<String, String> {
    let tool = find(name).ok_or_else(|| format!("unknown xampp tool {name}"))?;
    let directory = if Path::new(directory).is_dir() {
        directory
    } else {
        "."
    };
    let binary = binary(directory).ok_or_else(|| {
        "the `xampp-agent` binary was not found. Build it with `cargo build -p xampp` (the binary is \
         target/release/xampp-agent), or set XAMPP_AGENT_BIN to its path."
            .to_string()
    })?;
    let mut command = Command::new(&binary);
    command
        .arg("call")
        .arg(tool.agent)
        .arg(args.to_string())
        .current_dir(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(root) = root(directory) {
        command.env("BITNAMI_ROOT", root);
    }
    let child = command
        .spawn()
        .map_err(|error| format!("cannot run {}: {error}", binary.display()))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("{} failed: {error}", binary.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !stdout.is_empty() {
        // the agent answers a tool error with a JSON envelope and a non-zero exit; keep the envelope,
        // it names the tool's error
        if output.status.success() {
            return Ok(stdout);
        }
        return Err(stdout);
    }
    let detail = if stderr.is_empty() {
        format!("exit {}", output.status.code().unwrap_or(-1))
    } else {
        stderr
    };
    Err(format!("{name}: {detail}"))
}

/// The HTTP half of the toolset: `GET /api/xampp/tools`, `POST /api/xampp/tool` and
/// `GET /api/xampp/doctor`. The client uses these so the operator can drive the stack without the
/// agent.
pub fn route(method: &str, path: &str, body: &J) -> Option<(u16, J)> {
    match (method, path) {
        ("GET", "/api/xampp/tools") => {
            let tools: Vec<J> = TOOLS
                .iter()
                .map(|tool| {
                    json::o(vec![
                        ("name", json::s(tool.name)),
                        ("description", json::s(tool.description)),
                        ("parameters", json::parse(tool.schema).unwrap_or(J::Null)),
                    ])
                })
                .collect();
            Some((
                200,
                json::o(vec![
                    ("count", json::n(TOOLS.len() as f64)),
                    ("tools", J::Arr(tools)),
                ]),
            ))
        }
        ("POST", "/api/xampp/tool") => Some(handle_tool(body)),
        ("GET", "/api/xampp/doctor") => Some(reply("xampp_doctor", &J::Obj(vec![]))),
        _ => None,
    }
}

fn handle_tool(body: &J) -> (u16, J) {
    let name = body
        .get("name")
        .and_then(|value| value.as_str())
        .unwrap_or_default();
    if find(name).is_none() {
        return (
            400,
            json::o(vec![
                ("ok", json::b(false)),
                ("error", json::s(format!("unknown xampp tool {name:?}"))),
            ]),
        );
    }
    let args = body.get("args").cloned().unwrap_or(J::Obj(vec![]));
    reply(name, &args)
}

fn reply(name: &str, args: &J) -> (u16, J) {
    match dispatch(name, args, ".") {
        Ok(text) => {
            let parsed = json::parse(&text).unwrap_or(J::Null);
            (
                200,
                json::o(vec![
                    ("ok", json::b(true)),
                    ("tool", json::s(name)),
                    ("text", json::s(text)),
                    ("result", parsed),
                ]),
            )
        }
        Err(error) => (
            200,
            json::o(vec![
                ("ok", json::b(false)),
                ("tool", json::s(name)),
                ("error", json::s(error)),
            ]),
        ),
    }
}

fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

/// Locates the `xampp-agent` binary: `XAMPP_AGENT_BIN`, the project's `target/{release,debug}`,
/// the mcode bin dir, then `xampp-agent` on `PATH`.
fn binary(directory: &str) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("XAMPP_AGENT_BIN") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let exe = if cfg!(windows) {
        "xampp-agent.exe"
    } else {
        "xampp-agent"
    };
    for base in [Path::new(directory), Path::new(".")] {
        for profile in ["release", "debug"] {
            let candidate = base.join("target").join(profile).join(exe);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let installed = PathBuf::from(home).join(".mcode").join("bin").join(exe);
        if installed.is_file() {
            return Some(installed);
        }
    }
    let dirs = std::env::var_os("PATH")?;
    std::env::split_paths(&dirs)
        .map(|dir| dir.join(exe))
        .find(|candidate| candidate.is_file())
}

/// Locates the build system's data directory (the one holding `metadata/versions/versions.ini`):
/// `BITNAMI_ROOT`/`XAMPP_ROOT`, `<state dir>/xampp` (where the install script puts a copy), the
/// session and working directories with their ancestors, then the executable's ancestors.
fn root(directory: &str) -> Option<PathBuf> {
    let valid = |path: &Path| path.join("metadata/versions/versions.ini").is_file();
    for var in ["BITNAMI_ROOT", "XAMPP_ROOT"] {
        if let Some(value) = std::env::var_os(var) {
            let path = PathBuf::from(value);
            if valid(&path) {
                return Some(path);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let share = PathBuf::from(&home).join(".local/share/mcode/xampp");
        if valid(&share) {
            return Some(share);
        }
        let mcode = PathBuf::from(&home).join(".mcode/xampp");
        if valid(&mcode) {
            return Some(mcode);
        }
    }
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd);
    }
    bases.push(PathBuf::from(directory));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            bases.push(parent.to_path_buf());
        }
    }
    for base in bases {
        for ancestor in base.ancestors() {
            if valid(ancestor) {
                return Some(ancestor.to_path_buf());
            }
            let nested = ancestor.join("crates/xampp");
            if valid(&nested) {
                return Some(nested);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_tool_has_a_description_and_a_schema() {
        assert_eq!(super::TOOL_NAMES.len(), super::TOOLS.len());
        for name in super::TOOL_NAMES {
            let tool = super::find(name).unwrap_or_else(|| panic!("{name} missing"));
            assert!(!tool.description.is_empty(), "{name} has no description");
            assert!(
                tool.description.len() <= 1024,
                "{name} description is over 1024 characters"
            );
            let params = super::params(name).unwrap_or_else(|| panic!("{name} schema"));
            assert_eq!(
                params.get("type").and_then(|value| value.as_str()),
                Some("object"),
                "{name} schema is not an object"
            );
            assert!(
                params.get("properties").is_some(),
                "{name} schema has no properties"
            );
        }
    }

    #[test]
    fn tool_names_are_prefixed_and_unique() {
        let mut seen: Vec<&str> = Vec::new();
        for name in super::TOOL_NAMES {
            assert!(name.starts_with("xampp_"), "{name} is not namespaced");
            assert!(!seen.contains(&name), "{name} is listed twice");
            seen.push(name);
        }
    }

    #[test]
    fn the_agent_tool_names_match_the_crate() {
        // the fourteen tools the vendored crate ships (`xampp-agent tools`)
        let expected = [
            "doctor",
            "stack_list",
            "stack_info",
            "build_plan",
            "build",
            "service_status",
            "service_start",
            "service_stop",
            "service_restart",
            "logs_read",
            "http_probe",
            "db_query",
            "config_read",
            "env_report",
        ];
        let mapped: Vec<&str> = super::TOOLS.iter().map(|tool| tool.agent).collect();
        assert_eq!(mapped, expected);
    }

    /// Runs the real `xampp-agent` binary when the workspace or an install has it.
    #[test]
    fn stack_info_runs_through_the_binary_when_present() {
        if super::binary(".").is_none() || super::root(".").is_none() {
            crate::note!("skipping: no xampp-agent binary or metadata directory");
            return;
        }
        let args = crate::json::o(vec![("stack", crate::json::s("xamppunixinstaller85stack"))]);
        let out = super::dispatch("xampp_stack_info", &args, ".")
            .expect("xampp_stack_info through the binary");
        assert!(out.contains("xamppunixinstaller85stack"), "{out}");
        assert!(out.contains("components_count"), "{out}");
    }

    #[test]
    fn the_toolset_is_offered_over_http() {
        let (status, doc) = super::route("GET", "/api/xampp/tools", &crate::json::J::Null)
            .expect("tool catalog route");
        assert_eq!(status, 200);
        assert_eq!(
            doc.get("count").and_then(|value| value.as_f64()),
            Some(14.0)
        );
        assert!(super::route("GET", "/api/nope", &crate::json::J::Null).is_none());
    }
}
