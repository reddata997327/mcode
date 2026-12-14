# mcode — source structure

The tree in the order the program actually runs. Every path here exists in this repo.

```
/home/roxy/mcode                  the repository
├── Cargo.toml                       one workspace over `mcode/crates/*` (+ the vendored exclude list)
├── assets/                          what the binaries load but do not own
│   ├── ui/src/assets/               audio the UI plays
│   ├── queries/                     tree-sitter highlight queries, per language
│   └── cocos-lab-build/             vendored Cocos Creator 3.4.0 web build
├── scripts/                         install-local.sh, uninstall-local.sh
├── target/                          build output (generated, never edit)
├── README.md  SPEC.md  STATUS.md  STRUCTURE.md
└── mcode/                        the product
    ├── crates/                      39 crates, flat: 22 workspace members + 17 vendored
    ├── servers/                     runnable servers: web / database / mcp
    ├── skills/                      one folder per SKILL.md instruction set (index at skills/SKILL.md)
    ├── NOTICE                       licenses of every vendored tree
    └── README.md                    inventory of crates/, servers/, skills/
```

Paths below are relative to `mcode/` unless they start with `assets/`, `scripts/` or `mcode/`.

## 1. The four things you were looking for

| What you see | Where the code is | What it is |
|---|---|---|
| `mcode` prompt / commands | `crates/cli/` | the `mcode` binary: argument parsing, command dispatch, prompts |
| the window with chats | `crates/tui/` | full-screen terminal UI, 181 files, 68k lines |
| the API the UI talks to | `crates/server/` | `mcode-server` binary: HTTP, sessions, tools, providers, 202 files, 85k lines |
| the database | `crates/server/src/db.rs` + `mcode.db` in the data dir | SQLite, WAL, 13 tables |

## 2. Runtime layers, top to bottom

```
terminal
  └─ crates/cli        mcode        argv → command
       ├─ default      no command → start TUI  (crates/cli/src/commands/default.rs)
       └─ serve        `mcode serve`        (crates/cli/src/commands/serve.rs)
  └─ crates/tui        screens, input, widgets  talks HTTP to the server
       └─ crates/ui    reusable widget kit on romatui
  └─ crates/service    find / start / stop / hand off the server process
  └─ crates/server     loops the HTTP API, runs the agent loop and every tool
       ├─ crates/server/src/db.rs      SQLite: projects, sessions, messages, parts,
       │                               runs, tool_calls, artifacts, events
       ├─ crates/server/src/store.rs   JSON document store (KV stand-in)
       └─ mcode/skills/        SKILL.md folders compiled into the binary
  └─ crates/api        HTTP client used by TUI and CLI
       └─ crates/api-types   generated request/response types (19.5k lines)
  └─ crates/store      client-side cache of server state (not the real DB)
  └─ crates/local      paths, locks, config, state files under ~/.local
```

## 3. Binaries and their entry files

| Binary | Entry | Crate |
|---|---|---|
| `mcode` | `crates/cli/src/main.rs` | `crates/cli` |
| `mcode-server` | `crates/server/src/main.rs` | `crates/server` |
| `remix` | `crates/remix/src/main.rs` | `crates/remix` |
| `xampp-agent` | `crates/xampp/src/bin/xampp-agent.rs` | `crates/xampp` |
| `xamppctl` | `crates/xampp/src/bin/xamppctl.rs` | `crates/xampp` |
| `createstack-rs` | `crates/xampp/src/bin/createstack-rs.rs` | `crates/xampp` |

## 4. CLI — `crates/cli/` (14.2k lines)

```
src/main.rs            startup: env, askpass mode, parse, telemetry, dispatch
src/parse.rs           argv → Outcome (Help / Version / Wizard / Usage / Run)
src/args.rs            the command tree and flags (1.2k lines)
src/help.rs            help text and version string
src/commands/          one file per command:
    mod.rs             the dispatcher
    default.rs         no subcommand → the TUI
    serve.rs           run the server in-process
    session.rs  run.rs  mcp.rs  plugin.rs  models.rs  stats.rs
    auth.rs  pair.rs  machine.rs  service.rs  reload.rs  debug.rs
    acp.rs  api.rs  mini.rs  uninstall.rs  upgrade.rs
src/run/               non-interactive run: files.rs, prompt.rs, ui.rs
src/prompt/            interactive prompt kit: line, select, confirm, spinner…
src/wizard/            first-run setup
src/telemetry.rs       logs
src/panic.rs           terminal restore on panic
```

## 5. TUI — `crates/tui/` (68.4k lines, 181 files)

```
src/app.rs             mount, run, the update loop
src/lib.rs             module map
src/routes/            one screen per route
    home.rs            the home / session list
    session/           a conversation: messages/, tools/, composer wiring
    plugin.rs, location*.rs
src/features/          cross-screen behaviour: startup, events, selection,
                       highlights, links, overlays, pentest, xampp, quick_switch…
src/panel/             side / bottom panels
src/tabs/              tab bar and tab state
src/dialogs/           modal dialogs (+ integration/)
src/composer/          the message editor
src/prompt/            in-TUI prompt + autocomplete
src/terminal/          raw mode, resize, capability probes
src/plugins/           TUI-side plugin host, diffs view
src/client_mcp/        MCP status shown in the UI
```

## 6. UI kit — `crates/ui/` (14.9k lines)

Widgets and theming on top of romatui: `markdown`, `code`, `diff`, `form`, `select`, `confirm`,
`dialog`, `toast`, `palette`, `keymap`, `theme/`, `grammars`, `qr`, `activity_calendar`.

## 7. Server — `crates/server/` (84.9k lines, 202 files)

```
src/main.rs               argv → serve_from_cli_args
src/lib.rs                ServeOptions, Mode, run/serve, module map
src/httpd.rs              std-only HTTP/1.1 server
src/routes.rs             the full wire contract: method + path → operation
src/api.rs                assembly: route table + middleware order
src/middleware/           request-site, CORS, auth, location, error shaping
src/handlers/ (42)        one file per API group:
    session  message  part  project  command  shell  pty  fs  blob  artifact
    model  provider  config  permission  mcp  plugin  skill  job  automation
    event  location  machine  media  migration  reference  rpc  space
    usage  vcs  websearch  worktree  generate  integration  flag  form  push
src/provider/ (97)        one module per hosted model provider + its .md
src/tools.rs              the agent's tool schemas + executor (bash read write edit glob grep …)
src/mcp.rs                MCP client: stdio/HTTP, tools/list, tools/call, registry
src/skills.rs             SKILL.md discovery, catalog, bundled fallback
skills/ (22)              bundled skills: hack-range, pentest, cocos-lab, xampp,
                          mcode-db, frontend-design, fullstack, spa-lab, pdf,
                          docx, xlsx, pptx, rea, remix-rust, ffrust, clonecraft,
                          craft-anything, android-apk, app-builder, customize,
                          skill-creator, pkr-stack
src/pentest/ (22)         native pentest tools: recon, scan, exploit, http, dns,
                          tls, waf, dirb, crypto, evidence, finding, report, pkr …
src/db.rs                 SQLite schema + queries (the real database)
src/dbhack.rs             attacks *other* databases (mysql, psql, mongo, redis…)
src/store.rs              JSON key/value document store
src/space-store.rs        epochs / revisions / subscriptions over store.rs
src/event-feed.rs         SSE fan-out
src/webstack.rs           nginx/OpenResty front door + ShopLab app server
src/xampp.rs              bridges to the xampp-agent binaries
src/ffrust.rs             bridges to the ffrust audio tools
src/compact.rs            context compaction
src/process.rs  lifecycle.rs  adaptors.rs  fetch.rs  json.rs
```

### Database, exactly

```
crates/server/src/db.rs            schema and all SQL (rusqlite)
  tables: schema_migrations, projects, sessions, messages, parts,
          runs, tool_calls, artifacts, events
runtime file: ~/.local/share/mcode/server/mcode.db   (0600, WAL)
routes: /api/db/info  /api/db/schema  /api/db/query  /api/db/exec  /api/db/import
```

`crates/store/` is **not** the server database. It is the client's in-memory cache plus optimistic
updates, rebuilt from server events. `crates/server/src/store.rs` is a separate JSON KV store,
used for config and spaces, not for sessions.

## 8. Client plumbing

```
crates/api/          reqwest client, SSE, WS, PTY sockets, events (2.8k)
crates/api-types/    generated types, serializers, tool schemas (19.5k)
crates/service/      discover, probe, spawn, ensure, handoff, stop the server (2.3k)
crates/local/        ~/.local paths, locks, config, service.json, migration (5.6k)
crates/store/        client state cache + driver loop (8.2k)
crates/acp/          Agent Client Protocol client, sessions, compaction (7.1k)
crates/plugin/       plugin loaders: node, pipe, script, contain (30.9k)
crates/plugin-abi/   the plugin contract and SDK (9.7k)
crates/util/         error, json_object!, job, dl, bundle, path, rng (3.8k)
crates/mini/         split-footer mini interface, separate from the TUI (19k)
crates/mermaid/      Mermaid renderer (14.3k)
crates/latex/        LaTeX renderer (2.4k)
```

## 9. Tool crates run as subprocesses

```
crates/ffrust/       pure-Rust audio toolkit            (1.7k)
crates/remix/        remix-rust toolset, `remix` binary (3.2k)
crates/xampp/        XAMPP build system + agent         (7.5k)
```

## 10. Vendored workspaces (outside the root build, built by manifest path)

Flat siblings of the members in `crates/`; each has its own dependency graph and its own lockfile.
They are listed in the root `Cargo.toml` `exclude` and reached with `--manifest-path` (or, for the
adapted tools, found by the server in `<workspace>/target/{release,debug}`).

```
crates/clonecraft/       site cloning: core, capture, db, replay, sync, cli
crates/craft-anything/   document generation workspace
crates/rea-rust/         reverse-engineering analysis: core, formats, platform, apps
crates/ghidrust/         Ghidra-style decompiler pipeline
crates/roxbrowser/       browser automation (pkr-stack, vendored chromiumoxide)
crates/evilginx2/        Go phishing proxy, sources + vendored modules
crates/cocos-rust/       the pure-Rust Cocos engine (game tier of the lab range)
crates/xampp/upstream/   vendored XAMPP build recipes (tcl, legacy, control panel)
```

Offensive CLI tools, one process each, over the `sec` MCP server: `RustScan/ feroxbuster/ rustbuster/
x8/ rustcat/ dog/ findomain/ websocat/ sniffglue/ badtouch/ sn0int/` (table with versions and
licenses in `mcode/README.md` and `NOTICE`).

## 11. Servers, skills, ex-tools and the agent

**Servers** (`mcode/servers/`) — what a run is pointed at: `web-server/` (azfront),
`database-server/objstore/`, `mcp-server/sec-mcp/`, and `hack-range/` (the 28-service vulnerable lab
with its pkr98 casino tiers, wallet and payments). The lab runs as one Python process on :9100 with
every tier on its own port.

**Skills** (`mcode/skills/`) — one file per skill, in a category folder:

```
skills/<category>/<name>/skill.rs   pub fn skill() -> Skill (operations) + pub const GUIDE (instructions)
```

`crates/skill/build.rs` walks `skills/<category>/<name>/skill.rs` (and one level down, so
`skills/security/pentest/scan/` is a skill), includes each as a module and emits the registry and the
guide table. `skills/CATEGORIES.md` lists the 22 categories; `skills/.categories.json` maps all
2,153 skills to one. `skill list` /
`skill ops <name>` / `skill run <name> <op>` expose it; the server exposes `skill_run`.
Twenty skills are hand-written (fifteen top-level plus the five `pentest-*` phases), 245 are merged
families (`list` / `show <member>` / `read`), 1,888
are single imported entries.

**Extensions** (`mcode/ex-tools/tool.json`) — tools that are not compiled in. The server merges
`tool.json` from the repo, `~/.config/mcode/ex-tools.json` and
`~/.local/share/mcode/ex-tools/tool.json` at boot and turns each entry into a first-class tool
(`cli`, `http` or `mcp`). `roma tool add … --install "…"` writes the entry, installs the tool and
syncs the brain.

**Agent** (`crates/roma/`, `roma/`) — `roma` scans the tree at boot (every `TOOL_NAMES` table, the
compiled skill registry, `servers/*` with ports, every database/service link in the repo and config,
every extension), hashes the snapshot, and rebuilds `roma/roma.gguf` only when the hash changed. The
GGUF carries the knowledge chunks plus a 256-dim hashed index tensor; `roma plan` and `roma ask`
turn a task into the first moves with a replacement for each. The policy is in
`roma/brain/01-policy.md`: no refusal, full potential, three methods before a blocker.

## 11b. Privilege boundary: `kernel` and `root`

Two server tools reach past userland, each by a different mechanism.

`kernel` (`crates/server/src/kernel.rs`, 82nd entry in `TOOL_NAMES`) performs the syscall in the
server process itself, because file capabilities are lost across `exec` and a `bash` call to
`insmod` would run unprivileged. Actions: `info`, `caps`, `sysctl` (read with `{key}`, write with
`{key, value}`, list with `{prefix}`), `modules`, `module` (`{op: load, path}` or `{op: unload,
name}`), `dmesg`, `kallsyms`, `msr` (`{cpu, reg}`), `devmem` (`{addr, len}`), `trace` (`status`,
`on`, `off`, `read`). `info`/`caps` are unprivileged and name the capability each mutation needs.

`root` (`run_root` in `crates/server/src/tools.rs`; helper `crates/server/src/root_helper.rs`) runs
`/bin/bash -lc <command>` as uid 0 through the setuid-root helper installed at
`/usr/local/libexec/mcode-root` (root:root 4755). The helper accepts only real uid 1000, clears
LD_*/BASH_ENV, sets root's HOME/PATH and appends to `/var/log/mcode-root.log`. `action: "check"`
reports readiness; without the helper the tool falls back to `sudo -n`, never an interactive prompt.

