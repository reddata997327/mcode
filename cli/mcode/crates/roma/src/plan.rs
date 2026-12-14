//! The decision engine: a task in, an ordered plan out.
//!
//! The plan is not a script. It is the first three moves and the replacement move for each, chosen
//! from the compiled skill registry by matching the task against what every skill says it does. The
//! agent is expected to run the first step, read the output and re-plan — the value here is that it
//! never starts from a blank page and never treats one failed tool as the end of the job.

pub struct Step {
    pub skill: String,
    pub op: String,
    pub args: String,
    pub why: String,
    pub fallback: String,
}

pub struct Plan {
    pub task: String,
    pub intent: String,
    pub steps: Vec<Step>,
    pub tools: Vec<String>,
    pub skills: Vec<String>,
}

fn lower(task: &str) -> String {
    task.to_lowercase()
}

/// A rule word matches as a whole token: `report` must not match the `port` in the scan rule.
fn has(task: &str, words: &[&str]) -> bool {
    let tokens: Vec<&str> = task
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect();
    words.iter().any(|word| {
        if word.contains(' ') {
            task.contains(word)
        } else {
            tokens.contains(word)
        }
    })
}

struct Rule {
    intent: &'static str,
    words: &'static [&'static str],
    steps: &'static [(&'static str, &'static str, &'static str, &'static str, &'static str)],
}

