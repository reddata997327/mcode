use skill::*;
use std::path::PathBuf;

pub fn skill() -> Skill {
    Skill {
        name: "xampp",
        summary: "The XAMPP stack: readiness, stacks, build, service control, logs, probes.",
        dir: "mcode/skills/infra/xampp",
        ops: &[
            Op { name: "doctor", summary: "Readiness report for this host.", usage: "doctor", run: |_| run("xamppctl", &["doctor"]) },
            Op { name: "stacks", summary: "List the stack recipes.", usage: "stacks", run: |_| run("xamppctl", &["stack", "list"]) },
            Op { name: "build", summary: "Run the build recipe for a stack.", usage: "build <stack> [--simulate]", run: build },
            Op { name: "status", summary: "Service state (apache, mysql, proftpd).", usage: "status", run: |_| run("xamppctl", &["service", "status"]) },
            Op { name: "start", summary: "Start the stack.", usage: "start [service]", run: |args| control("start", args) },
            Op { name: "stop", summary: "Stop the stack.", usage: "stop [service]", run: |args| control("stop", args) },
            Op { name: "restart", summary: "Restart the stack.", usage: "restart [service]", run: |args| control("restart", args) },
            Op { name: "logs", summary: "Tail a service log.", usage: "logs <apache|mysql> [--lines 50]", run: logs },
        ],
    }
}

/// The controller ships next to the binaries; PATH first, then the two install points.
fn controller() -> Result<String, String> {
    for candidate in [PathBuf::from("xamppctl"), home().join(".mcode/bin/xamppctl"), home().join(".local/bin/xamppctl")] {
        let text = candidate.display().to_string();
        if have(&text) {
            return Ok(text);
        }
    }
    Err("xamppctl is not installed (cargo build --release -p xampp && scripts/install-local.sh)".into())
}

fn run(op: &str, args: &[&str]) -> Result<String, String> {
    let program = controller()?;
    sh_ok(&program, &[&[op], args].concat())
}

fn build(args: &Args) -> Result<String, String> {
    let stack = args.require(0, "a stack name")?;
    let mut argv = vec!["build", stack];
    if args.flag("simulate") {
        argv.push("--simulate");
    }
    run("stack", &argv[1..]).or_else(|_| {
        let program = controller()?;
        sh_ok(&program, &argv)
    })
}

fn control(action: &str, args: &Args) -> Result<String, String> {
    let mut argv = vec!["service", action];
    if let Some(service) = args.pos(0) {
        argv.push(service);
    }
    let program = controller()?;
    sh_ok(&program, &argv)
}