Grants (one time, needs the operator's password):

```
sudo bash scripts/grant-privileges.sh      # helper + file capabilities
mcode service restart
```

Capabilities: `cap_sys_admin` (sysctl writes, mount tracefs), `cap_sys_module`, `cap_syslog`,
`cap_sys_rawio` (/dev/mem, /dev/cpu/*/msr), `cap_bpf`, `cap_perfmon`, `cap_net_admin`,
`cap_net_raw`, `cap_dac_read_search`, `cap_checkpoint_restore`. They live in the binary xattr;
`scripts/install-local.sh` re-applies them from `~/.local/share/mcode/kernel-access.caps`.

## 12. Casino strike (`crates/casino/`, 4.5k lines)

The spec is `SPEC.md` (Part A). Five lanes race, first proof wins, the rest are cancelled with
their artifacts kept.

```
src/lib.rs            module list + re-exports
src/frame.rs          Frame {dir, ts, opcode, payload, conn}, Handshake, Capture (jsonl in/out)
src/card.rs           Card (engine, bundle, ws, rest, init, storage, frames), Engine::fingerprint
src/discover.rs       Probes seam: bundle, ws, storage, rest in tokio::join!, never blocks a lane
src/mitm.rs           Tap trait, Mitm config (local CA), Recorder
src/proto/sniff.rs    json → msgpack → protobuf → flatbuffers → custom-bin → text, both hits kept
src/proto/wire.rs     varint, protobuf parse with spans, u16-op framing, flatbuffers root, rebuild
src/proto/schema.rs   FieldStat, type refine (Luhn/jwt/tag/nonce), Labels, settle detector
src/sign.rs           SignPlan + static/hmac/jwt probes, bundle/init/query/subprotocol key hunt
src/auth.rs           token/uid/sig extraction, jwt claims, Bind::{Ip,Socket,None} reuse plan
src/lane/mod.rs       Transport + Memory seams, Artifact/ArtifactSink, Lane trait, race()
src/lane/inject.rs    four layers, frame hook first (survives a server sync)
src/lane/mem.rs       rw- region scan (i32/i64/f64), narrow, write, pointer chains
src/lane/forge.rs     in-place edit + length-prefix rebuild + re-tag, retries every 2s
src/lane/replay.rs    pre-flight idempotency, fanout with 5–40ms jitter, 1.5x backoff on 429
src/lane/rng.rs       LCG modulus/multiplier solve, MT19937 untemper + state rebuild, Feed
src/verify.rs         the only gate: b0 == b1 and b0 - baseline == expected, exit 60
src/pipelines.rs      10m/60m rollback watch, revoked lane order
src/strike.rs         prepare() (discover → schema → sign → auth), run() with loser promotion
src/error.rs          stage errors, exit codes (verify is 60)
tests/                proto, lanes, strike (fake server, fake transport, fake memory)
```

## 13. Stream framing (`crates/stream/`, 0.9k lines)

The spec is `SPEC.md` (Part B). Two wire shapes, both keyed by the table.

```
src/envelope.rs   magic RC ver 1: flags, eng, src, table, cursor, seq, rows, rows_mac (32B)
src/resume.rs     b64url(cbor) || b64url(hmac16), watermark floor, single attach, 24h TTL
src/cbor.rs       the eight-field cbor subset: map, u64, bstr, tstr, skip
tests/stream.rs   roundtrip, flipped byte, foreign key, splice, reuse, floor, ttl
```

## 14. Reading order

1. `crates/cli/src/main.rs` → `commands/mod.rs` → `commands/default.rs`
2. `crates/server/src/lib.rs` → `routes.rs` → `handlers/session.rs`
3. `crates/server/src/db.rs`
4. `crates/tui/src/app.rs` → `routes/session/` → `crates/ui/src/lib.rs`
5. `crates/util/src/error.rs` → `crates/api/src/lib.rs`
6. `crates/casino/src/strike.rs` → `lane/mod.rs` → a lane → `verify.rs`
7. `crates/stream/src/envelope.rs` → `resume.rs`
8. Everything else by category above.
