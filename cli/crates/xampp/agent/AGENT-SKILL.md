# AGENT-SKILL: operating the XAMPP stack with `xampp-agent`

Native integration — **no MCP, no plugins**. The tools are built into the
`xampp-agent` binary itself. Any AI agent CLI that can run shell commands
(Claude Code, Cursor, Aider, Codex CLI, OpenClaw, LangChain shell tools,
desktop assistants with a terminal) can drive the full XAMPP lifecycle:
inspect stacks, plan and execute builds, start/stop the web / database / FTP
servers, verify HTTP serving, run SQL, and read logs and configs.

## 0. Orientation (run these first in a new session)

```sh
cd <this workspace>            # the xampp-build-rs checkout
export BITNAMI_ROOT="$PWD"     # lets stack/build tools find metadata/
./target/release/xampp-agent doctor      # readiness report
./target/release/xampp-agent tools       # full tool catalog (JSON)
```

If the binaries are missing: `cargo build --release` (pure std workspace,
builds in seconds, zero dependencies).

`doctor` is critical-first: `ok:false` with failing `critical:true` checks
means the install layout is incomplete (`XAMPP_INSTALLDIR` defaults to
`/opt/lampp`; point it at your tree, e.g.
`export XAMPP_INSTALLDIR=/bitnami/xamppunixinstaller85stack-linux-x64/output`).

## 1. Tool catalog (14 built-in tools)

| Tool | Args | Purpose |
| --- | --- | --- |
| `doctor` | — | Environment readiness: install layout, binaries, configs, service states, ports, toolchain, build root, tarball pools |
| `stack_list` | — | All stack products with version/revision/installer name |
| `stack_info` | `stack` | Full ordered component list (class, name, version, kind) |
| `build_plan` | `stack`, `build_type?`, `output_dir?` | Ordered build plan WITHOUT executing: tarballs, srcdirs, recipe commands, compile env |
| `build` | `stack`, `simulate?=true`, `build_type?`, `output_dir?` | Build; `simulate=false` extracts the base tarball and runs the real recipes (gcc/make) |
| `service_status` | `service?` | Pidfile status (apache/mysql/proftpd), JSON |
| `service_start` | `service?` (default all) | Start; exit 3 parity = could not start |
| `service_stop` | `service?` | Stop; exit 4 parity = could not stop |
| `service_restart` | `service?` | Stop (ignore errors) + start |
| `logs_read` | `service`, `lines?=50` | Tail the service log (error log / mariadb log / proftpd start.err) |
| `http_probe` | `host?=127.0.0.1`, `port?=80`, `path?=/`, `timeout_ms?=2000` | Raw HTTP GET — proves the web server actually serves |
| `db_query` | `sql`, `database?` | One-shot SQL via bundled `bin/mysql` over the local socket (`--batch`, tab-separated) |
| `config_read` | `path` | Safe read inside the install dir (`etc/httpd.conf`, ...), traversal rejected, 1 MB cap |
| `env_report` | `stack?` | Build directories, tarball search paths, exact CFLAGS/LDFLAGS/PATH the recipes see |

`service` names accept the ctl.sh aliases: `mysql`/`mariadb`,
`proftpd`/`ftp`.

## 2. Calling conventions (three native modes)

```sh
# (a) one-shot, key=value (numbers/booleans auto-typed)
xampp-agent stack_info stack=xamppunixinstaller85stack
xampp-agent http_probe port=8080 path=/dashboard/

# (b) one-shot with JSON args
xampp-agent call db_query '{"sql":"SHOW DATABASES"}'
xampp-agent call build '{"stack":"xamppunixinstaller85stack","simulate":false}'

# (c) persistent JSON-line console (stdio) — for programmatic harnesses
#     request:  {"id":1,"tool":"doctor","args":{}}
#     response: {"id":1,"ok":true,"result":{...}}
#     error:    {"id":2,"ok":false,"error":"unknown tool 'x'"}
#     exit:     {"cmd":"exit","id":9}
xampp-agent console
```

Hard contract (designed for agents):
* **stdout = JSON result only**. All progress/log output (core messages, and
  even `make` output during real builds) goes to **stderr**. Redirect stdout
  to a file or pipe it into `jq`/`python -m json.tool` — it always parses.
