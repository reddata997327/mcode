# mcode — the source tree

Everything the product *is* lives under this folder. Three siblings, one job each:

```
mcode/
├── crates/      Rust source — the agent (acp … util) and the binaries it ships (casino … xampp)
├── servers/     runnable servers the agent talks to or points a pentest at
└── skills/      SKILL.md instruction folders compiled into the binary
```

Around them, at the repo root: `assets/` (audio, tree-sitter queries, the vendored Cocos build),
`scripts/` (install / uninstall), `Cargo.toml` (the one workspace), and the docs.

## crates/

One flat folder. 22 crates are workspace members; the rest are vendored upstreams with their own
dependency graph, listed in the root `Cargo.toml` `exclude` and built with `--manifest-path`
(see `NOTICE` and the root README).

| Crate | What it is |
|---|---|
| `acp/` `api/` `api-types/` | agent-client protocol, HTTP client, generated request/response types |
| `cli/` | `mcode` — argv, commands, prompts |
| `tui/` `ui/` | the terminal UI and its widget kit |
| `server/` | `mcode-server` — HTTP API, agent loop, every tool, the SQLite DB |
| `service/` `local/` `store/` | process supervision, on-disk paths/config, client-side cache |
| `plugin/` `plugin-abi/` `util/` | plugin host, the ABI, shared helpers |
| `casino/` `ffrust/` `latex/` `mermaid/` `mini/` `remix/` `stream/` `xampp/` | tools: games, audio, documents, diagrams, eth, xampp stack |
| `skill/` | the skill ABI, the registry built from `skills/*/skill.rs`, the `skill` runner |
| `roma/` | the agent: scan → brain (`roma.gguf`) → plan; the `roma` runner |
| `llm/` | pure-Rust llama.cpp: GGUF, quants, tensor ops, LLaMA forward pass, tokenizer, sampler |

Vendored, not members: `RustScan/` `feroxbuster/` `rustbuster/` `x8/` `rustcat/` `dog/`
`findomain/` `websocat/` `sniffglue/` `badtouch/` `sn0int/` (offensive CLI tools, driven over the
`sec` MCP server), plus `clonecraft/` `craft-anything/` `rea-rust/` `roxbrowser/` `ghidrust/`
`evilginx2/` `cocos-rust/` (native tool workspaces and the game engine).

`skills/`, `ex-tools/` and `roma/` sit beside `crates/`: the registries the agent reads at boot.

## servers/

What a run is pointed at — real processes, real protocols, real databases:

| Folder | What it is |
|---|---|
| `hack-range/` | the 19-tier vulnerable range: `server.py` (all tiers, one process), `pkr98.py`, `wallet.py`, `payments/` |
| `web-server/` | `azfront`, the Front Door-style edge proxy (host routing, forwarded headers, WS) |
| `database-server/objstore/` | `objstore`, the S3-style object store |
| `mcp-server/sec-mcp/` | the `sec` MCP server: `portscan`, `dirb`, `fuzz`, `dnsq`, `subdomains`, `ws`, `sniff`, `brute`, `db`, `edge`, `pkr_stack`, `xampp` |
| `xampp/` | the runnable XAMPP lab stack: `lampp` controller, `lampp-mysqld` (real MySQL wire protocol on 3306 + JSON console), `lampp-httpd` (Apache-style + PHP subset interpreter + phpMyAdmin-lite), htdocs with the jazzcash shop target |

`hack-range/` is the deliberately vulnerable multi-tier range (HTTP, SMTP, IMAP, FTP, IRC, payments,
game tiers, one SQLite `range.db`): the runnable stack is `servers/hack-range/`, and the procedure
that drives it is `skills/hack-range/`.

## skills/

One file per skill:

```
skills/<name>/skill.rs   `pub fn skill() -> Skill` (the operations) + `pub const GUIDE` (the instructions)
```

`crates/skill/build.rs` builds the registry from `skills/*/skill.rs`, one level deep so an umbrella
phase (`skills/pentest/scan/`) is its own skill. The server runs the registry through `skill_run`,
the `skill` binary through `skill run <name> <op>`. `skills/SKILL.md` is the index (`index: true`, so
it is not itself a skill).

| Population | Count | What it is |
|---|---|---|
| hand-written | 15 | real implementations, instructions in `GUIDE`, references and scripts beside them |
| merged families | 245 | one skill per family (`telnyx` 235 members, `azure` 148, `ssh` 100, …): `list`, `show <member>`, `read` |
| single imported | 1,888 | Agent Skills Collection entries with no family |
| nested phases | 5 | `pentest-recon` … `pentest-report` under `skills/pentest/` |

