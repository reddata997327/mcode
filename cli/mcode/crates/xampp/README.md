# xampp-build-rs — XAMPP build system, rebuilt in pure Rust

A 1:1 rebuild of the XAMPP Linux build system (the `createstack.tcl` Tcl/Itcl
tree in `ApacheFriends/xampp-build`) as a dependency-free Rust workspace,
plus a native Rust replacement for the `ctlscript.sh` service controller,
plus a **native AI-agent toolbox** (`xampp-agent`) so agent CLIs can build,
run and operate the whole stack without any external protocol.

## Layout

One package (lib `xampp_build_core`, three binaries), vendored from the original four-crate
workspace so it builds as a member of the mcode workspace:

```
src/                            xampp_build_core: planning, driving, service control,
                                JSON, and the agent runtime layer
src/bin/createstack-rs.rs       createstack.tcl port
src/bin/xamppctl.rs             ctlscript.sh port
src/bin/xampp-agent.rs          built-in AI-agent tools
tests/coverage.rs               registry coverage over every stack product
metadata/                       copied verbatim from the original tree
  versions/versions.ini         component versions        (PHP, Apache, ...)
  versions/revisions.ini        stack revisions           ([xamppstack] 82..86)
  versions/base_tarballs.ini    base tarball names per stack/platform
  components/general.ini        per-component metadata    (licenses, urls)
apps/xampp/                     installer XML recipes + RELEASENOTES (copied verbatim)
apps/nativeadapter/             native adapter XML + ctl scripts (copied verbatim)
tools/vtracker/frameworks       sample vtracker (phpMyAdmin 5.2.3, sourced from
                                apps/xampp/RELEASENOTES-85-linux-x64)
agent/AGENT-SKILL.md            copy-paste skill file for AI agent CLIs
```

The build data is located at run time: `BITNAMI_ROOT`, then
`~/.local/share/mcode/xampp` or `~/.mcode/xampp` (where the mcode install script copies
`metadata/`, `apps/` and `tools/`), then the current directory and the executable's ancestors.

## Binaries

### `createstack-rs` (port of `createstack.tcl`)

Same CLI contract as the Tcl original:

```sh
createstack-rs help
createstack-rs getStackVersion    xamppunixinstaller85stack linux-x64   # 8.5.13-1
createstack-rs getBaseTarball     xamppunixinstaller82stack linux-x64   # xampp82-linux-x64-20261123
createstack-rs getStackInstallerName xamppunixinstaller82stack linux-x64
                                  # xampp-linux-x64-8.2.36-1-installer.run
createstack-rs logComponents      xamppunixinstaller83stack linux-x64
createstack-rs checkLicenses      xamppunixinstaller82stack linux-x64
createstack-rs buildTarball       xamppunixinstaller85stack linux-x64   # compiles for real
createstack-rs pack               xamppunixinstaller82stack linux-x64
```

Supported actions: `pack`, `quickpack`, `debugpack`, `build`,
`buildComponents=...`, `buildComponentsWithPreparefordist=...`,
`buildTarball`, `buildReadme`, `checkLicenses`, `download`,
`generateReleaseData`, `getBaseTarball`, `getStackVersion`,
`getStackInstallerName`, `getUnattendedOptions`, `logComponents`,
`getBasePlatformName`, `logBundledComponents`,
`logBundledComponentsAndDependencies`, `logProperties`, `logTarballs`,
`logApplicationTarballs`, `logPackTarballs`, `tarOutput`, `release`,
`remoteBuildTarball`, `extract`, plus the OTHER_TOOLS entries
(`getStacksForComponent`, `getStackInfo`, `checkBaseTarballs`, ...).

### `xamppctl` (port of `ctlscript.sh`)

```sh
xamppctl help
xamppctl start                 # apache, mysql, proftpd in ctlscript.sh order
xamppctl status apache
xamppctl restart mysql
xamppctl status --json         # machine-readable status (agent mode)
```

Service layout matches the installer output (`/opt/lampp`, override with
`XAMPP_INSTALLDIR`): httpd pid `/opt/lampp/logs/httpd.pid`, mysqld pid
`/opt/lampp/var/mysql/mysqld.pid`, proftpd pid `/opt/lampp/var/proftpd.pid`.
Exit codes keep the ctl.sh conventions (3 = could not start, 4 = could not
stop).

### `xampp-agent` (built-in AI-agent tools — native, no MCP)

One binary exposes the whole stack as JSON tools that any agent CLI can call
(Claude Code, Cursor, Aider, any framework that can run a command). Full
guide and agent-ready playbook: [`agent/AGENT-SKILL.md`](agent/AGENT-SKILL.md).