* **exit codes**: `0` ok, `1` tool error, and `service_*` mirror ctl.sh
  (`3` could not start, `4` could not stop, `8` config test fails). The
  service JSON also embeds `exit_code` so protocol consumers can ignore
  process codes if they prefer.
* **console isolation**: every console call runs in a child process with
  captured stdout, so even a real build cannot pollute the response stream.

## 3. Standard workflows

### A. Build a stack from source tarballs
```sh
xampp-agent doctor                                       # toolchain + build root
xampp-agent stack_info stack=xamppunixinstaller85stack   # what ships in 8.5.13
xampp-agent build_plan stack=xamppunixinstaller85stack   # dry-run: order + commands
xampp-agent build stack=xamppunixinstaller85stack simulate=false
xampp-agent build stack=xamppunixinstaller85stack simulate=false \
  output_dir=/srv/xampp85                                # custom output dir
```
Notes: `simulate` defaults to **true** — an agent must opt in to execution.
`build_type=fromTarball` extracts the base system tarball and rebuilds the
wrapper components (workspace, mariadbdata, skeleton, htdocs, nativeadapter,
manager, phpmyadmin) on top; `build_type=fromSource` compiles everything.
Tarballs are looked up in `/tmp/tarballs`, `/tmp/base-tarballs`,
`/tmp/compiled-tarballs` (override with `BITNAMI_TARBALLS`,
`BITNAMI_BASE_TARBALLS`). Missing tarballs fail with the original
`Not found tarball for ...` wording.

### B. Install the built tree and start serving
```sh
export XAMPP_INSTALLDIR=/srv/xampp85        # = the build output dir
xampp-agent doctor                          # critical checks now pass
xampp-agent service_start                   # apache, mysql, proftpd
xampp-agent service_status
xampp-agent http_probe port=80 path=/       # verify HTTP actually serves
xampp-agent logs_read service=apache lines=100
```

### C. Database access
```sh
xampp-agent db_query sql="SHOW DATABASES"
xampp-agent db_query sql="SELECT user,host FROM mysql.user" database=mysql
xampp-agent call db_query '{"sql":"CREATE TABLE t(id INT)","database":"test"}'
```
Output is `mysql --batch` (tab-separated, header row first) inside
`stdout`. Runs as root over the local socket; disable with
`XAMPP_AGENT_DISABLE_DB=1`.

### D. Health checks / troubleshooting loop
```sh
xampp-agent service_status                     # who is running (pidfile truth)
xampp-agent http_probe port=80                 # is the web server serving?
xampp-agent logs_read service=apache           # last 50 log lines
xampp-agent config_read path=etc/httpd.conf    # inspect config
xampp-agent service_restart service=apache     # bounce one service
```

## 4. Environment variables

| Variable | Meaning |
| --- | --- |
| `XAMPP_INSTALLDIR` | Install root for services/configs/logs (default `/opt/lampp`) |
| `BITNAMI_ROOT` | Build system root (`metadata/`, `apps/`) — required by stack/build tools |
| `BITNAMI_OUTPUT_DIR`, `BITNAMI_SRC_DIR` | Build output/src dirs (also accepted as tool args) |
| `BITNAMI_TARBALLS`, `BITNAMI_BASE_TARBALLS`, `BITNAMI_COMPILED_TARBALLS` | Tarball pools |
| `XAMPP_AGENT_DISABLE_DB` | Set to `1` to hard-disable `db_query` |

## 5. Safety notes for agent operators

* `build simulate=false` executes real compiler/tool commands — always run
  `build_plan` (or `build` with default `simulate=true`) first and review
  the recipe commands.
* `service_start/stop/restart` and `db_query` act on the live system. Use
  `XAMPP_INSTALLDIR` scoping and `XAMPP_AGENT_DISABLE_DB=1` in shared
  environments.
* `config_read` refuses paths that escape the install dir; `db_query` and
  `logs_read` fail with structured errors instead of crashing.
* exit-code parity means a shell `set -e` script sees failures exactly like
  the original ctl.sh controller.

## 6. Quick verification (all green = healthy integration)

```sh
bash scripts/test_xampp_agent.sh    # 29 assertions: AGENT_ALL_OK
bash scripts/test_xamppctl.sh       # ctl.sh parity: ALL_OK
cargo test --release                # 46 unit/parity tests
```
