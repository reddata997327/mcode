//! What the agent can see: the repository's tools, skills, servers, data sources and extensions.
//!
//! `scan()` walks a fixed set of roots (the repo, the config dir, the state dir) and returns one
//! `Snapshot`. The snapshot renders to a canonical text whose hash is the brain's fingerprint, so a
//! boot-time `sync` rebuilds only when something actually changed: a new tool, a new skill folder,
//! a new server, a database link, a plugin in `ex-tools/tool.json`, a new state database.
//!
//! The source scanner is deliberately broad. Anything that looks like a database or a service link
//! in a config, a script, a README or a state file is picked up, so adding a database anywhere in
//! the tree (or in `~/.config/mcode`) teaches the agent about it on the next boot.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::json::Json;

pub struct SkillInfo {
    pub name: String,
    pub summary: String,
    pub ops: Vec<String>,
}

pub struct ToolInfo {
    pub name: String,
    pub origin: String,
}

pub struct ServerInfo {
    pub name: String,
    pub files: usize,
    pub ports: Vec<u16>,
}

pub struct SourceInfo {
    pub kind: String,
    pub link: String,
    pub detail: String,
}

pub struct ExtInfo {
    pub name: String,
    pub kind: String,
    pub description: String,
    pub enabled: bool,
    pub manifest: String,
}

pub struct Snapshot {
    pub repo: PathBuf,
    pub tools: Vec<ToolInfo>,
    pub skills: Vec<SkillInfo>,
    pub servers: Vec<ServerInfo>,
    pub sources: Vec<SourceInfo>,
    pub extensions: Vec<ExtInfo>,
    pub fingerprint: String,
}

impl Snapshot {
    /// Counts for the one-line status.
    pub fn counts(&self) -> String {
        format!(
            "{} tools, {} skills, {} servers, {} sources, {} extensions",
            self.tools.len(),
            self.skills.len(),
            self.servers.len(),
            self.sources.len(),
            self.extensions.len()
        )
    }

    /// The canonical form the fingerprint is taken over: stable ordering, one item per line.
    pub fn canonical(&self) -> String {
        let mut out = String::new();
        for tool in &self.tools {
            out.push_str(&format!("tool\t{}\t{}\n", tool.name, tool.origin));
        }
        for skill in &self.skills {
            out.push_str(&format!("skill\t{}\t{}\t{}\n", skill.name, skill.summary, skill.ops.join(",")));
        }
        for server in &self.servers {
            out.push_str(&format!(
                "server\t{}\t{}\t{}\n",
                server.name,
                server.files,
                server.ports.iter().map(u16::to_string).collect::<Vec<_>>().join(",")
            ));
        }
        for source in &self.sources {
            out.push_str(&format!("source\t{}\t{}\t{}\n", source.kind, source.link, source.detail));
        }
        for ext in &self.extensions {
            out.push_str(&format!(
                "ext\t{}\t{}\t{}\t{}\t{}\n",
                ext.name, ext.kind, ext.enabled, ext.description, ext.manifest
            ));
        }
        out
    }
}

pub fn repo_root() -> PathBuf {
    skill::repo_root()
}

/// The directories whose config files may carry a service or database link.
pub fn config_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let mut dirs = vec![home.join(".config").join("mcode")];
    dirs.push(skill::state_dir());
    dirs.push(home.join(".mcode"));
    dirs
}

pub fn scan() -> Snapshot {
    let repo = repo_root();
    let tools = scan_tools(&repo);
    let skills = scan_skills(&repo);
    let servers = scan_servers(&repo);
    let sources = scan_sources(&repo);
    let extensions = scan_extensions(&repo);
    let mut snapshot = Snapshot { repo, tools, skills, servers, sources, extensions, fingerprint: String::new() };
    snapshot.fingerprint = skill::sha256(snapshot.canonical().as_bytes());
    snapshot
}

// ------------------------------------------------------------------------------------------------- tools

/// Every name in a `pub const TOOL_NAMES: [&str; N]` array, wherever it lives under `src/`.
fn tool_names_in(path: &Path, out: &mut Vec<ToolInfo>, origin: &str) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let Some(start) = text.find("TOOL_NAMES") else { return };
    let Some(open) = text[start..].find('[') else { return };
    let rest = &text[start + open + 1..];
    let end = rest.find("];").unwrap_or(rest.len());
    let mut chars = rest[..end].chars();
    while let Some(ch) = chars.next() {
        if ch != '"' {
            continue;
        }
        let mut word = String::new();
        for ch in chars.by_ref() {
            if ch == '"' {
                break;
            }
            word.push(ch);
        }
        if !word.is_empty() && !word.contains(' ') {
            out.push(ToolInfo { name: word, origin: origin.to_string() });
        }
    }
}