The hand-written set:

| Skill | What it is |
|---|---|
| `hack-range/` | the procedure + drivers for the range in `servers/hack-range/` (tier map, flaws, exploit chain, reset) |
| `pentest/` + `pentest-*/` | HTTP/scan/DNS/TLS/JWT/findings/report, plus the five phase playbooks |
| `spa-lab/` `cocos-lab/` `xampp/` | the browser-side labs and the XAMPP control surface |
| `ghidrust/` `rea/` `remix-rust/` | reversing, the frozen eth catalog, mainnet transactions |
| `clonecraft/` `craft-anything/` | site mirroring and app rebuild from captured traffic |
| `docs/` `web/` `dev/` | office documents, HTTP pages and scaffolding, the git/build loop |
| `ffrust/` `mcode-db/` | audio, the session database |

Imported and merged skills are not embedded in the prompt catalog: the server resolves one by name
on demand (`disk_skill`) and `roma` indexes all of them.

## Vendored security binaries

Built out-of-workspace, one process each, driven over MCP — never linked in, so GPL stays outside
the product (`NOTICE` has the per-tree licenses).

| Dir | Upstream | License | Binary | Version |
|---|---|---|---|---|
| `crates/RustScan/` | RustScan/RustScan | GPL-3.0-only | `rustscan` | 2.4.1 |
| `crates/feroxbuster/` | epi052/feroxbuster | MIT | `feroxbuster` | 2.14.0 |
| `crates/x8/` | Sh1Yo/x8 | GPL-3.0-or-later | `x8` | 4.3.1 |
| `crates/rustcat/` | robiot/rustcat | GPL-3.0-only | `rcat` | 3.0.0 |
| `crates/rustbuster/` | phra/rustbuster | GPL-3.0 | `rustbuster` | 3.0.3 |
| `crates/dog/` | ogham/dog | MPL-2.0 | `dog` | 0.2.0-pre |
| `crates/findomain/` | Findomain/Findomain | GPL-3.0 | `findomain` | 11.0.0 |
| `crates/websocat/` | vi/websocat | MIT | `websocat` | 1.14.2 |
| `crates/sniffglue/` | kpcyrd/sniffglue | GPL-3.0 | `sniffglue` | 0.16.2 |
| `crates/badtouch/` | kpcyrd/authoscope | GPL-3.0 | `authoscope` / `badtouch` | 0.9.0 |
| `crates/sn0int/` | kpcyrd/sn0int | GPL-3.0 | (cloned, not built) | — |
| `servers/web-server/` | in-tree | MIT | `azfront` | 0.1.0 |
| `servers/database-server/objstore/` | in-tree | MIT | `objstore` | 0.1.0 |

Installed to `~/.mcode/bin/`: `rustscan`, `feroxbuster`, `rustbuster`, `x8`, `rcat`, `dog`,
`findomain`, `websocat`, `sniffglue`, `authoscope` (also `badtouch`).

- `sniffglue` needs `sudo setcap cap_net_raw,cap_net_admin+eip ~/.mcode/bin/sniffglue`.
- `findomain` needs `libssl-dev`/`pkg-config`; `rustbuster` needs the `Cargo.lock` bump
  (`cargo update -p openssl-sys -p openssl -p mio -p net2`) — pinned `mio 0.6.19` sends a 6-byte
  `SocketAddrV4` to `connect(2)` and every request dies with `EINVAL`.

```
cd crates/<repo> && cargo build --release
```

## The `sec` MCP server

`servers/mcp-server/sec-mcp/server.py` speaks MCP over stdio:

| Tool | Backend |
|---|---|
| `sec_portscan` | rustscan |
| `sec_dirb` | feroxbuster |
| `sec_fuzz` | rustbuster (dir / fuzz / vhost / dns / tilde) |
| `sec_params` | x8 |
| `sec_netcat` | rcat |
| `sec_dnsq` | dog |
| `sec_subdomains` | findomain |
| `sec_ws` | websocat |
| `sec_sniff` | sniffglue (needs `cap_net_raw`) |
| `sec_brute` | authoscope / badtouch |
| `sec_http` | built-in HTTP client (4xx still returns the response) |
| `sec_db` | sqlite / mysql / redis (reads; writes gated) |
| `sec_pkr_stack` | the pkr-stack lab driver (start / stop / status / seed / fund / balance / token) |
| `sec_edge` | azfront (start / stop / status / routes) |
| `sec_tools` | version / path report |

Registered as `mcp.servers.sec`, persisted to `~/.local/share/mcode/server/state.json`.

```
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | python3 servers/mcp-server/sec-mcp/server.py
```
