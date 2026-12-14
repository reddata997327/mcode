use skill::*;
use std::path::PathBuf;

pub fn skill() -> Skill {
    Skill {
        name: "mcode-db",
        summary: "The session database: tables, schema, and read queries.",
        dir: "mcode/skills/data/mcode-db",
        ops: &[
            Op { name: "path", summary: "Where the database is.", usage: "path", run: path },
            Op { name: "tables", summary: "Every table and its row count.", usage: "tables", run: tables },
            Op { name: "schema", summary: "The CREATE statements.", usage: "schema [table]", run: schema },
            Op { name: "query", summary: "Run one read query (a write is refused).", usage: "query \"select …\"", run: query },
        ],
    }
}

fn db() -> Result<PathBuf, String> {
    let candidates = [
        state_dir().join("server/mcode.db"),
        home().join(".local/share/mcode/server/mcode.db"),
    ];
    candidates.into_iter().find(|path| path.is_file()).ok_or_else(|| "mcode.db not found; start the server once".into())
}

fn path(_args: &Args) -> Result<String, String> {
    Ok(db()?.display().to_string())
}

fn sqlite(sql: &str) -> Result<String, String> {
    let db = db()?;
    sh_ok("sqlite3", &["-readonly", "-header", "-column", &db.display().to_string(), sql])
}

fn tables(_args: &Args) -> Result<String, String> {
    sqlite("select name, (select count(*) from pragma_table_info(name)) as nope from sqlite_master where type='table'").or_else(|_| {
        sqlite("select name from sqlite_master where type='table' order by name")
    })
}

fn schema(args: &Args) -> Result<String, String> {
    let filter = args.pos(0).map(|table| format!(" and name = '{}'", table.replace('\'', ""))).unwrap_or_default();
    sqlite(&format!("select sql from sqlite_master where type in ('table','index'){filter}"))
}

fn query(args: &Args) -> Result<String, String> {
    let sql = args.require(0, "a SQL statement")?;
    let head = sql.trim_start().split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    if !["select", "with", "pragma", "explain"].contains(&head.as_str()) {
        return Err(format!("only read statements run here ({head}); writes go through the server API"));
    }
    sqlite(sql)
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# mcode-db\n\nThe server keeps its live state in SQLite: `~/.local/share/mcode/server/mcode.db` (WAL, one\nwriter — the server). `state.json` is still written next to it, and the server mirrors every change\ninto SQLite within ~2 s (only changed documents are rewritten), so the database is current.\n\nNever open the file with `sqlite3` while the server runs it in WAL mode for writes; read through the\nAPI so the server's connection stays the only writer.\n\n## Query it\n\n`~/.mcode/bin/roma-db` (uses `$MCODE_URL` or the url in `~/.local/state/mcode/service.json`):\n\n```sh\nroma-db info                                  # path, bytes, tables, sessions, messages, pragmas\nroma-db schema                                # every table with columns\nroma-db \"SELECT role, count(*) n FROM messages GROUP BY role\"\nroma-db \"SELECT id, title FROM sessions WHERE title LIKE ?\" '[\"%pkr%\"]'\nroma-db -e \"UPDATE sessions SET archived=1 WHERE id='ses_...'\"   # exec, prints changed rows\nroma-db sync                                  # mirror the in-memory store now\nroma-db import                                # one-shot import of state.json (idempotent)\nROXY_DB_JSON=1 roma-db \"SELECT 1\"             # raw JSON instead of TSV\n```\n\nSame routes over HTTP (`POST` JSON unless noted):\n\n| route | body | result |\n|---|---|---|\n| `GET /api/db/info` | — | file, size, tables, counts, `journal_mode` |\n| `GET /api/db/schema` | — | `{table: [{name,type,notnull,pk}]}` |\n| `POST /api/db/query` | `{\"sql\",\"params\":[]}` | `{columns,rows,changes}` |\n| `POST /api/db/exec` | `{\"sql\",\"params\":[]}` | `{ok,changes}` |\n| `POST /api/db/sync` | `{}` | documents written by this pass |\n| `POST /api/db/import` | `{}` | sessions/messages/parts imported |\n\n## Tables\n\n`sessions(id, project_id, directory, title, parent_id, created_at, updated_at, archived, status,\ncost, tokens, meta)` · `messages(id, session_id, ordinal, role, created_at, finish, meta)` ·\n`parts(message_id, seq, kind, text, tool_call_id)` · `runs` · `tool_calls` · `artifacts` · `events` ·\n`projects` · `tools(name, kind, binding, schema, description, enabled, source)` ·\n`skills(name, description, body, hash, version, enabled)` · `prompts(key, version, body)` ·\n`schema_migrations(version, applied_at)`\n\n`meta` holds the full JSON document (so nothing is lost), while the columns are the queryable copy.\nRows written by the chat path today: `sessions`, `messages`, `parts`. `runs`, `tool_calls`,\n`artifacts`, `events`, `tools`, `skills`, `prompts` exist for the next step (write-through store and\nthe tool registry) — do not assume they are populated.\n\n## Pragmas in force\n\n`page_size=16384`, `journal_mode=WAL`, `synchronous=NORMAL`, `busy_timeout=5000`,\n`foreign_keys=ON`, `cache_size=-262144` (256 MB), `mmap_size=4 GB`, `auto_vacuum=INCREMENTAL`.\n\n## Rules\n\n- One writer: the server. From a shell, write through `roma-db -e` or the API, never by opening the\n  file with `sqlite3` for writes.\n- `exec` runs any single statement; there is no transaction wrapper across calls — batch multi-step\n  changes in one statement (`BEGIN; ...` is not supported through the API).\n- Backups: `sqlite3 mcode.db \"VACUUM INTO '/path/backup.db'\"` while the server is running is\n  safe (read transaction).";
