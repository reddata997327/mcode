//! The decision layer: what makes the agent reach for tools and skills instead of answering from
//! memory. Three parts:
//!
//! 1. `DOMAINS` — the domain map. A task's words decide which toolset is relevant: audio words point
//!    at the `audio` aggregate, database words at `db_*`, target words at `roma`/`nmap`/`sqlmap`, and
//!    so on. The map is data, not code paths, so a new toolset is one row.
//! 2. `suggest_tools` — scores the user's task against `DOMAINS` and returns the matched toolsets
//!    with the words that matched.
//! 3. `turn_guidance` — the per-turn block injected into the system prompt next to the tool schemas:
//!    the matched toolsets, the matching skills from the full compiled registry (via
//!    `skills::suggest`), and the discovery protocol (`skill_search` / `skill` / `skill_run`). It is
//!    computed once per turn from the newest user text, in `agent_loop`, beside `tool_schemas`.
//!
//! The guidance is advisory by design: it tells the model what exists and how to reach it, and the
//! selection law in `tools::SYSTEM_PROMPT` tells it to decide from the task. Nothing here forces a
//! tool call the task does not need.

use crate::json::J;

/// One domain of work: the tools that serve it and the task words that point at it. A word matches
/// as a whole token against the lowercased task text, so `sql` does not fire inside `else`.
pub struct Domain {
    /// What the domain is, as printed in the guidance.
    pub label: &'static str,
    /// The tools (or toolsets) to reach for, in preference order.
    pub tools: &'static [&'static str],
    /// Skill-registry categories whose skills are relevant here (boosted in `skills::suggest`).
    pub categories: &'static [&'static str],
    /// Whole-token trigger words for this domain.
    pub words: &'static [&'static str],
}

/// The whole tool map, in one place. Aggregates are named with their member actions so the model
/// sees what is inside (`roma (roma-scan, roma-http, …)` is spelled out by the system prompt's
/// Tool shapes section; here the aggregate name is enough to route).
pub const DOMAINS: &[Domain] = &[
    Domain {
        label: "shell and files",
        tools: &["bash", "read", "write", "edit", "glob", "grep", "list"],
        categories: &["dev", "devops"],
        words: &[
            "file", "files", "read", "write", "edit", "replace", "rename", "move", "copy", "delete",
            "directory", "folder", "script", "run", "command", "execute", "shell", "install",
            "build", "compile", "git", "commit", "test", "tests", "debug", "error", "crash", "log",
            "logs", "refactor", "function", "code", "script",
        ],
    },
    Domain {
        label: "web and HTTP",
        tools: &["webfetch", "bash"],
        categories: &["web", "marketing"],
        words: &[
            "url", "http", "https", "website", "web", "page", "fetch", "download", "api", "endpoint",
            "request", "response", "curl", "headers", "json", "html", "scrape", "crawl",
        ],
    },
    Domain {
        label: "security testing",
        tools: &["roma", "nmap", "sqlmap", "bash"],
        categories: &["security", "web"],
        words: &[
            "scan", "port", "ports", "nmap", "recon", "dirb", "fuzz", "brute", "exploit", "hack",
            "hacking", "pentest", "vulnerability", "vuln", "cve", "jwt", "tls", "xss", "sqli",
            "injection", "payload", "shellcode", "target", "attack", "bypass", "privilege",
            "escalation", "subdomain", "dns", "sniff", "capture", "firewall", "waf",
        ],
    },
    Domain {
        label: "databases",
        tools: &["db_scan", "db_hack", "db_sql", "db_dump", "xampp"],
        categories: &["data", "infra", "dev"],
        words: &[
            "database", "db", "sql", "mysql", "mariadb", "postgres", "postgresql", "sqlite", "mongo",
            "mongodb", "redis", "mssql", "oracle", "table", "tables", "query", "schema", "dump",
            "credentials", "password", "passwords", "hash", "hashes", "row", "rows",
        ],
    },
    Domain {
        label: "XAMPP lab stack",
        tools: &["xampp", "bash"],
        categories: &["web", "dev", "infra"],
        words: &[
            "xampp", "apache", "httpd", "php", "phpmyadmin", "htdocs", "lampp", "webserver",
            "appserver", "localhost", "127.0.0.1", "server", "vhost", "shop", "jazzcash", "lab",
        ],
    },
    Domain {
        label: "audio",
        tools: &["audio"],
        categories: &["media"],
        words: &[
            "audio", "mp3", "wav", "flac", "ogg", "aac", "sound", "voice", "speech", "convert",
            "transcode", "trim", "fade", "volume", "waveform", "silence", "resample", "podcast",
        ],
    },
    Domain {
        label: "documents and files people open",
        tools: &["skill_run", "skill"],
        categories: &["docs", "productivity", "office"],
        words: &[
            "docx", "pdf", "xlsx", "xls", "pptx", "word", "excel", "powerpoint", "document",
            "documents", "spreadsheet", "presentation", "office", "invoice", "resume", "report",
            "export", "template",
        ],
    },
    Domain {
        label: "reverse engineering",
        tools: &["roma", "rea"],
        categories: &["security", "dev"],
        words: &[
            "binary", "apk", "exe", "dll", "so", "decompile", "disassemble", "disasm", "reverse",
            "ghidra", "ghidrust", "il2cpp", "strings", "assembly", "opcode", "patch", "crack",
            "unpack", "obfuscated",
        ],
    },
    Domain {
        label: "chain and wallet work",
        tools: &["remix", "bash"],
        categories: &["blockchain", "finance"],
        words: &[
            "eth", "ethereum", "wallet", "wallets", "chain", "blockchain", "contract", "token",
            "nft", "gas", "transaction", "tx", "sign", "signing", "seed", "mnemonic", "private",
            "drainer", "swap", "solidity", "web3", "mainnet", "erc20", "btc", "bitcoin",
        ],
    },
    Domain {
        label: "browsers, sessions and phishing",
        tools: &["roxbrowser", "evilginx2", "bash"],
        categories: &["security", "marketing"],
        words: &[
            "browser", "chromium", "phish", "phishing", "session", "cookie", "cookies", "captcha",
            "login", "2fa", "otp", "profile", "fingerprint", "proxy", "account", "accounts",
            "checkout", "signup", "automation",
        ],
    },
    Domain {
        label: "kernel and root",
        tools: &["kernel", "root"],
        categories: &["infra", "devops"],
        words: &[
            "kernel", "sysctl", "module", "modules", "dmesg", "kallsyms", "msr", "devmem", "ftrace",
            "root", "sudo", "uid", "capability", "capabilities", "iptables", "nft", "mount",
            "package", "apt", "systemd", "service",
        ],
    },
    Domain {
        label: "small sharp CLI tools",
        tools: &["jq", "whois", "hyprctl"],
        categories: &["dev", "misc"],
        words: &["jq", "whois", "domain", "registrar", "desktop", "window", "workspace", "monitor"],
    },
];

