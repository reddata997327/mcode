use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "craft-anything",
        summary: "Rebuild an artifact from what it does: binaries, APKs, games, sites, firmware, databases.",
        dir: "mcode/skills/dev/craft-anything",
        ops: &[
            Op { name: "tools", summary: "The registry of craft tools.", usage: "tools", run: |_| run(&["list"]) },
            Op { name: "run", summary: "Any craft-anything command, verbatim.", usage: "run <command> [args…]", run: passthrough },
        ],
    }
}

fn binary() -> Result<String, String> {
    for name in ["craft-anything-cli", "craft-anything"] {
        if have(name) {
            return Ok(name.into());
        }
        let local = home().join(".local/bin").join(name);
        if local.is_file() {
            return Ok(local.display().to_string());
        }
    }
    Err("craft-anything is not installed (cargo build --release --manifest-path mcode/crates/craft-anything/Cargo.toml)".into())
}

fn run(args: &[&str]) -> Result<String, String> {
    sh_ok(&binary()?, args)
}

fn passthrough(args: &Args) -> Result<String, String> {
    let words = args.words();
    if words.is_empty() {
        return Err("usage: run <command> [args…]".into());
    }
    run(&words)
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# Craft Anything\n\nThe `craft_anything` tool runs the vendored `crates/craft-anything` workspace. Every tool in its\nregistry is a subcommand; pass the subcommand and its arguments as an `args` array:\n\n```json\n{\"args\": [\"commands\"]}\n{\"args\": [\"triage\", \"/absolute/path/app.apk\"]}\n{\"args\": [\"core-target-open\", \"/absolute/path/binary\"]}\n```\n\nOutput is JSON by default. A tool with its own `--format` option takes it after the tool name; put\n`--output-format` before the subcommand to pick the CLI's own output.\n\n## Discovery\n\n1. `[\"commands\"]` lists every tool. `[\"capabilities\"]` reports the toolsets, engines and tool\n   availability on this machine.\n2. `[\"<tool>\", \"--help\"]` shows one tool's parameters.\n3. Open a target once with `core-target-open`; the session's tools (`core-*`, `native-*`, `apple-*`,\n   `android-*`, `web-*`, `game-*`, `formats-*`) then work against it.\n\n## Common paths\n\n| Goal | `args` |\n| --- | --- |\n| First look at a file | `[\"triage\", \"/abs/path/file\"]` |\n| Open a binary or package | `[\"core-target-open\", \"/abs/path/file\"]` |\n| List the session's targets and findings | `[\"core-session-show\"]` |\n| Decompile a function | `[\"native-decompile\", \"--address\", \"0x401000\"]` |\n| Read an Android APK | `[\"android-apk-read\", \"/abs/path/app.apk\"]` |\n| Inspect a website | `[\"web-site-open\", \"https://example.com\"]` |\n| Record a finding | `[\"core-finding-record\", \"--title\", \"...\", \"--severity\", \"high\"]` |\n| Write the report | `[\"report\", \"--out\", \"report.md\"]` |\n| Rebuild a site or app | `[\"rebuild\", \"--target\", \"/abs/path\", \"--out\", \"/abs/path/copy\"]` |\n\nExact flags come from `<tool> --help`; the table is a map, not a substitute for it.\n\n## Rules\n\n- Use absolute paths. Projects (`--project <dir>.cany`) keep evidence, memory and the journal; pass\n  the same project on follow-up calls when the work spans more than one command.\n- Prefer the focused tool over `craft-anything-cli chat`: the tools return structured evidence ids,\n  and findings cite them.\n- Long operations (`rebuild`, `chat`, large decompiles) stream until they finish; raise\n  `timeout_secs` (default 120, max 900) instead of retrying.\n- If the binary is missing, build it:\n  `cargo build --release --manifest-path crates/craft-anything/Cargo.toml`.";
