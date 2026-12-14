//! `roma` — the agent that lives in this repository.
//!
//! ```text
//! roma status                     what the brain sees and whether it is current
//! roma sync [--quiet] [--force]   scan, and rebuild brain/roma.gguf when anything changed
//! roma build                      the same, unconditionally
//! roma plan "<task>"              the first moves for a task, with a replacement for each
//! roma ask "<question>"           retrieve from roma.gguf and plan from the answer
//! roma sources                    every database/service link the scan found
//! roma skills                     the compiled skill registry
//! roma tool list|add|remove       the ex-tools plugin registry
//! roma activate                   start a background sync (called at server boot)
//! roma path                       where the brain lives
//! ```
//!
//! `sync` is cheap when nothing changed: it hashes the snapshot and compares it with the fingerprint
//! inside `roma.gguf`. That is the self-improvement loop — add a tool, a skill folder, a server, a
//! database, a plugin in `ex-tools/tool.json`, restart mcode, and the agent wakes up knowing it.

mod brain;
mod json;
mod model;
mod plan;
mod scan;

use std::path::PathBuf;
use std::process::ExitCode;

use json::Json;

fn roma_dir(repo: &std::path::Path) -> PathBuf {
    repo.join("roma")
}

fn gguf_path(repo: &std::path::Path) -> PathBuf {
    roma_dir(repo).join("roma.gguf")
}

fn main() -> ExitCode {
    // Rust ignores SIGPIPE: a closed pipeline (`roma sources | head`) would panic on the next print
    // instead of ending quietly. Put the default back before anything writes.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = argv.iter().map(String::as_str).collect();
    // Flags may follow any command (`roma sync --quiet`, `roma build --quiet`), so the command is
    // the first word and everything after it is that command's arguments.
    let (command, rest) = match words.split_first() {
        Some((command, rest)) => (*command, rest),
        None => ("help", &[][..]),
    };
    let quiet = rest.contains(&"--quiet");
    match command {
        "help" | "--help" | "-h" => {
            print!("{}", include_str!("../README.md"));
            ExitCode::SUCCESS
        }
        "path" => {
            let repo = skill::repo_root();
            println!("{}", gguf_path(&repo).display());
            ExitCode::SUCCESS
        }
        "status" => status(),
        "sync" => sync(rest.contains(&"--force"), quiet),
        "build" => sync(true, quiet),
        "activate" => activate(),
        "plan" => {
            let task = join(rest);
            if task.is_empty() {
                eprintln!("usage: roma plan <task>");
                return ExitCode::FAILURE;
            }
            let plan = plan::plan(&task);
            println!("{}", plan::render(&plan));
            ExitCode::SUCCESS
        }
        "ask" => {
            let question = join(rest);
            if question.is_empty() {
                eprintln!("usage: roma ask <question>");
                return ExitCode::FAILURE;
            }
            ask(&question, 5)
        }
        "sources" => sources(),
        "skills" => {
            for skill in skill::all() {
                println!("{:<28} {} [{}]", skill.name, skill.summary, skill.ops.iter().map(|o| o.name).collect::<Vec<_>>().join(", "));
            }
            ExitCode::SUCCESS
        }
        "tool" => tool(rest),
        _ => {
            eprintln!("usage: roma status | sync [--force] [--quiet] | build [--quiet] | plan <task> | ask <question> | sources | skills | tool list|add|remove | activate | path");
            ExitCode::FAILURE
        }
    }
}

/// The non-flag words of a command's arguments, joined with spaces.
fn join(rest: &[&str]) -> String {
    rest.iter().filter(|word| !word.starts_with("--")).copied().collect::<Vec<_>>().join(" ")
}

fn status() -> ExitCode {
    let repo = skill::repo_root();
    let snapshot = scan::scan();
    let path = gguf_path(&repo);
    println!("repo        {}", repo.display());
    println!("brain       {}", path.display());
    println!("snapshot    {}", snapshot.counts());
    println!("fingerprint {}", snapshot.fingerprint);
    match model::read(&path) {
        Ok(loaded) => {
            let state = if loaded.fingerprint == snapshot.fingerprint { "current" } else { "stale — run `roma sync`" };
            println!("roma.gguf   {} chunks, built {} ({}), {state}", loaded.chunks.len(), loaded.built, age(loaded.built));
        }
        Err(err) => println!("roma.gguf   missing or unreadable ({err}); run `roma build`"),
    }
    println!("\ntools       {}", snapshot.tools.len());
    println!("skills      {} ({} native, {} imported)", snapshot.skills.len(), native_skills(), snapshot.skills.len() - native_skills());
    println!("servers     {}", snapshot.servers.len());
    println!("sources     {}", snapshot.sources.len());
    println!("extensions  {}", snapshot.extensions.len());
    ExitCode::SUCCESS
}