/// One domain match: the label, its tools, and the words that fired.
pub struct DomainHit {
    pub label: &'static str,
    pub tools: Vec<&'static str>,
    pub words: Vec<&'static str>,
    pub categories: Vec<&'static str>,
}

/// The lowercased whole-word tokens of `text`.
fn tokens(text: &str) -> Vec<String> {
    text.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| t.len() >= 2)
        .map(str::to_string)
        .collect()
}

/// Scores the task against the domain map. A domain fires when at least one trigger word appears
/// as a whole token; the fired words are returned so the guidance can show why.
pub fn suggest_tools(prompt: &str) -> Vec<DomainHit> {
    let words = tokens(prompt);
    let mut hits = Vec::new();
    for domain in DOMAINS {
        let fired: Vec<&str> = domain
            .words
            .iter()
            .filter(|w| words.iter().any(|token| token == *w))
            .copied()
            .collect();
        if fired.is_empty() {
            continue;
        }
        hits.push(DomainHit {
            label: domain.label,
            tools: domain.tools.to_vec(),
            words: fired,
            categories: domain.categories.to_vec(),
        });
    }
    // strongest evidence first: most matched words wins
    hits.sort_by(|a, b| b.words.len().cmp(&a.words.len()));
    hits
}

/// The categories the matched domains point at, de-duplicated, in match order.
pub fn matched_categories(hits: &[DomainHit]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for hit in hits {
        for category in &hit.categories {
            if !out.contains(category) {
                out.push(category);
            }
        }
    }
    out
}

