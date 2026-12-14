use skill::*;
use std::path::PathBuf;

pub fn skill() -> Skill {
    Skill {
        name: "dev",
        summary: "The development loop: status, diff, log, commit, worktree, dependency and size report.",
        dir: "mcode/skills/dev/dev",
        ops: &[
            Op { name: "status", summary: "Branch, staged, unstaged, untracked.", usage: "status [dir]", run: status },
            Op { name: "diff", summary: "Unified diff (staged with --staged).", usage: "diff [dir] [--staged]", run: diff },
            Op { name: "log", summary: "Recent commits, one line each.", usage: "log [dir] [--count 15]", run: log },
            Op { name: "commit", summary: "Stage everything and commit with a message.", usage: "commit \"message\" [dir]", run: commit },
            Op { name: "worktree", summary: "Add or list a git worktree.", usage: "worktree <add NAME|list> [dir]", run: worktree },
            Op { name: "deps", summary: "Cargo/package.json dependencies and the lock's crate count.", usage: "deps [dir]", run: deps },
            Op { name: "tree", summary: "Directory tree, skipping build output.", usage: "tree [dir] [--depth 2]", run: tree },
        ],
    }
}

fn dir(args: &Args, index: usize) -> String {
    args.pos(index).filter(|word| !word.starts_with("--")).unwrap_or(".").to_string()
}

fn git(directory: &str, argv: &[&str]) -> Result<String, String> {
    let mut all = vec!["-C", directory];
    all.extend_from_slice(argv);
    sh_ok("git", &all)
}

fn status(args: &Args) -> Result<String, String> {
    let directory = dir(args, 0);
    let branch = git(&directory, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_else(|_| "?".into());
    let state = git(&directory, &["status", "--short", "--branch"])?;
    Ok(format!("branch: {}\n{state}", branch.trim()))
}

fn diff(args: &Args) -> Result<String, String> {
    let directory = dir(args, 0);
    let mut argv = vec!["diff", "--stat", "--patch"];
    if args.flag("staged") {
        argv.push("--staged");
    }
    let directory_arg = directory.as_str();
    let out = git(directory_arg, &argv)?;
    let cut = out.char_indices().nth(8000).map(|(i, _)| i).unwrap_or(out.len());
    Ok(out[..cut].to_string())
}

fn log(args: &Args) -> Result<String, String> {
    let directory = dir(args, 0);
    let count = args.val("count").unwrap_or_else(|| "15".into());
    let limit = format!("-{count}");
    git(&directory, &["log", "--oneline", "--decorate", &limit])
}

fn commit(args: &Args) -> Result<String, String> {
    let message = args.require(0, "a commit message")?;
    let directory = dir(args, 1);
    git(&directory, &["add", "-A"])?;
    git(&directory, &["commit", "-m", message])
}

fn worktree(args: &Args) -> Result<String, String> {
    let action = args.require(0, "add or list")?;
    let directory = dir(args, 2);
    match action {
        "list" => git(&directory, &["worktree", "list"]),
        "add" => {
            let name = args.require(1, "a worktree name")?;
            let path = format!("../{name}");
            git(&directory, &["worktree", "add", &path, "-b", name])
        }
        other => Err(format!("unknown action {other:?}; use add or list")),
    }
}

fn deps(args: &Args) -> Result<String, String> {
    let directory = PathBuf::from(dir(args, 0));
    let mut out = String::new();
    if let Ok(cargo) = read(&directory.join("Cargo.toml")) {
        out.push_str("## Cargo.toml\n");
        for line in cargo.lines() {
            let line = line.trim();
            if line.contains('=') && !line.starts_with('[') && !line.starts_with('#') {
                out.push_str(&format!("{line}\n"));
            }
        }
        if let Ok(lock) = read(&directory.join("Cargo.lock")) {
            out.push_str(&format!("\nlock: {} packages\n", lock.matches("[[package]]").count()));
        }
    }
    if let Ok(package) = read(&directory.join("package.json")) {
        out.push_str("\n## package.json\n");
        for line in package.lines() {
            if line.contains("\": \"") || line.contains("\": \"^") {
                out.push_str(&format!("{}\n", line.trim()));
            }
        }
    }
    if out.is_empty() {
        return Err(format!("no Cargo.toml or package.json in {}", directory.display()));
    }
    Ok(out)
}

fn tree(args: &Args) -> Result<String, String> {
    let root = PathBuf::from(dir(args, 0));
    let depth: usize = args.val("depth").and_then(|n| n.parse().ok()).unwrap_or(2);
    let mut out = String::new();
    fn walk(dir: &std::path::Path, prefix: &str, depth: usize, max: usize, out: &mut String) {
        if depth == 0 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        entries.sort();
        for path in entries {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if matches!(name.as_str(), "target" | "node_modules" | ".git" | "dist" | ".next") {
                continue;
            }
            if path.is_dir() {
                out.push_str(&format!("{prefix}{name}/\n"));
                walk(&path, &format!("{prefix}  "), depth - 1, max, out);
            } else {
                out.push_str(&format!("{prefix}{name}\n"));
            }
        }
    }
    walk(&root, "", depth + 1, depth, &mut out);
    Ok(out)
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# dev — the development loop\n\nSmall, exact git and Cargo answers instead of guessing. Every op takes an optional directory\n(`$PWD` default), so it works in the repository or in a checkout the task points at.\n\n```bash\nskill run dev status                      # branch, staged/unstaged/untracked counts\nskill run dev diff  --staged              # the unified diff\nskill run dev log --count 10\nskill run dev commit \"message\"\nskill run dev worktree list\nskill run dev deps                        # Cargo.toml / package.json + lock size\nskill run dev tree --depth 2\n```\n\n## When to use it\n\n* **Before a commit** — `status`, then `diff`; commit only what you mean.\n* **After a failure** — `diff` shows what actually changed on disk, `log` shows whether the fix\n  already landed.\n* **Before a build** — `deps` reports the dependency surface and the lock's crate count, which is\n  the usual reason a build is slow or a version is wrong.\n* **Finding a file** — `tree` skips `target/`, `node_modules/`, `.git/`.\n\n## Gotchas\n\n* `commit` stages everything (`git add -A`) in that directory. If that is not what you want, stage by\n  hand first and use `bash git commit`.\n* `worktree add NAME` needs the repo root, not a subdirectory.\n* A detached HEAD prints as `HEAD` in `status`; `log` still works.\n\n## After the work\n\nBuild and test the way the tree documents it:\n\n```bash\ncargo build --release -p mcode-server -p mcode-cli -p skill -p roma\ncargo test   -p mcode-server -p skill -p roma -p llm\n```";