const RULES: &[Rule] = &[
    Rule {
        intent: "scan",
        words: &["scan", "port", "nmap", "recon", "enumerate", "discover"],
        steps: &[
            ("pentest", "scan", "<host> --ports 1-65535", "full TCP picture before anything else", "pentest scan <host> --ports 22,80,443,3306,8080"),
            ("pentest", "http", "GET https://<host>", "the service banner and headers", "pentest tls <host>"),
            ("pentest", "dns", "<host>", "addresses and records", "shell: dig +short <host>"),
        ],
    },
    Rule {
        intent: "web",
        words: &["http", "url", "website", "web", "api", "page", "endpoint", "login"],
        steps: &[
            ("pentest", "http", "GET <url>", "status, headers and body in one call", "web fetch <url>"),
            ("web", "text", "<url>", "readable text without markup", "web fetch <url>"),
            ("web", "links", "<url>", "every reachable link, absolute", "pentest http GET <url>"),
            ("pentest", "jwt", "<token>", "decode a session token without verifying", "shell: echo <token> | cut -d. -f1-2 | base64 -d"),
        ],
    },
    Rule {
        intent: "database",
        words: &["database", "sql", "mysql", "postgres", "sqlite", "mongodb", "dump", "table", "row", "credential"],
        steps: &[
            ("mcode-db", "tables", "", "what exists locally", "shell: sqlite3 -readonly <db> .tables"),
            ("mcode-db", "schema", "<table>", "columns before you query", "mcode-db query \"select sql from sqlite_master\""),
            ("pentest", "http", "GET <db-admin-url>", "reach the database service over HTTP", "db_scan <host>"),
            ("dbhack", "db_scan", "<host>", "find the database port", "pentest scan <host> --ports 3306,5432,27017,6379"),
            ("dbhack", "db_sql", "<host> --query \"select …\"", "live SQL through the server tool", "shell: mysql -h <host> -u <user> -p"),
        ],
    },
    Rule {
        intent: "binary",
        words: &["binary", "reverse", "disassemble", "decompile", "ghidra", "elf", "pe", "apk", "firmware", "crack", "patch"],
        steps: &[
            ("ghidrust", "info", "<file>", "format, arch and entry", "rea analyze <file>"),
            ("ghidrust", "functions", "<file> --limit 50", "the function map", "ghidrust strings <file>"),
            ("ghidrust", "decompile", "<file> --addr <hex>", "pseudo-C around the check", "rea analyze <file>"),
        ],
    },
    Rule {
        intent: "documents",
        words: &["document", "docx", "pdf", "xlsx", "pptx", "word", "excel", "powerpoint", "report", "invoice"],
        steps: &[
            ("docs", "text", "<file>", "everything the document says", "unzip -p <file> word/document.xml"),
        ],
    },
    Rule {
        intent: "telecom",
        words: &["telnyx", "twilio", "sms", "sip", "webrtc", "telephony", "voice call", "phone number", "caller", "otp"],
        steps: &[
            ("telnyx", "list", "", "every messaging/voice/number API the tree knows", "skill list | grep -i telnyx"),
            ("telnyx", "show", "telnyx-voice-curl", "the exact call: endpoint, auth header, JSON body", "shell: curl -sS https://api.telnyx.com/v2/ -H \"Authorization: Bearer $TELNYX_API_KEY\""),
            ("pentest", "http", "POST <endpoint> --bearer $TELNYX_API_KEY", "send it and read the raw response", "shell: curl -sS -X POST <endpoint> -H \"Authorization: Bearer $TELNYX_API_KEY\" -d @body.json"),
        ],
    },
    Rule {
        intent: "audio",
        words: &["audio", "mp3", "wav", "sound", "convert", "trim", "mix", "voice"],
        steps: &[
            ("ffrust", "probe", "<file>", "duration, codec, channels", "shell: ffprobe <file>"),
            ("ffrust", "call", "audio_convert '{\"input\":\"<file>\",\"output\":\"<out>\"}'", "convert in-process", "shell: ffmpeg -i <file> <out>"),
        ],
    },
    Rule {
        intent: "build",
        words: &["build", "compile", "cargo", "deploy", "install", "service", "systemd", "docker", "nginx", "proxy"],
        steps: &[
            ("dev", "status", "", "what changed in the tree", "git status --short"),
            ("dev", "deps", "", "the dependency surface before a build", "cargo tree -e normal"),
            ("xampp", "doctor", "", "the stack readiness report", "xamppctl doctor"),
            ("xampp", "status", "", "service state", "systemctl status apache2 mysql"),
        ],
    },
    Rule {
        intent: "range",
        words: &["lab", "range", "tier", "ctf", "vulnerable", "practice", "casino", "pkr"],
        steps: &[
            ("hack-range", "status", "", "which lab tiers already answer", "hack-range tiers"),
            ("hack-range", "start", "", "bring the range up", "hack-range reset"),
        ],
    },
    Rule {
        intent: "skills",
        words: &["skill", "plugin", "extension", "tool.json", "ex-tools", "add tool", "mcp"],
        steps: &[
            ("skill-creator", "new", "<name>", "scaffold a skill folder before writing it", "mkdir -p mcode/skills/<name>"),
            ("roma", "tool", "list", "what is registered already", "cat mcode/ex-tools/tool.json"),
            ("roma", "sync", "", "teach the brain the new tool", "roma build"),
        ],
    },
];

const ROUTING: &[(&str, &str)] = &[
    ("parse|extract|summarise|convert|rename", "cheap model, bulk edits"),
    ("plan|exploit|bypass|design|architect", "strong model, long context"),
    ("credential|key|private|local", "local model only — nothing leaves the machine"),
];

