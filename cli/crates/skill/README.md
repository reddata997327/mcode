# skill

One file per skill: the operations in Rust, and the instructions as a constant beside them.

```
skills/<name>/skill.rs    `pub fn skill() -> Skill` + `pub const GUIDE`
```

`GUIDE` is the instructions the model reads — what used to be `skill.md`, compiled in with the code
that implements it, so a skill is never half-missing and nothing is read from disk to know what a
skill is for. Scripts, references and assets still live next to the file and are reached through the
argument helpers.

`build.rs` walks `mcode/skills/*/skill.rs`, includes each as a module, and emits the registry and
the guide table. Adding a skill means adding a file: no registry to edit, no list to keep in sync.
The server exposes the registry as the `skill_run` tool; this binary exposes it on the command line.

```
skill list                       every skill and its one-line summary
skill ops <skill>                the operations a skill exposes
skill run <skill> <op> [args…]   run one, with `--flag value` arguments
skill path                       where the skills live on disk
```

## Writing a skill

```rust
use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "example",
        summary: "What it does, in one line.",
        dir: "mcode/skills/example",
        ops: &[Op { name: "hello", summary: "Print a greeting.", usage: "hello <name>", run: hello }],
    }
}

fn hello(args: &Args) -> Result<String, String> {
    Ok(format!("hello {}", args.require(0, "a name")?))
}

/// The instructions: when to use it, the order of operations, the judgement calls, the gotchas.
pub const GUIDE: &str = r#"
# example

Use this when …

1. First step.
2. Second step.

Gotcha: …
"#;
```

`guide` always works, even when the skill does not list it as an op: `skill run <name> guide` prints
`GUIDE`. Keep it short and procedural — the model routes on `summary`, then reads `GUIDE` on demand.

`Args` gives you positional words (`pos`, `require`, `words`), flags (`flag`, `val`), the session
directory (`cwd`) and the skill folder (`asset("scripts/x.py")`). `abi` gives you `sh`, `sh_ok`,
`have`, `spawn`, `http`, `tcp_open`, `resolve`, `read`, `write`, `append`, `state_dir`, `sha256`,
`base64`, `urlencode`, `html_text`, `jstr` and `jobj`. Nothing pulls a dependency.