/// Hand-written skills, as the registry marks them: the top-level fifteen plus the five nested
/// `pentest-*` phases. Counting top-level folders would report the phases as imported.
fn native_skills() -> usize {
    skill::guides()
        .into_iter()
        .filter(|(_, _, _, curated)| *curated)
        .count()
}

fn age(built: u64) -> String {
    let now = skill::now();
    if built == 0 || built > now {
        return "unknown".into();
    }
    let seconds = now - built;
    match seconds {
        0..=90 => format!("{seconds}s ago"),
        91..=5400 => format!("{}m ago", seconds / 60),
        _ => format!("{}h ago", seconds / 3600),
    }
}

fn sync(force: bool, quiet: bool) -> ExitCode {
    let repo = skill::repo_root();
    let snapshot = scan::scan();
    let path = gguf_path(&repo);

    if !force {
        if let Ok(loaded) = model::read(&path) {
            if loaded.fingerprint == snapshot.fingerprint {
                if !quiet {
                    println!("roma: brain current ({} chunks, {}) — nothing new", loaded.chunks.len(), snapshot.counts());
                }
                return ExitCode::SUCCESS;
            }
        }
    }

    match brain::build(&repo, &snapshot, &path) {
        Ok(summary) => {
            if !quiet {
                println!(
                    "roma: learned {} — {} sections, {} chunks, {} KB written to {}",
                    snapshot.counts(),
                    summary.sections,
                    summary.chunks,
                    summary.bytes / 1024,
                    summary.path.display()
                );
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            if !quiet {
                eprintln!("roma: sync failed: {err}");
            }
            ExitCode::FAILURE
        }
    }
}

fn activate() -> ExitCode {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("roma"));
    match std::process::Command::new(&exe)
        .arg("sync")
        .arg("--quiet")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(child) => {
            println!("roma: brain check started (pid {})", child.id());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("roma: cannot start the background sync: {err}");
            ExitCode::FAILURE
        }
    }
}

fn ask(question: &str, k: usize) -> ExitCode {
    let repo = skill::repo_root();
    let path = gguf_path(&repo);
    match model::read(&path) {
        Ok(loaded) => {
            println!("# question\n{question}\n");
            println!("## what the brain knows");
            for (index, score) in model::search(&loaded, question, k) {
                if score <= 0.0 {
                    continue;
                }
                let source = loaded.chunk_sources.get(index).map(String::as_str).unwrap_or("?");
                let text = loaded.chunks.get(index).map(String::as_str).unwrap_or("");
                println!("\n### {source} (score {score:.3})\n{}", text.chars().take(1800).collect::<String>());
            }
            let plan = plan::plan(question);
            println!("\n## plan\n{}", plan::render(&plan));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("roma: no brain at {} ({err}); run `roma build`", path.display());
            ExitCode::FAILURE
        }
    }
}

fn sources() -> ExitCode {
    let snapshot = scan::scan();
    for source in &snapshot.sources {
        let detail = if source.detail.is_empty() { String::new() } else { format!(" — {}", source.detail) };
        println!("{:<10} {}{}", source.kind, source.link, detail);
    }
    ExitCode::SUCCESS
}

fn tool(rest: &[&str]) -> ExitCode {
    let repo = skill::repo_root();
    match rest {
        ["list"] | [] => {
            for ext in scan::scan().extensions {
                println!(
                    "{:<24} {:<6} {:<8} {}",
                    ext.name,
                    if ext.kind.is_empty() { "cli" } else { &ext.kind },
                    if ext.enabled { "enabled" } else { "disabled" },
                    ext.description
                );
            }
            ExitCode::SUCCESS
        }
        ["add", ..] => tool_add(rest, &repo),
        ["remove", name] => tool_remove(name, &repo),
        _ => {
            eprintln!("usage: roma tool list | roma tool add --name N --kind cli --command \"bin {{input}}\" [--description D] [--install CMD] | roma tool remove N");
            ExitCode::FAILURE
        }
    }
}