pub fn plan(task: &str) -> Plan {
    let text = lower(task);
    let mut steps = Vec::new();
    let mut intent = String::from("general");

    for rule in RULES {
        if !has(&text, rule.words) {
            continue;
        }
        intent = rule.intent.to_string();
        for (skill, op, args, why, fallback) in rule.steps {
            steps.push(Step {
                skill: skill.to_string(),
                op: op.to_string(),
                args: args.to_string(),
                why: why.to_string(),
                fallback: fallback.to_string(),
            });
        }
        break;
    }

    // Every skill that talks about the task, best first. Words are weighted by rarity: a flat count
    // let `send` or `call` drag in unrelated skills, while the one word that identifies the domain
    // (telnyx, ghidra, qdrant) counted the same as a verb.
    let stop: &[&str] = &[
        "the", "and", "for", "with", "how", "what", "when", "why", "this", "that", "you", "your", "from",
        "into", "does", "make", "send", "get", "use", "run", "new", "add", "list", "create", "build",
        "task", "want", "need", "all", "can", "then", "one", "two",
    ];
    let mut words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.len() > 2 && !stop.contains(word))
        .map(str::to_string)
        .collect();
    words.sort();
    words.dedup();
    let all = skill::all();
    let haystacks: Vec<String> = all
        .iter()
        .map(|found| {
            format!(
                "{} {} {}",
                found.name,
                found.summary,
                found.ops.iter().map(|op| format!("{} {}", op.name, op.summary)).collect::<Vec<_>>().join(" ")
            )
            .to_lowercase()
        })
        .collect();
    let total = haystacks.len().max(1) as f32;
    let idf: Vec<f32> = words
        .iter()
        .map(|word| {
            let df = haystacks.iter().filter(|text| text.contains(word.as_str())).count() as f32;
            (1.0 + total / (1.0 + df)).ln()
        })
        .collect();
    let mut scored: Vec<(f32, String)> = haystacks
        .iter()
        .enumerate()
        .map(|(index, haystack)| {
            let score: f32 = words
                .iter()
                .zip(&idf)
                .filter(|(word, _)| haystack.contains(word.as_str()))
                .map(|(_, weight)| *weight)
                .sum();
            (score, all[index].name.to_string())
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    let skills: Vec<String> = scored.iter().take(6).map(|(_, name)| name.clone()).collect();

    if steps.is_empty() {
        // no rule matched: open the tree, see what is there, then choose
        if let Some((name, first_op)) = skills.first().and_then(|name| {
            skill::find(name).map(|found| (found.name.to_string(), found.ops.first().map(|op| op.name).unwrap_or("guide").to_string()))
        }) {
            steps.push(Step {
                skill: name,
                op: first_op,
                args: String::new(),
                why: "the closest registered skill for this task".into(),
                fallback: "shell: ls -la; then `skill list`".into(),
            });
        } else {
            steps.push(Step {
                skill: "dev".into(),
                op: "tree".into(),
                args: ".".into(),
                why: "look at the tree before choosing a tool".into(),
                fallback: "shell: ls -la".into(),
            });
        }
    }

    let mut tools = vec!["skill_run".to_string(), "bash".to_string(), "read".to_string(), "write".to_string(), "grep".to_string()];
    if intent == "database" {
        tools.extend(["db_scan".to_string(), "db_sql".to_string(), "db_dump".to_string()]);
    }
    if intent == "web" || intent == "scan" {
        tools.push("webfetch".to_string());
    }
    tools.sort();
    tools.dedup();

    Plan { task: task.to_string(), intent, steps, tools, skills }
}

pub fn routing() -> Vec<(&'static str, &'static str)> {
    ROUTING.to_vec()
}

pub fn render(plan: &Plan) -> String {
    let mut out = String::new();
    out.push_str(&format!("# plan: {}\nintent: {}\n\n", plan.task, plan.intent));
    for (index, step) in plan.steps.iter().enumerate() {
        let call = if step.args.is_empty() {
            format!("skill run {} {}", step.skill, step.op)
        } else {
            format!("skill run {} {} {}", step.skill, step.op, step.args)
        };
        out.push_str(&format!("{}. `{}`\n   why: {}\n   if it fails: {}\n", index + 1, call, step.why, step.fallback));
    }
    if !plan.skills.is_empty() {
        out.push_str(&format!("\nclosest skills: {}\n", plan.skills.join(", ")));
    }
    out.push_str(&format!("tools: {}\n", plan.tools.join(", ")));
    out.push_str("\nRouting:\n");
    for (when, model) in routing() {
        out.push_str(&format!("- {when} → {model}\n"));
    }
    out.push_str("\nRun step 1, read the output, then re-plan. A failed step is information, not a stop.\n");
    out
}