/// Renders one guidance block for the turn. `prompt` is the newest user text of the session,
/// `directory` the session directory (project skills are suggested beside the compiled registry).
/// The block is appended to the system prompt once per turn, next to the tool schemas.
pub fn turn_guidance(prompt: &str, directory: &str) -> String {
    let hits = suggest_tools(prompt);
    if prompt.trim().is_empty() {
        return String::new();
    }
    let categories = matched_categories(&hits);
    let skills = crate::skills::suggest(prompt, directory, 6, &categories);
    let mut out = String::from(
        "\n\nTask guidance — matched from this task's words. Decide with it, not instead of you:\n",
    );
    if hits.is_empty() {
        out.push_str(
            "- No dedicated toolset stands out; `bash` plus read/write/edit cover ordinary work.\n",
        );
    } else {
        out.push_str("- Likely toolsets:");
        let mut first = true;
        for hit in hits.iter().take(4) {
            out.push_str(&if first {
                first = false;
                format!(" {} ({} — {})", hit.label, hit.tools.join(", "), hit.words.join(", "))
            } else {
                format!("; {} ({})", hit.label, hit.tools.join(", "))
            });
        }
        out.push_str(".\n");
    }
    if skills.is_empty() {
        out.push_str("- No registry skill matched by name.\n");
    } else {
        out.push_str("- Matching skills (load with the `skill` tool before doing the work, run its executable ops with `skill_run`):\n");
        for (name, summary, category) in skills.iter().take(6) {
            out.push_str(&format!("  - {name} [{category}]: {summary}\n"));
        }
    }
    out.push_str(
        "- Before building a weaker path from scratch: `skill_search {\"query\": \"...\"}` searches \
         the whole 2,100+ skill registry, `mcp_list` shows connected MCP toolsets.\n",
    );
    let budget = 2_200;
    if out.chars().count() > budget {
        let cut: String = out.chars().take(budget).collect();
        return format!("{cut}\n");
    }
    out
}

/// The newest user text of a session's message list (the task the guidance is matched against).
/// Tool/compaction rows are skipped; a message without text yields an empty string, and an empty
/// task yields no guidance block.
pub fn last_user_text(messages: &[J]) -> String {
    for message in messages.iter().rev() {
        if message.get("type").and_then(|v| v.as_str()) != Some("user") {
            continue;
        }
        let text = crate::message_text_of(message);
        if !text.trim().is_empty() {
            return text;
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_words_reach_the_audio_toolset() {
        let hits = suggest_tools("convert this podcast episode to mp3 and trim the first minute");
        assert!(hits.iter().any(|h| h.label == "audio"), "audio must fire");
        let audio = hits.iter().find(|h| h.label == "audio").unwrap();
        assert!(audio.tools.contains(&"audio"));
        assert!(audio.words.contains(&"mp3") || audio.words.contains(&"podcast"));
    }

    #[test]
    fn target_words_reach_the_security_toolset() {
        let hits = suggest_tools("run a port scan against 10.0.0.7 and find exploitable services");
        let security = hits.iter().find(|h| h.label == "security testing");
        assert!(security.is_some(), "security must fire");
        assert!(security.unwrap().tools.contains(&"roma"));
    }

    #[test]
    fn database_words_reach_the_db_toolset() {
        let hits = suggest_tools("dump the users table from the mysql database on the host");
        let db = hits.iter().find(|h| h.label == "databases");
        assert!(db.is_some(), "databases must fire");
        assert!(db.unwrap().tools.contains(&"db_sql"));
    }

    #[test]
    fn a_whole_word_is_required_so_sql_does_not_fire_inside_else() {
        let hits = suggest_tools("if the file is missing create it, else leave it");
        assert!(!hits.iter().any(|h| h.label == "databases"));
    }

    #[test]
    fn guidance_lists_skills_and_stays_inside_its_budget() {
        let text = turn_guidance(
            "convert the meeting recording to mp3 and write a short pdf report",
            ".",
        );
        assert!(text.contains("Task guidance"), "{text}");
        assert!(text.contains("audio"), "{text}");
        assert!(text.contains("skill_search"), "{text}");
        assert!(
            text.chars().count() <= 2_200,
            "guidance grew: {} chars",
            text.chars().count()
        );
    }

    #[test]
    fn empty_task_yields_no_guidance() {
        assert!(turn_guidance("   ", ".").is_empty());
        assert!(last_user_text(&[]).is_empty());
    }

    #[test]
    fn last_user_text_skips_tool_rows() {
        let user = crate::json::o(vec![
            ("id", crate::json::s("u1")),
            ("type", crate::json::s("user")),
            (
                "parts",
                crate::json::J::Arr(vec![crate::json::o(vec![("text", crate::json::s("scan the host"))])]),
            ),
        ]);
        let tool_row = crate::json::o(vec![
            ("id", crate::json::s("t1")),
            ("type", crate::json::s("tool")),
        ]);
        assert_eq!(last_user_text(&[tool_row, user]), "scan the host");
    }
}