fn scan_tools(repo: &Path) -> Vec<ToolInfo> {
    let src = repo.join("mcode/crates/server/src");
    let mut files = Vec::new();
    walk(&src, 2, &mut files, 400);
    let mut out = Vec::new();
    for file in files.iter().filter(|p| p.extension().is_some_and(|e| e == "rs")) {
        let origin = file
            .strip_prefix(&src)
            .unwrap_or(file)
            .to_string_lossy()
            .trim_end_matches(".rs")
            .replace('/', "/");
        tool_names_in(file, &mut out, &origin);
    }
    out.sort_by(|a, b| a.name.cmp(&b.name).then(a.origin.cmp(&b.origin)));
    out.dedup_by(|a, b| a.name == b.name);
    out
}

// ------------------------------------------------------------------------------------------------- skills

fn scan_skills(_repo: &Path) -> Vec<SkillInfo> {
    let mut out: Vec<SkillInfo> = skill::all()
        .into_iter()
        .map(|found| SkillInfo {
            name: found.name.to_string(),
            summary: found.summary.to_string(),
            ops: found.ops.iter().map(|op| op.name.to_string()).collect(),
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

// ------------------------------------------------------------------------------------------------- servers

fn scan_servers(repo: &Path) -> Vec<ServerInfo> {
    let root = repo.join("mcode/servers");
    let Ok(entries) = std::fs::read_dir(&root) else { return Vec::new() };
    let mut servers = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let mut files = Vec::new();
        walk(&path, 4, &mut files, 4000);
        let mut ports = BTreeSet::new();
        for file in files.iter().filter(|p| matches!(extension(p), "py" | "rs" | "toml" | "json" | "conf")) {
            let Ok(text) = std::fs::read_to_string(file) else { continue };
            ports.extend(ports_in(&text));
        }
        servers.push(ServerInfo { name, files: files.len(), ports: ports.into_iter().collect() });
    }
    servers.sort_by(|a, b| a.name.cmp(&b.name));
    servers
}

fn extension(path: &Path) -> &str {
    path.extension().and_then(|e| e.to_str()).unwrap_or("")
}

/// `9100`, `9143` — the range this tree's lab uses; ignores years and byte counts by requiring a
/// `:` or `port` nearby.
fn ports_in(text: &str) -> Vec<u16> {
    let mut out = Vec::new();
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        let candidate = lower.contains("port") || lower.contains("127.0.0.1:") || lower.contains("localhost:");
        if !candidate {
            continue;
        }
        let digits: String = line
            .chars()
            .scan(String::new(), |acc, ch| {
                if ch.is_ascii_digit() {
                    acc.push(ch);
                    Some(None)
                } else {
                    let taken = if acc.is_empty() { None } else { acc.parse::<u16>().ok() };
                    acc.clear();
                    Some(taken)
                }
            })
            .flatten()
            .collect::<Vec<u16>>()
            .iter()
            .filter(|p| (9000..=9999).contains(*p) || [21, 25, 80, 143, 443, 2121, 2525, 6667, 8080, 8443].contains(p))
            .map(|p| p.to_string())
            .collect::<Vec<String>>()
            .join(",");
        for part in digits.split(',').filter(|p| !p.is_empty()) {
            if let Ok(port) = part.parse::<u16>() {
                if !out.contains(&port) {
                    out.push(port);
                }
            }
        }
    }
    out.truncate(24);
    out
}

// ------------------------------------------------------------------------------------------------- sources

const SCHEMES: [&str; 10] = [
    "postgres://",
    "postgresql://",
    "mysql://",
    "mariadb://",
    "mongodb://",
    "redis://",
    "amqp://",
    "sqlite://",
    "clickhouse://",
    "mssql://",
];

fn scan_sources(repo: &Path) -> Vec<SourceInfo> {
    let mut sources: Vec<SourceInfo> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();

    let mut files = Vec::new();
    let src = repo.join("mcode");
    walk(&src, 4, &mut files, 6000);
    for dir in config_dirs() {
        walk(&dir, 3, &mut files, 2000);
    }
    files.push(repo.join("Cargo.toml"));

    for file in &files {
        let ext = extension(file);
        let readable = matches!(
            ext,
            "json" | "toml" | "yaml" | "yml" | "env" | "ini" | "conf" | "cfg" | "txt" | "md" | "py" | "rs" | "sh" | "js" | "ts"
        ) || file.file_name().is_some_and(|n| n.to_string_lossy().starts_with(".env"));
        if !readable {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(file) else { continue };
        if text.len() > 512 * 1024 {
            continue;
        }
        for (kind, link) in links_in(&text) {
            let key = format!("{kind}\t{link}");
            if seen.insert(key) {
                sources.push(SourceInfo { kind, link, detail: String::new() });
            }
        }
        // `.db` files mentioned by path
        for token in text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | ',' | ';' | ')' | '(')) {
            let token = token.trim_end_matches(['.', ':']);
            if (token.ends_with(".db") || token.ends_with(".sqlite") || token.ends_with(".sqlite3"))
                && token.len() > 3
                && !token.contains("://")
            {
                let key = format!("sqlite\t{token}");
                if seen.insert(key) {
                    let detail = sqlite_detail(Path::new(token));
                    sources.push(SourceInfo { kind: "sqlite".into(), link: token.to_string(), detail });
                }
            }
        }
    }

    // the state databases themselves
    let state = skill::state_dir();
    let mut dbs = Vec::new();
    walk(&state, 4, &mut dbs, 400);
    for db in dbs.iter().filter(|p| matches!(extension(p), "db" | "sqlite" | "sqlite3")) {
        let link = db.display().to_string();
        let key = format!("sqlite\t{link}");
        if seen.insert(key) {
            sources.push(SourceInfo { kind: "sqlite".into(), link: link.clone(), detail: sqlite_detail(db) });
        }
    }

    sources.sort_by(|a, b| a.kind.cmp(&b.kind).then(a.link.cmp(&b.link)));
    sources.truncate(300);
    sources
}

