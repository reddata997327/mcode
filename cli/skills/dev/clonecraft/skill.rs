use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "clonecraft",
        summary: "Clone a live site: record HARs into a contract, mirror it, serve it, diff two captures.",
        dir: "mcode/skills/dev/clonecraft",
        ops: &[
            Op { name: "record", summary: "Turn HAR captures into a replay contract.", usage: "record <capture.har> [--out contract.json] [--site HOST]", run: |args| flags(args, "record", 0) },
            Op { name: "mirror", summary: "Mirror a site to a directory.", usage: "mirror <url> --out DIR [--max-pages N]", run: mirror },
            Op { name: "serve", summary: "Serve a contract (and its mirror).", usage: "serve [contract.json] [--port N]", run: serve },
            Op { name: "diff", summary: "Diff two contracts.", usage: "diff <old.json> <new.json>", run: |args| two(args, "diff") },
        ],
    }
}

fn binary() -> Result<String, String> {
    if have("clonecraft") {
        return Ok("clonecraft".into());
    }
    let local = home().join(".local/bin/clonecraft");
    if local.is_file() {
        return Ok(local.display().to_string());
    }
    Err("clonecraft is not installed (cargo build --release --manifest-path mcode/crates/clonecraft/Cargo.toml)".into())
}

fn run(args: &[&str]) -> Result<String, String> {
    sh_ok(&binary()?, args)
}

fn flags(args: &Args, command: &str, positional: usize) -> Result<String, String> {
    let mut argv: Vec<String> = vec![command.into()];
    for index in 0..positional.max(1) {
        if let Some(word) = args.pos(index) {
            argv.push(word.into());
        }
    }
    for flag in ["out", "site", "max-pages", "max-depth", "max-mb", "delay-ms", "port", "mirror-dir", "rules"] {
        if let Some(value) = args.val(flag) {
            argv.push(format!("--{flag}"));
            argv.push(value);
        }
    }
    if args.flag("ignore-robots") {
        argv.push("--ignore-robots".into());
    }
    let borrowed: Vec<&str> = argv.iter().map(String::as_str).collect();
    run(&borrowed)
}

fn mirror(args: &Args) -> Result<String, String> {
    let url = args.require(0, "a URL")?;
    let out = args.val("out").ok_or("missing --out DIR")?;
    let mut argv = vec!["mirror".to_string(), "--url".into(), url.into(), "--out".into(), out];
    for flag in ["max-pages", "max-depth", "max-mb", "delay-ms"] {
        if let Some(value) = args.val(flag) {
            argv.push(format!("--{flag}"));
            argv.push(value);
        }
    }
    let borrowed: Vec<&str> = argv.iter().map(String::as_str).collect();
    run(&borrowed)
}

fn serve(args: &Args) -> Result<String, String> {
    flags(args, "serve", 1)
}

fn two(args: &Args, command: &str) -> Result<String, String> {
    let first = args.require(0, "the old contract")?;
    let second = args.require(1, "the new contract")?;
    run(&[command, first, second])
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# CloneCraft\n\nThe `clonecraft` tool runs the vendored `crates/clonecraft` workspace. Pass the subcommand and its\narguments as an `args` array:\n\n```json\n{\"args\": [\"status\", \"contract.json\"]}\n```\n\nServers bind to `127.0.0.1` only.\n\n## Commands\n\n| `args` | What it does |\n| --- | --- |\n| `[\"record\", \"capture.har\", \"--out\", \"contract.json\"]` | Turn one or more HAR exports into an endpoint contract. `--more other.har` merges more captures; `--site host` records the source. |\n| `[\"mirror\", \"--url\", \"http://127.0.0.1:8055/\", \"--out\", \"mirror-out\"]` | Crawl a site into a static mirror with a JSONL manifest. Same-site only, robots.txt honored. Bounds: `--max-pages`, `--max-depth`, `--max-mb`, `--delay-ms`, `--ignore-robots`. |\n| `[\"serve\", \"contract.json\", \"--port\", \"7777\", \"--mirror-dir\", \"mirror-out\"]` | Replay the recorded API and mirrored pages on one loopback port. Blocks: run it with `bash` and a trailing `&` when it should stay up. |\n| `[\"snapshot\", \"backend.db\"]` | Copy a SQLite database (with `-wal`/`-shm`/`-journal`) and report per-table row counts. |\n| `[\"diff\", \"old.json\", \"new.json\"]` | Structural contract comparison: added, removed and changed endpoints. |\n| `[\"mask\", \"contract.json\", \"--rules\", \"rules.json\", \"--out\", \"masked.json\"]` | Remove secret headers and regulated JSON keys at every depth. `--in-place` rewrites the contract. |\n| `[\"watch\", \"contract.json\", \"--har\", \"capture.har\", \"--db\", \"db/app.db\"]` | Live loop: capture, diff, apply or propose, verify, log drift. Blocks. |\n| `[\"status\", \"contract.json\"]` | Contract summary, drift-log tail and the pending-review notice. |\n\n## Workflow\n\n1. **Get the traffic.** `record` a HAR exported from the browser (or from the craft-anything capture\n   tools). The contract is the clone's source of truth: `METHOD /path`, headers worth replaying, and\n   learned path templates.\n2. **Get the pages.** `mirror` the site when the clone needs its HTML and assets. It stays on the\n   seed host, honors robots.txt, and caps pages, depth, bytes and delay.\n3. **Replay.** `serve` answers recorded endpoints first, the mirror second, and marks a miss with a\n   header instead of a generic 404.\n4. **Check drift.** `watch` re-captures and `diff`s against the contract, writing each change to a\n   drift log; `status` shows what is pending.\n5. **Redact before storing.** `mask` strips `set-cookie`, `authorization` and configured JSON keys\n   before a capture is served or committed.\n\n## Rules\n\n- A blocking command (`serve`, `watch`) stops at `timeout_secs` (default 120, max 900). For a\n  long-lived server, call `bash` with `clonecraft ... &` and then read its port.\n- Keep `--out` directories inside the project so the mirror and contract travel with the session.\n- `mask` is part of the pipeline, not an afterthought: run it on any capture that may carry cookies,\n  tokens or personal data before it is stored or served.\n- If the binary is missing, build it:\n  `cargo build --release --manifest-path crates/clonecraft/Cargo.toml`.";