fn manifest_path(repo: &std::path::Path) -> PathBuf {
    let global = std::env::args().any(|arg| arg == "--global");
    if global {
        return skill::state_dir().join("ex-tools/tool.json");
    }
    repo.join("mcode/ex-tools/tool.json")
}

fn read_manifest(path: &std::path::Path) -> Vec<Json> {
    match std::fs::read_to_string(path) {
        Ok(text) => match Json::parse(&text) {
            Ok(Json::Arr(items)) => items,
            Ok(other) => other.get("tools").map(|v| v.as_array().to_vec()).unwrap_or_default(),
            Err(_) => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn write_manifest(path: &std::path::Path, items: &[Json]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    let text = Json::Arr(items.to_vec()).pretty();
    std::fs::write(path, format!("{text}\n")).map_err(|err| format!("{}: {err}", path.display()))
}

fn flag_value<'a>(rest: &'a [&'a str], name: &str) -> Option<&'a str> {
    let long = format!("--{name}");
    let mut index = 0;
    while index < rest.len() {
        let word = rest[index];
        if word == long {
            return rest.get(index + 1).copied();
        }
        if let Some(value) = word.strip_prefix(&format!("{long}=")) {
            return Some(value);
        }
        index += 1;
    }
    None
}

fn tool_add(rest: &[&str], repo: &std::path::Path) -> ExitCode {
    let Some(name) = flag_value(rest, "name") else {
        eprintln!("roma tool add: --name is required");
        return ExitCode::FAILURE;
    };
    let kind = flag_value(rest, "kind").unwrap_or("cli");
    let description = flag_value(rest, "description").unwrap_or("An extension tool.");
    let command = flag_value(rest, "command").unwrap_or("");
    let url = flag_value(rest, "url").unwrap_or("");
    let install = flag_value(rest, "install");
    let path = manifest_path(repo);

    let mut items = read_manifest(&path);
    items.retain(|item| item.string("name") != name);
    let params = if command.contains("{input}") || url.contains("{input}") {
        vec![json::obj(vec![
            ("name", json::s("input")),
            ("type", json::s("string")),
            ("required", Json::Bool(true)),
            ("description", json::s("The input this tool takes.")),
        ])]
    } else {
        vec![json::obj(vec![
            ("name", json::s("args")),
            ("type", json::s("string")),
            ("required", Json::Bool(false)),
            ("description", json::s("Arguments appended to the command.")),
        ])]
    };
    items.push(json::obj(vec![
        ("name", json::s(name)),
        ("kind", json::s(kind)),
        ("description", json::s(description)),
        ("command", json::s(command)),
        ("url", json::s(url)),
        ("enabled", Json::Bool(true)),
        ("params", Json::Arr(params)),
    ]));
    items.sort_by(|a, b| a.string("name").cmp(&b.string("name")));
    if let Err(err) = write_manifest(&path, &items) {
        eprintln!("roma tool add: {err}");
        return ExitCode::FAILURE;
    }
    println!("registered `{name}` ({kind}) in {}", path.display());

    if let Some(install) = install {
        println!("installing: {install}");
        match skill::sh("bash", &["-lc", install]) {
            Ok(out) if out.code == 0 => println!("{}", out.out.trim()),
            Ok(out) => {
                eprintln!("install failed (exit {}): {}", out.code, out.err.trim());
                return ExitCode::FAILURE;
            }
            Err(err) => {
                eprintln!("install failed: {err}");
                return ExitCode::FAILURE;
            }
        }
    }
    sync(false, false)
}

fn tool_remove(name: &str, repo: &std::path::Path) -> ExitCode {
    let path = manifest_path(repo);
    let mut items = read_manifest(&path);
    let before = items.len();
    items.retain(|item| item.string("name") != name);
    if items.len() == before {
        eprintln!("no extension named {name:?} in {}", path.display());
        return ExitCode::FAILURE;
    }
    if let Err(err) = write_manifest(&path, &items) {
        eprintln!("roma tool remove: {err}");
        return ExitCode::FAILURE;
    }
    println!("removed {name}");
    sync(false, false)
}
