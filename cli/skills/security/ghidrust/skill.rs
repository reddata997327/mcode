use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "ghidrust",
        summary: "Ghidra-class headless RE: load a binary, list functions, strings, disassemble, decompile.",
        dir: "mcode/skills/security/ghidrust",
        ops: &[
            Op { name: "load", summary: "Load a binary and write the analysis JSON.", usage: "load <file> [--out FILE]", run: load },
            Op { name: "info", summary: "Format, arch, entry, sections.", usage: "info <file>", run: |args| pass(args, "info") },
            Op { name: "functions", summary: "Functions with addresses and sizes.", usage: "functions <file> [--filter TEXT] [--limit N]", run: |args| pass(args, "functions") },
            Op { name: "strings", summary: "Recovered strings (and crypto constants).", usage: "strings <file> [--limit N]", run: strings },
            Op { name: "disasm", summary: "Disassembly at an address.", usage: "disasm <file> [--addr HEX] [--count N]", run: |args| pass(args, "disasm") },
            Op { name: "decompile", summary: "Pseudo-C for a function.", usage: "decompile <file> [--addr HEX] [--name FN]", run: |args| pass(args, "decompile") },
        ],
    }
}

fn run(args: &[&str]) -> Result<String, String> {
    let mut program = String::from("ghidrust");
    if !have(&program) {
        let local = home().join(".local/bin/ghidrust");
        if local.is_file() {
            program = local.display().to_string();
        }
    }
    sh_ok(&program, args)
}

/// Pass a subcommand through, translating `--flag value` pairs.
fn pass(args: &Args, command: &str) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    let mut argv = vec![command, file];
    for flag in ["filter", "limit", "addr", "count", "name", "va"] {
        if let Some(value) = args.val(flag) {
            let owned = format!("--{flag}");
            // keep the borrow alive: build a Vec<String> then map
            argv.push(Box::leak(owned.into_boxed_str()));
            argv.push(Box::leak(value.into_boxed_str()));
        }
    }
    run(&argv)
}

fn load(args: &Args) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    match args.val("out") {
        Some(out) => run(&["load", file, "--out", &out]),
        None => run(&["load", file]),
    }
}

fn strings(args: &Args) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    let limit = args.val("limit").unwrap_or_else(|| "80".into());
    run(&["search", file, "--strings", "--limit", &limit])
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# Ghidrust\n\nGhidrust is a pure-Rust reverse-engineering toolkit vendored at `crates/ghidrust`. Its `ghidrust`\nbinary is driven by eight native `roma-ghidrust*` tools; every call returns JSON.\n\n## Tools\n\nCall these through the `roma` aggregate: `{\"action\": \"roma-scan\", \"args\": {...}}`. The\n`roma-*` names below are actions of that one tool, not separate tools; `{\"action\": \"help\",\n\"tool\": \"roma-scan\"}` prints an action's arguments.\n\n| Tool | Use |\n| --- | --- |\n| `roma-ghidrust-load` | First look: format, architecture, sections, entry points. |\n| `roma-ghidrust-disasm` | Instructions from `addr`, bounded by the function; `detail`, `syntax`. |\n| `roma-ghidrust-analyze` | Auto Analysis: function discovery, stack, RTTI; optional `analyzers`. |\n| `roma-ghidrust-decompile` | Typed pseudo-C for the program or one function at `addr`. |\n| `roma-ghidrust-strings` | ASCII/UTF-16 strings, with `filter`. |\n| `roma-ghidrust-il2cpp` | `args`: `[\"meta\", \"/abs/global-metadata.dat\", \"--filter\", \"Camera\"]`, `[\"stubs\", ...]`, `[\"touch-map\", ...]`. |\n| `roma-ghidrust-net` | `args`: Ghidnet `connections`, `dig`, `capture`, `detect`, `pivot`, `rules`. |\n| `roma-ghidrust` | Any other subcommand as `args`: `project`, `xrefs`, `imports`, `rtti`, `inventory`, benches. |\n\nAll paths are absolute. Long analysis or decompile runs: raise `timeout_secs` (default 120, max 900).\n\n## Workflow\n\n1. **Identify.** `roma-ghidrust-load` on the sample. Note arch, bitness, sections and entry.\n2. **Find code.** `roma-ghidrust-analyze` with the default pipeline, or pick analyzers for a\n   narrower pass. Strings first when the target has not been unpacked: `roma-ghidrust-strings`\n   with a `filter`.\n3. **Follow references.** `roma-ghidrust` `{\"args\":[\"xrefs\",\"/abs/file\",\"--string\",\"ExitProcess\"]}`\n   for data xrefs, `function-at` for the owning function.\n4. **Decompile.** `roma-ghidrust-decompile` at the function start, then read it beside the\n   disassembly. Ghidrust names what it knows and leaves the rest unknown; do not fill gaps by\n   guessing.\n5. **Document.** Record findings with `roma-finding` and produce the report with `roma-report`.\n\n## Ghidnet\n\n`roma-ghidrust-net` handles process-attributed sockets and flows, capture parsing, ET Open/IDS\ndetection, and pivots into the offending image. Start with `tool_surface` via\n`{\"args\":[\"server-info\"]}` to confirm the build's surface, then `connections` or `dig`.\n\n## Rules\n\n- Ghidrust is evidence-driven: an empty result is an answer, not a failure to report as success.\n  Never invent functions, symbols, strings or decompiled types.\n- The binary is CPU-only in this tree (the experimental GPU feature is off). Build it with\n  `cargo build --release --manifest-path crates/ghidrust/Cargo.toml`; set `GHIDRUST_BIN` to use a\n  different build.\n- Ghidnet rules and captures belong in the engagement's work directory, not in the source tree.\n- The tools sit in the pentest category: use `roma-finding` for each result and keep the target's\n  hash/name in the finding detail.";