fn logs(args: &Args) -> Result<String, String> {
    let service = args.require(0, "a service")?;
    let lines = args.val("lines").unwrap_or_else(|| "50".into());
    let program = controller()?;
    sh_ok(&program, &["logs", service, "--lines", &lines])
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# xampp — build system and service controller\n\nXAMPP's Linux build system (`createstack.tcl` and its Tcl/Itcl components), the `ctlscript.sh`\nservice controller and a native JSON tool layer are rebuilt in pure Rust as the workspace crate\n`crates/xampp` (package `xampp`, binaries `createstack-rs`, `xamppctl`, `xampp-agent`). No Tcl\ninterpreter, no external crates, no MCP server: the fourteen operations are reached through the\nnative `xampp` tool and answer over JSON. Pass `action` set to the operation (`xampp_doctor`,\n`xampp_service_start`, ...) and its arguments in `args`; `{\"action\": \"help\", \"tool\": \"xampp_doctor\"}`\nprints one operation's arguments.\n\nThree surfaces, one implementation:\n\n| surface | what it is |\n| --- | --- |\n| `xampp` agent tool | what you call from this agent: `action` + `args`; the server runs `xampp-agent call <tool> <json>` |\n| `xampp-agent <tool> key=value` / `call <tool> '<json>'` | the same tools from a shell |\n| `xamppctl start\\|stop\\|restart\\|status [apache\\|mysql\\|proftpd]` | ctl.sh-parity service control |\n| `createstack-rs ACTION STACK TARGET [TYPE]` | createstack.tcl-parity builder |\n\n`references/tools.md` is the generated argument table for all fourteen tools and\n`references/build-system.md` is the Tcl → Rust module map, the build types and the on-disk layout.\n\n## Orientation — run these first\n\n```\nxampp_doctor        # readiness: install tree, binaries, configs, services, ports, toolchain, root\nxampp_stack_list    # the stack products and their versions\n```\n\n`doctor` is critical-first. `ok:false` with a failing `critical:true` check means the install tree is\nincomplete; the default is `/opt/lampp` (`XAMPP_INSTALLDIR` moves it). `stack_list` returns 74/80/81\nstacks with an error when `metadata/versions/revisions.ini` has no revision for them — that is the\nshipped upstream data (only 82–86 are released); use 82–86 for real work.\n\n## Runtime, source tree, and \"not installed\"\n\nThis crate is the build system and service controller, not a finished XAMPP runtime. The full\nApacheFriends source tree is vendored at `crates/xampp/upstream/`: `build-system/` (the Tcl tree this\ncrate ports), `control-panel-windows/` and `legacy/`. Component sources (Apache, MariaDB, PHP, Perl)\nare never vendored — they are official tarballs fetched at build time.\n\nA runtime tree (all four services under one prefix, default `/opt/lampp`) exists only after\n`createstack-rs` builds an installer or the official XAMPP installer is run. Read\n`xampp_doctor.runtime.installed` before assuming anything:\n\n- `true` — drive it with `xampp_service_*`, `xampp_logs_read`, `xampp_db_query`, `xampp_config_read`.\n- `false` — say that no XAMPP runtime is installed and offer `xampp_build_plan` → `xampp_build`\n  (needs the base tarballs and gcc/make) or the official installer. **Do not install distribution\n  `apache2`/`mariadb-server` and present them as XAMPP**: different paths, configs and service\n  names, and `xampp_*` only drives its own tree.\n\nThe build metadata (`metadata/versions/*.ini`, component recipes) is located at run time:\n`BITNAMI_ROOT`/`XAMPP_ROOT`, then `~/.local/share/mcode/xampp`, then the working directory and its\nancestors, then the executable's ancestors. The server sets `BITNAMI_ROOT` for every call, so the\ntools work from any session directory. From a bare shell, run inside `crates/xampp` or export\n`BITNAMI_ROOT=$PWD`.\n\n## Build a stack\n\nThe order is always: list → inspect → plan → build.\n\n```\nxampp_stack_list\nxampp_stack_info    stack=xamppunixinstaller85stack\nxampp_build_plan    stack=xamppunixinstaller85stack\nxampp_build         stack=xamppunixinstaller85stack simulate=false\n```\n\n- `xampp_build` defaults to `simulate:true`: it returns the plan and touches nothing.\n- `simulate:false` **does real work**: it extracts the base tarball and runs the per-component\n  recipes (gcc/make) into the output tree.\n- `build_type`: `fromTarball` (default), `fromSource`, `fromSourceComplete`, `continueAt`.\n  `output_dir` overrides `BITNAMI_OUTPUT_DIR`.\n- A build needs the base tarballs named in `metadata/versions/base_tarballs.ini` on disk and a working\n  C/C++ toolchain; `xampp_env_report` shows the search paths and the compiler it resolves, and\n  `xampp_doctor` reports the toolchain checks.\n\nParallelism: nothing here is parallel — one component at a time, in plan order. Do not start a second\nbuild against the same output directory.\n\n## Operate the services\n\n```\nxampp_service_status    service=all|apache|mysql|mariadb|proftpd|ftp\nxampp_service_start     service=apache\nxampp_service_stop      service=all\nxampp_service_restart   service=mariadb\nxampp_http_probe        host=127.0.0.1 port=80 path=/\n```\n\nStatus is pidfile-driven, exactly like `ctlscript.sh`. Start/stop keep the ctl.sh exit codes inside\nthe JSON envelope: **3 = could not start, 4 = could not stop**; a stopped service answered with\n`already running`/`not running` is not an error. Start all three in the fixed order\n(apache → mysql → proftpd) by omitting `service`.\n\nAfter a start, verify with `xampp_http_probe` — a listening port is not the same as serving. For a\ndatabase, `xampp_db_query sql=\"SHOW DATABASES\"` goes through the bundled `bin/mysql` client over the\nlocal socket.\n\n## Diagnose\n\n| question | tool |\n| --- | --- |\n| Why won't Apache start? | `xampp_doctor`, then `xampp_logs_read service=apache` |\n| Is the config what I think? | `xampp_config_read path=etc/httpd.conf` |\n| Which compiler will the build use? | `xampp_env_report stack=…` |\n| Is the database up and reachable? | `xampp_service_status service=mysql`, then `xampp_db_query` |\n| Why did the build stop? | the failing component in `xampp_build_plan` output, then the recipe log |\n\n`xampp_logs_read` tails `logs/error_log` (Apache), `var/mysql/mysqld.log` (MariaDB) or the ProFTPD\nstart log; `lines` defaults to 50, capped at 1000. `xampp_config_read` keeps every path inside the tree and rejects escapes\nthe install directory, so `../../etc/passwd` is an error, not a read.\n\n## Requirements and limits\n\n- An XAMPP install tree (`XAMPP_INSTALLDIR`, default `/opt/lampp`) with `bin/httpd`,\n  `bin/mysqld_safe`, `sbin/proftpd` and their configs — `doctor` lists what is missing.\n- The `xampp-agent` binary: `cargo build -p xampp` (binary in `target/release/`), installed at\n  `~/.mcode/bin/xampp-agent`, or pointed at with `XAMPP_AGENT_BIN`.\n- Builds additionally need the base tarballs and gcc/make; nothing here downloads anything.\n- Every tool shells out to the local install; there is no remote-host support and no package manager.\n\n## Rules\n\n- Run `xampp_doctor` before blaming a service: most \"won't start\" failures are a missing binary, a\n  missing config or a port already held (`doctor` reports listening ports).\n- `simulate:false` writes a full tree and can take a long time.\n- Read the log before editing a config; `xampp_logs_read` is cheap and usually names the line.\n- Report the ctl.sh exit codes as they come (3/4) instead of translating them to a generic failure.";