```sh
xampp-agent tools                              # catalog (JSON, 14 tools)
xampp-agent doctor                             # readiness report
xampp-agent stack_info stack=xamppunixinstaller85stack
xampp-agent build_plan stack=xamppunixinstaller86stack   # dry-run plan
xampp-agent build stack=xamppunixinstaller85stack simulate=false
xampp-agent service_start service=apache
xampp-agent http_probe port=80 path=/
xampp-agent call db_query '{"sql":"SHOW DATABASES"}'
xampp-agent console                            # persistent JSON-line stdio REPL
```

Contract: stdout carries only the JSON result, all progress/log chatter goes
to stderr; exit 0 = ok, 1 = tool error, and the service tools mirror the
ctl.sh codes (3/4/8). Console mode runs every call in an isolated subprocess,
so even real builds cannot corrupt the JSON line protocol. All 14 tools:
`doctor, stack_list, stack_info, build_plan, build, service_status,
service_start, service_stop, service_restart, logs_read, http_probe,
db_query, config_read, env_report`.

## Tcl → Rust module map

| Tcl original | Rust |
| --- | --- |
| `bitnami::iniFileGet`, `metadata/*.ini` | `ini` + `metadata/` |
| `src/versions.tcl` (`versions::get`, `revisions::get`) | `versions` |
| `src/color.tcl` (`message`) | `message` |
| `src/common.tcl` (`buildEnvironment`, `vtrackerParser`) | `env`, `vtracker` |
| component classes (`xamppLibrary`, `pearprogram`, `cpanLibrary`, ...) | `component`, `registry` |
| per-component `build`/`install`/`configureOptions` | `recipes` |
| `src/stacks.tcl` (`stack` class, `findTarball`, `compressTarball`) | `stack`, `planner`, `naming` |
| `src/xamppstacks.tcl` (Linux installer stacks + products) | `stacks_xampp` |
| `src/createstack.tcl` (dispatch + actions) | `actions`, `bin/createstack-rs.rs` |
| `logexec` / `extract` / `make` | `driver` |
| `base/bitnami/ctlscript.sh` + per-service `ctl.sh` | `bin/xamppctl.rs`, `agent` |
| (new, agent-facing) | `json`, `agent`, `bin/xampp-agent.rs` |

## Behavior notes (where the port reconstructs)

* **Real builds**: `buildTarball` / `build` compute the exact component
  order, compilation environment (`CFLAGS`/`LDFLAGS`/... from
  `linux64XamppInstallerStack::setCompilationVariables`) and per-component
  recipes, then drive real processes (`tar`, `./configure`, `make`,
  `make install`, `strip`) exactly like the Tcl `logexec` chain. Without the
  third-party tarballs in `/tmp/tarballs` the actions fail with the original
  `tarballNotFoundError` wording.
* **PEAR modules**: the stripped source tree ships only a few PEAR class
  definitions; their versions resolve from the tarball name at build time
  (empty until a real build provides one).
* **phpMyAdmin version**: comes from the vtracker (`tools/vtracker/frameworks`),
  which is not part of the stripped tree. Provide the file (or
  `BITNAMI_VTRACKER_FRAMEWORKS_FILE`) to resolve it.
* **`logBundledComponents` order**: the Tcl original sorts by generated
  object instance names (non-deterministic); the port sorts by name+version.
* **`release`/`pack`** need a real InstallBuilder binary
  (`BITNAMI_INSTALLBUILDER_BIN` or `/opt/installbuilder/bin/builder-linux-x64`);
  without it you get a fatal error, mirroring the Tcl flow's dependence on
  the `builder` tool.
* **phpMyAdmin `config.inc.php` substitutions** are applied via `sed` in the
  recipe (the original used Tcl `substituteParametersInFile`).

## Environment variables honored (subset of the originals)

`BITNAMI_ROOT`, `BITNAMI_VERSIONS_INI_FILE`, `BITNAMI_REVISIONS_INI_FILE`,
`BITNAMI_VTRACKER_FRAMEWORKS_FILE`, `BITNAMI_BUILD_DIRECTORY`,
`BITNAMI_BINARIES_DIRECTORY`, `BITNAMI_TARBALLS`, `BITNAMI_OUTPUT_DIR`,
`BITNAMI_SRC_DIR`, `BITNAMI_BUILDDEP_DIR`, `BITNAMI_PROJECT_DIR`,
`BITNAMI_INSTALLBUILDER_BIN`, `BITNAMI_NOCOLOR`, `BITNAMI_STDERR_MESSAGES`,
`BITNAMI_QUIET_MODE` (set internally, as in the Tcl flow), `XAMPP_INSTALLDIR`.

## Build and test

```sh
cargo build -p xampp --release     # three binaries, zero dependencies
cargo test  -p xampp               # parity tests against the metadata files
```

License: Apache-2.0 (matches the original build system; see `LICENSE`).
