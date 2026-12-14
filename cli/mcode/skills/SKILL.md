---
name: skills
description: The table of contents for the skill tree: every skill is one skill.rs, with its instructions in GUIDE and its operations in Rust. Hand-written skills are listed here; the imported collection is resolved by name.
index: true
---

# Skills

One file per skill, grouped by category:

```
skills/<category>/<name>/skill.rs   `pub fn skill() -> Skill` (the ops) + `pub const GUIDE` (the instructions)
```

The folder is a location, never part of the name: a skill is named by the `name:` field in its
file. A nested phase stays inside its umbrella (`security/pentest/recon` is `pentest-recon`).
`CATEGORIES.md` lists the categories; `.categories.json` maps every skill to one.

`skill list` prints every skill, `skill ops <name>` its operations, `skill run <name> <op>` runs
one, and `skill run <name> guide` prints its instructions. The server exposes the same registry
as the `skill_run` tool; the agent's brain (`roma`) indexes all of them and answers with
`roma ask "<task>"`.

## Hand-written skills

| skill | what it does |
| --- | --- |
| `data/mcode-db` | The session database: tables, schema, and read queries. |
| `dev/clonecraft` | Clone a live site: record HARs into a contract, mirror it, serve it, diff two captures. |
| `dev/craft-anything` | Rebuild an artifact from what it does: binaries, APKs, games, sites, firmware, databases. |
| `dev/dev` | The development loop: status, diff, log, commit, worktree, dependency and size report. |
| `dev/remix-rust` | Ethereum mainnet tooling: chain state, balances, gas, transactions, contracts. |
| `docs/docs` | Read and write office documents: docx, xlsx, pptx, pdf. |
| `gamedev/cocos-lab` | Serve the vendored Cocos Creator web build and inspect its loader surface. |
| `infra/xampp` | The XAMPP stack: readiness, stacks, build, service control, logs, probes. |
| `media/ffrust` | The pure-Rust audio toolkit: probe, convert, trim, resample, gain, fade, waveform, concat. |
| `security/ghidrust` | Ghidra-class headless RE: load a binary, list functions, strings, disassemble, decompile. |
| `security/hack-range` | Run and control the deliberately vulnerable multi-tier range in servers/hack-range. |
| `security/pentest` | End-to-end offensive work: HTTP, port scan, DNS, TLS, JWT, hashing, findings, report. |
| `security/pentest-exploit` | Exploitation phase — drive sqlmap, hydra, metasploit, msfvenom, nikto with structured args. Use when the user asks to exploit a confirmed vulnerabilit |
| `security/pentest-recon` | Passive and active reconnaissance phase — find live hosts and subdomains for a target. Use when the user asks to enumerate subdomains, find hosts, do  |
| `security/pentest-report` | Generate the markdown pentest report from recorded findings. Use when the user asks for the report, a deliverable, a summary of findings, an engagemen |
| `security/pentest-scan` | Port scanning and service identification phase. Use when the user asks to scan ports, find open ports, identify services, fingerprint a host, run nmap |
| `security/pentest-web` | Web application penetration testing phase. Use when the user asks to test a website, find web vulnerabilities, probe an HTTP/HTTPS service, run dirb/c |
| `security/rea` | REA: reverse-engineer shipped artifacts — binaries, managed/Unity, Electron, APK, firmware. |
| `web/spa-lab` | Serve the single-page app lab and run its browser-side exploit. |
| `web/web` | Build and inspect the web: fetch a page, read it, list links and tables, scaffold an app. |

## Categories

| category | skills |
| --- | ---: |
| `dev` | 503 |
| `ai` | 279 |
| `productivity` | 203 |
| `cloud-microsoft` | 202 |
| `web` | 127 |
| `sales` | 111 |
| `misc` | 98 |
| `marketing` | 86 |
| `finance` | 76 |
| `data` | 75 |
| `media` | 70 |
| `cloud` | 53 |
| `devops` | 53 |
| `docs` | 49 |
| `design` | 47 |
| `security` | 38 |
| `infra` | 29 |
| `science` | 18 |
| `mobile` | 13 |
| `gamedev` | 11 |
| `telecom` | 11 |
| `blockchain` | 1 |

## Merged families

245 skills, each folding a family of same or similar skills into one file: `list` the
members, `show <member>` for one procedure, `read <member>/scripts/…` for its helpers. The
members' instructions are verbatim in `GUIDE`, one `## <member>` section each. `ai/agent`, `ai/agentic`, `ai/arize`, `ai/benchmark`, `ai/caveman`, `ai/claude`, `ai/codex`, `ai/context`, `ai/council`, `ai/eval`, `ai/gpt`, `ai/mcp`, `ai/memory`, `ai/minimax`, `ai/multi`, `ai/openai`, `ai/owasp`, `ai/prompt` …

## Imported collection

1888 skills imported from the Agent Skills Collection, deduplicated by name (the largest
source wins), with no family to merge into. Each is a single `skill.rs` with `GUIDE` (the
original procedure) and the ops `guide`, `files`, `read` and `script`; bundled scripts and
references stay beside it. They are not listed here one by one: use `skill list`, or
`skill ops <name>` once you know the name.