fn links_in(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for scheme in SCHEMES {
        let mut at = 0usize;
        while let Some(found) = text[at..].find(scheme) {
            let start = at + found;
            let rest = &text[start..];
            let end = rest
                .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '<' | '>' | ')' | ']' | '}' | ',' | ';'))
                .unwrap_or(rest.len());
            let link = rest[..end].trim_end_matches(['.', ':']).to_string();
            if link.len() > scheme.len() + 1 {
                out.push((scheme.trim_end_matches("://").to_string(), redact(&link)));
            }
            at = start + scheme.len();
        }
    }
    // DATABASE_URL=... and *_DSN / *_URL assignments
    for line in text.lines() {
        let upper = line.to_ascii_uppercase();
        if upper.contains("DATABASE_URL") || upper.contains("MONGODB_URI") || upper.contains("REDIS_URL") || upper.contains("_DSN") {
            if let Some((_, value)) = line.split_once('=') {
                let value = value.trim().trim_matches(['"', '\'']).trim_end_matches([';', ',']);
                if value.len() > 8 && !out.iter().any(|(_, l)| l == value) {
                    out.push(("url".into(), redact(value)));
                }
            }
        }
    }
    out
}

/// Keep the scheme, host and database; mask a password so the brain never stores a credential.
fn redact(link: &str) -> String {
    let Some((scheme, rest)) = link.split_once("://") else { return link.to_string() };
    let Some((userinfo, host)) = rest.split_once('@') else { return link.to_string() };
    let user = userinfo.split(':').next().unwrap_or("");
    format!("{scheme}://{user}:***@{host}")
}

fn sqlite_detail(path: &Path) -> String {
    let path = if path.is_absolute() { path.to_path_buf() } else { repo_root().join(path) };
    if !path.is_file() || !skill::have("sqlite3") {
        return String::new();
    }
    let sql = "select name from sqlite_master where type='table' order by name";
    match skill::sh_ok("sqlite3", &["-readonly", &path.display().to_string(), sql]) {
        Ok(text) => {
            let tables: Vec<&str> = text.lines().map(str::trim).filter(|t| !t.is_empty()).collect();
            tables.join(", ")
        }
        Err(err) => format!("unreadable: {err}"),
    }
}

// ------------------------------------------------------------------------------------------------- extensions

/// The manifest locations, in merge order: shipped first, then the config copy, then the installed
/// copy (later wins, so a tool the agent adds at runtime survives a rebuild).
pub fn manifest_paths(repo: &Path) -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    vec![
        repo.join("mcode/ex-tools/tool.json"),
        home.join(".config/mcode/ex-tools.json"),
        skill::state_dir().join("ex-tools/tool.json"),
    ]
}

pub fn load_extensions(repo: &Path) -> Vec<(PathBuf, Json)> {
    let mut manifests = Vec::new();
    for path in manifest_paths(repo) {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        if let Ok(json) = Json::parse(&text) {
            manifests.push((path, json));
        }
    }
    manifests
}

fn scan_extensions(repo: &Path) -> Vec<ExtInfo> {
    let mut out: Vec<ExtInfo> = Vec::new();
    for (path, manifest) in load_extensions(repo) {
        let entries = match &manifest {
            Json::Arr(items) => items.clone(),
            other => other.get("tools").map(|v| v.as_array().to_vec()).unwrap_or_default(),
        };
        for entry in entries {
            let name = entry.string("name");
            if name.is_empty() {
                continue;
            }
            out.retain(|existing| existing.name != name);
            out.push(ExtInfo {
                name,
                kind: entry.string("kind"),
                description: entry.string("description"),
                enabled: entry.get("enabled").and_then(Json::as_bool).unwrap_or(true),
                manifest: path.display().to_string(),
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

// ------------------------------------------------------------------------------------------------- walk

/// A bounded depth-first walk. Skips the directories that hold build output or version control.
pub fn walk(root: &Path, depth: usize, out: &mut Vec<PathBuf>, cap: usize) {
    if out.len() >= cap || !root.exists() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else { return };
    let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    children.sort();
    for path in children {
        if out.len() >= cap {
            return;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if name.starts_with('.') && name != ".env" && name != ".config" {
            continue;
        }
        if matches!(name.as_str(), "target" | "node_modules" | "dist" | ".next" | "__pycache__" | "venv" | ".venv") {
            continue;
        }
        if path.is_dir() {
            if depth > 0 {
                walk(&path, depth - 1, out, cap);
            }
        } else {
            out.push(path);
        }
    }
}
