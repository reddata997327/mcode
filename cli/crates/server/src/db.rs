//! The mcode database: one SQLite file under the data directory, WAL, single writer.
//!
//! This is the persistent store the server's sessions, messages, runs, tools and artifacts are
//! meant to live in (see `STATUS.md`). It is opened lazily on first use and exposed over the
//! local API so the CLI, the TUI and the agent all read and write the same file:
//!
//! - `GET  /api/db/info`    file, size, page/table counts, pragmas
//! - `GET  /api/db/schema`  every table with its columns
//! - `POST /api/db/query`   `{ "sql": "...", "params": [...] }` → columns + rows (any statement)
//! - `POST /api/db/exec`    same body, returns the changed-row count
//! - `POST /api/db/import`  one-shot import of the legacy `state.json` sessions/messages
//!
//! Only the loopback listener reaches these routes; the file itself stays `0600` in the data dir.

use crate::json::{self, J};
use rusqlite::types::{Value, ValueRef};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

/// The schema, applied on open. Every statement is idempotent.
const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS projects (
    id         TEXT PRIMARY KEY,
    path       TEXT UNIQUE NOT NULL,
    name       TEXT,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS sessions (
    id         TEXT PRIMARY KEY,
    project_id TEXT,
    directory  TEXT,
    title      TEXT,
    parent_id  TEXT,
    created_at INTEGER,
    updated_at INTEGER,
    archived   INTEGER NOT NULL DEFAULT 0,
    status     TEXT,
    cost       REAL NOT NULL DEFAULT 0,
    tokens     INTEGER NOT NULL DEFAULT 0,
    meta       TEXT
);
CREATE TABLE IF NOT EXISTS messages (
    id         TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    ordinal    INTEGER NOT NULL,
    role       TEXT,
    created_at INTEGER,
    finish     TEXT,
    meta       TEXT
);
CREATE TABLE IF NOT EXISTS parts (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    message_id   TEXT NOT NULL,
    seq          INTEGER NOT NULL,
    kind         TEXT,
    text         TEXT,
    tool_call_id TEXT
);
CREATE TABLE IF NOT EXISTS runs (
    id         TEXT PRIMARY KEY,
    session_id TEXT,
    started_at INTEGER,
    ended_at   INTEGER,
    exit       INTEGER,
    provider   TEXT,
    model      TEXT,
    meta       TEXT
);
CREATE TABLE IF NOT EXISTS tool_calls (
    id          TEXT PRIMARY KEY,
    run_id      TEXT,
    message_id  TEXT,
    name        TEXT,
    input       TEXT,
    output_ref  TEXT,
    exit        INTEGER,
    ms          INTEGER
);
CREATE TABLE IF NOT EXISTS artifacts (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id       TEXT,
    tool_call_id TEXT,
    path         TEXT,
    sha256       TEXT,
    bytes        INTEGER,
    mime         TEXT,
    created_at   INTEGER
);
CREATE TABLE IF NOT EXISTS events (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT,
    seq        INTEGER,
    kind       TEXT,
    payload    TEXT,
    at         INTEGER
);
CREATE TABLE IF NOT EXISTS tools (
    name        TEXT PRIMARY KEY,
    kind        TEXT NOT NULL,
    binding     TEXT,
    schema      TEXT,
    description TEXT,
    enabled     INTEGER NOT NULL DEFAULT 1,
    source      TEXT
);
CREATE TABLE IF NOT EXISTS prompts (
    key     TEXT PRIMARY KEY,
    version INTEGER NOT NULL DEFAULT 1,
    body    TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS skills (
    name        TEXT PRIMARY KEY,
    description TEXT,
    body        TEXT,
    hash        TEXT,
    version     TEXT,
    enabled     INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS messages_by_session ON messages(session_id, ordinal);
CREATE INDEX IF NOT EXISTS parts_by_message ON parts(message_id, seq);
CREATE INDEX IF NOT EXISTS events_by_session ON events(session_id, seq);
CREATE INDEX IF NOT EXISTS tool_calls_by_run ON tool_calls(run_id);
CREATE INDEX IF NOT EXISTS artifacts_by_run ON artifacts(run_id);
CREATE INDEX IF NOT EXISTS runs_by_session ON runs(session_id, started_at);
"#;

/// The database file: `$MCODE_DB`, else `<XDG_DATA_HOME or ~/.local/share>/mcode/server/mcode.db`.
pub fn path() -> PathBuf {
    if let Some(path) = std::env::var_os("MCODE_DB") {
        let path = PathBuf::from(path);
        if !path.as_os_str().is_empty() {
            return path;
        }
    }
    let root = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    root.join("mcode").join("server").join("mcode.db")
}

/// Connections the pool opens at most. WAL puts the readers beside the single writer, so this number only bounds
/// memory; before the pool, one `Mutex<Connection>` serialized every session-list read, part write and mirror pass
/// behind whichever request held it.
const POOL_MAX: usize = 8;

/// Opens one connection with the pragmas every connection needs. `first` also sets the file-level pragmas
/// (`page_size`, `auto_vacuum`), which only take effect on an empty database.
fn open_conn(file: &Path, first: bool) -> Result<Connection, String> {
    let conn = Connection::open(file).map_err(|e| format!("open {}: {e}", file.display()))?;
    if first {
        conn.execute_batch("PRAGMA page_size=16384; PRAGMA auto_vacuum=INCREMENTAL;")
            .map_err(|e| format!("pragma: {e}"))?;
    }
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;
         PRAGMA busy_timeout=5000;
         PRAGMA foreign_keys=ON;
         PRAGMA cache_size=-262144;
         PRAGMA mmap_size=4294967296;",
    )
    .map_err(|e| format!("pragma: {e}"))?;
    Ok(conn)
}

/// A small hand-off pool: idle connections, a condvar for the waiters, and a hard cap on how many are open.
struct ConnPool {
    file: PathBuf,
    idle: Mutex<Vec<Connection>>,
    ready: Condvar,
    open: AtomicUsize,
}

impl ConnPool {
    /// A pooled connection. It returns to the idle list when the guard drops, so a handler that returns early still
    /// hands its connection back.
    fn get(&self) -> Result<Pooled<'_>, String> {
        loop {
            if let Ok(mut idle) = self.idle.lock() {
                if let Some(conn) = idle.pop() {
                    return Ok(Pooled {
                        pool: self,
                        conn: Some(conn),
                    });
                }
            } else {
                return Err("db lock poisoned".to_string());
            }
            if self.open.load(Ordering::Relaxed) < POOL_MAX {
                // Reserve a slot before opening, so two threads cannot both pass the cap.
                if self.open.fetch_add(1, Ordering::AcqRel) < POOL_MAX {
                    match open_conn(&self.file, false) {
                        Ok(conn) => {
                            return Ok(Pooled {
                                pool: self,
                                conn: Some(conn),
                            });
                        }
                        Err(why) => {
                            self.open.fetch_sub(1, Ordering::AcqRel);
                            self.ready.notify_one();
                            return Err(why);
                        }
                    }
                }
                self.open.fetch_sub(1, Ordering::AcqRel);
            }
            let guard = self
                .idle
                .lock()
                .map_err(|_| "db lock poisoned".to_string())?;
            let _ = self
                .ready
                .wait_timeout(guard, std::time::Duration::from_millis(50))
                .map_err(|_| "db lock poisoned".to_string())?;
        }
    }
}

/// A connection borrowed from [`ConnPool`]; dereferences to `Connection`.
struct Pooled<'a> {
    pool: &'a ConnPool,
    conn: Option<Connection>,
}

impl std::ops::Deref for Pooled<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        self.conn.as_ref().expect("pooled connection is live")
    }
}

impl Drop for Pooled<'_> {
    fn drop(&mut self) {
        if let Some(conn) = self.conn.take() {
            match self.pool.idle.lock() {
                Ok(mut idle) => {
                    idle.push(conn);
                    self.pool.ready.notify_one();
                }
                Err(_) => {
                    self.pool.open.fetch_sub(1, Ordering::AcqRel);
                }
            }
        }
    }
}

struct Db {
    pool: ConnPool,
    file: PathBuf,
    /// `s:<sessionID>` / `m:<messageID>` -> hash of the last document written to SQLite, so a
    /// mirror pass rewrites only what changed instead of the whole 1.2 MB state every 2 s.
    written: Mutex<std::collections::HashMap<String, u64>>,
}

impl Db {
    fn open(file: PathBuf) -> Result<Self, String> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        }
        // One connection applies the schema and the one-time pragmas; the pool then opens the rest on demand.
        let conn = open_conn(&file, true)?;
        conn.execute_batch(SCHEMA)
            .map_err(|e| format!("schema: {e}"))?;
        conn.execute(
            "INSERT OR REPLACE INTO schema_migrations(version, applied_at) VALUES (1, ?1)",
            [now_ms()],
        )
        .map_err(|e| format!("migration row: {e}"))?;
        // The tests and the server both write through this handle; serialize it.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600));
        }
        Ok(Self {
            pool: ConnPool {
                file: file.clone(),
                idle: Mutex::new(vec![conn]),
                ready: Condvar::new(),
                open: AtomicUsize::new(1),
            },
            file,
            written: Mutex::new(std::collections::HashMap::new()),
        })
    }

    fn json_query(&self, sql: &str, params: &[Value]) -> Result<J, String> {
        let conn = self.pool.get()?;
        let mut stmt = conn.prepare(sql).map_err(|e| format!("prepare: {e}"))?;
        let columns: Vec<String> = stmt
            .column_names()
            .iter()
            .map(|name| name.to_string())
            .collect();
        let mut rows = stmt
            .query(rusqlite::params_from_iter(params.iter()))
            .map_err(|e| format!("query: {e}"))?;
        let mut out: Vec<J> = Vec::new();
        while let Some(row) = rows.next().map_err(|e| format!("row: {e}"))? {
            let mut values = Vec::with_capacity(columns.len());
            for index in 0..columns.len() {
                let value = row
                    .get_ref(index)
                    .map_err(|e| format!("column {index}: {e}"))?;
                values.push(value_to_json(value));
            }
            out.push(J::Arr(values));
        }
        Ok(json::o(vec![
            ("columns", J::Arr(columns.into_iter().map(J::Str).collect())),
            ("rows", J::Arr(out)),
            ("changes", json::n(0.0)),
        ]))
    }

    fn exec(&self, sql: &str, params: &[Value]) -> Result<J, String> {
        let conn = self.pool.get()?;
        let mut stmt = conn.prepare(sql).map_err(|e| format!("prepare: {e}"))?;
        let changes = if stmt.column_count() > 0 {
            let mut rows = stmt
                .query(rusqlite::params_from_iter(params.iter()))
                .map_err(|e| format!("exec: {e}"))?;
            let mut n = 0u64;
            while rows.next().map_err(|e| format!("exec row: {e}"))?.is_some() {
                n += 1;
            }
            n as i64
        } else {
            stmt.execute(rusqlite::params_from_iter(params.iter()))
                .map_err(|e| format!("exec: {e}"))? as i64
        };
        Ok(json::o(vec![
            ("ok", J::Bool(true)),
            ("changes", json::n(changes as f64)),
        ]))
    }

    /// Writes the store's live documents into SQLite: sessions, messages and their parts.
    /// Unchanged documents are skipped (hash comparison), so this is cheap enough to run on a
    /// short timer.
    fn mirror(&self, sessions: &[J], messages: &[(String, Vec<J>)]) -> Result<J, String> {
        let mut written = self
            .written
            .lock()
            .map_err(|_| "db lock poisoned".to_string())?;
        let conn = self.pool.get()?;
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        let mut n_sessions = 0u64;
        let mut n_messages = 0u64;
        let mut n_parts = 0u64;
        for session in sessions {
            let Some(id) = session.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            if id.is_empty() {
                continue;
            }
            let text = json::to_string(session);
            let key = format!("s:{id}");
            let hash = doc_hash(&text);
            if written.get(&key) == Some(&hash) {
                continue;
            }
            tx.execute(
                "INSERT OR REPLACE INTO sessions(id, directory, title, parent_id, created_at, updated_at, archived, meta)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                rusqlite::params![
                    id,
                    session.get("directory").and_then(|v| v.as_str()),
                    session.get("title").and_then(|v| v.as_str()),
                    session.get("parentID").and_then(|v| v.as_str()),
                    session.get("time").and_then(|t| t.get("created")).and_then(|v| v.as_i64()),
                    session.get("time").and_then(|t| t.get("updated")).and_then(|v| v.as_i64()),
                    session.get("archived").and_then(|v| v.as_bool()).unwrap_or(false) as i64,
                    text
                ],
            )
            .map_err(|e| format!("session {id}: {e}"))?;
            written.insert(key, hash);
            n_sessions += 1;
        }
        for (session_id, list) in messages {
            for (ordinal, message) in list.iter().enumerate() {
                let Some(id) = message.get("id").and_then(|v| v.as_str()) else {
                    continue;
                };
                if id.is_empty() {
                    continue;
                }
                let text = json::to_string(message);
                let key = format!("m:{id}");
                let hash = doc_hash(&text);
                if written.get(&key) == Some(&hash) {
                    continue;
                }
                tx.execute(
                    "INSERT OR REPLACE INTO messages(id, session_id, ordinal, role, created_at, meta)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    rusqlite::params![
                        id,
                        session_id,
                        ordinal as i64,
                        message.get("type").and_then(|v| v.as_str()),
                        message.get("time_created").and_then(|v| v.as_i64()),
                        text
                    ],
                )
                .map_err(|e| format!("message {id}: {e}"))?;
                tx.execute(
                    "DELETE FROM parts WHERE message_id = ?1",
                    rusqlite::params![id],
                )
                .map_err(|e| format!("parts reset {id}: {e}"))?;
                if let Some(parts) = message.get("parts").and_then(|v| v.as_array()) {
                    for (seq, part) in parts.iter().enumerate() {
                        tx.execute(
                            "INSERT INTO parts(message_id, seq, kind, text, tool_call_id)
                             VALUES (?1, ?2, ?3, ?4, ?5)",
                            rusqlite::params![
                                id,
                                seq as i64,
                                part.get("type").and_then(|v| v.as_str()),
                                part.get("text")
                                    .and_then(|v| v.as_str())
                                    .map(str::to_string)
                                    .unwrap_or_else(|| json::to_string(part)),
                                part.get("callID").and_then(|v| v.as_str())
                            ],
                        )
                        .map_err(|e| format!("part {id}/{seq}: {e}"))?;
                        n_parts += 1;
                    }
                }
                written.insert(key, hash);
                n_messages += 1;
            }
        }
        // Prune rows the store no longer has (a deleted session or message). Only when the snapshot
        // is non-empty: an empty store means "not loaded yet", never "delete everything".
        let mut n_removed = 0u64;
        if !sessions.is_empty() {
            let present: std::collections::HashSet<&str> = sessions
                .iter()
                .filter_map(|session| session.get("id").and_then(|v| v.as_str()))
                .collect();
            let mut stale: Vec<String> = Vec::new();
            {
                let mut stmt = tx
                    .prepare("SELECT id FROM sessions")
                    .map_err(|e| format!("prune prepare: {e}"))?;
                let mut rows = stmt.query([]).map_err(|e| format!("prune query: {e}"))?;
                while let Some(row) = rows.next().map_err(|e| format!("prune row: {e}"))? {
                    let id: String = row.get(0).map_err(|e| format!("prune id: {e}"))?;
                    if !present.contains(id.as_str()) {
                        stale.push(id);
                    }
                }
            }
            for id in stale {
                tx.execute(
                    "DELETE FROM messages WHERE session_id = ?1",
                    rusqlite::params![id],
                )
                .map_err(|e| format!("prune messages {id}: {e}"))?;
                tx.execute("DELETE FROM sessions WHERE id = ?1", rusqlite::params![id])
                    .map_err(|e| format!("prune session {id}: {e}"))?;
                written.remove(&format!("s:{id}"));
                n_removed += 1;
            }
            let mut live_messages: std::collections::HashSet<&str> =
                std::collections::HashSet::new();
            for (_, list) in messages {
                for message in list {
                    if let Some(id) = message.get("id").and_then(|v| v.as_str()) {
                        live_messages.insert(id);
                    }
                }
            }
            let mut gone: Vec<String> = Vec::new();
            {
                let mut stmt = tx
                    .prepare("SELECT id FROM messages")
                    .map_err(|e| format!("prune prepare: {e}"))?;
                let mut rows = stmt.query([]).map_err(|e| format!("prune query: {e}"))?;
                while let Some(row) = rows.next().map_err(|e| format!("prune row: {e}"))? {
                    let id: String = row.get(0).map_err(|e| format!("prune id: {e}"))?;
                    if !live_messages.contains(id.as_str()) {
                        gone.push(id);
                    }
                }
            }
            for id in gone {
                tx.execute(
                    "DELETE FROM parts WHERE message_id = ?1",
                    rusqlite::params![id],
                )
                .map_err(|e| format!("prune parts {id}: {e}"))?;
                tx.execute("DELETE FROM messages WHERE id = ?1", rusqlite::params![id])
                    .map_err(|e| format!("prune message {id}: {e}"))?;
                written.remove(&format!("m:{id}"));
                n_removed += 1;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json::o(vec![
            ("ok", J::Bool(true)),
            ("sessions", json::n(n_sessions as f64)),
            ("messages", json::n(n_messages as f64)),
            ("parts", json::n(n_parts as f64)),
            ("removed", json::n(n_removed as f64)),
        ]))
    }

    fn info(&self) -> Result<J, String> {
        let conn = self.pool.get()?;
        let page_count: i64 = conn
            .query_row("PRAGMA page_count", [], |row| row.get(0))
            .unwrap_or(0);
        let page_size: i64 = conn
            .query_row("PRAGMA page_size", [], |row| row.get(0))
            .unwrap_or(0);
        let free: i64 = conn
            .query_row("PRAGMA freelist_count", [], |row| row.get(0))
            .unwrap_or(0);
        let journal: String = conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .unwrap_or_default();
        let tables: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);
        let messages: i64 = conn
            .query_row("SELECT count(*) FROM messages", [], |row| row.get(0))
            .unwrap_or(0);
        let sessions: i64 = conn
            .query_row("SELECT count(*) FROM sessions", [], |row| row.get(0))
            .unwrap_or(0);
        let bytes = std::fs::metadata(&self.file).map(|m| m.len()).unwrap_or(0);
        Ok(json::o(vec![
            ("path", J::Str(self.file.to_string_lossy().into_owned())),
            ("bytes", json::n(bytes as f64)),
            ("tables", json::n(tables as f64)),
            ("sessions", json::n(sessions as f64)),
            ("messages", json::n(messages as f64)),
            ("page_size", json::n(page_size as f64)),
            ("page_count", json::n(page_count as f64)),
            ("freelist", json::n(free as f64)),
            ("journal_mode", J::Str(journal)),
            ("schema_version", json::n(1.0)),
        ]))
    }

    fn schema(&self) -> Result<J, String> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )
            .map_err(|e| e.to_string())?;
        let names: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        let mut tables: Vec<(String, J)> = Vec::new();
        for name in names {
            let mut columns = Vec::new();
            let pragma = format!("PRAGMA table_info({name})");
            let mut info = conn.prepare(&pragma).map_err(|e| e.to_string())?;
            let mut rows = info.query([]).map_err(|e| e.to_string())?;
            while let Some(row) = rows.next().map_err(|e| e.to_string())? {
                let column = row.get::<_, String>(1).unwrap_or_default();
                let kind = row.get::<_, String>(2).unwrap_or_default();
                let notnull = row.get::<_, i64>(3).unwrap_or(0) != 0;
                let pk = row.get::<_, i64>(5).unwrap_or(0) != 0;
                columns.push(json::o(vec![
                    ("name", J::Str(column)),
                    ("type", J::Str(kind)),
                    ("notnull", J::Bool(notnull)),
                    ("pk", J::Bool(pk)),
                ]));
            }
            tables.push((name, J::Arr(columns)));
        }
        Ok(json::obj_owned(tables))
    }

    /// Imports the legacy `state.json` next to the database: sessions, messages and parts.
    fn import(&self) -> Result<J, String> {
        let source = self
            .file
            .parent()
            .map(|dir| dir.join("state.json"))
            .unwrap_or_else(|| PathBuf::from("state.json"));
        let text = std::fs::read_to_string(&source)
            .map_err(|e| format!("read {}: {e}", source.display()))?;
        let doc: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("parse state.json: {e}"))?;
        let mut sessions = 0u64;
        let mut messages = 0u64;
        let mut parts = 0u64;
        let conn = self.pool.get()?;
        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        if let Some(list) = doc.get("sessions").and_then(|v| v.as_array()) {
            for session in list {
                let id = session
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                if id.is_empty() {
                    continue;
                }
                let title = session.get("title").and_then(|v| v.as_str());
                let directory = session.get("directory").and_then(|v| v.as_str());
                let created = session.pointer("/time/created").and_then(|v| v.as_i64());
                let updated = session.pointer("/time/updated").and_then(|v| v.as_i64());
                let archived = session
                    .get("archived")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let parent = session.get("parentID").and_then(|v| v.as_str());
                let meta = session.to_string();
                tx.execute(
                    "INSERT OR REPLACE INTO sessions(id, directory, title, parent_id, created_at, updated_at, archived, meta)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    rusqlite::params![
                        id,
                        directory,
                        title,
                        parent,
                        created,
                        updated,
                        archived as i64,
                        meta
                    ],
                )
                .map_err(|e| format!("session {id}: {e}"))?;
                sessions += 1;
            }
        }
        if let Some(map) = doc.get("messages").and_then(|v| v.as_object()) {
            for (session_id, list) in map {
                let Some(list) = list.as_array() else {
                    continue;
                };
                for (ordinal, message) in list.iter().enumerate() {
                    let id = message
                        .get("id")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    if id.is_empty() {
                        continue;
                    }
                    let role = message.get("type").and_then(|v| v.as_str());
                    let created = message.get("time_created").and_then(|v| v.as_i64());
                    let meta = message.to_string();
                    tx.execute(
                        "INSERT OR REPLACE INTO messages(id, session_id, ordinal, role, created_at, meta)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        rusqlite::params![id, session_id, ordinal as i64, role, created, meta],
                    )
                    .map_err(|e| format!("message {id}: {e}"))?;
                    messages += 1;
                    // Re-import must not duplicate parts: the message row is replaced above, so its
                    // old parts are dropped first.
                    tx.execute(
                        "DELETE FROM parts WHERE message_id = ?1",
                        rusqlite::params![id],
                    )
                    .map_err(|e| format!("parts reset {id}: {e}"))?;
                    if let Some(items) = message.get("parts").and_then(|v| v.as_array()) {
                        for (seq, part) in items.iter().enumerate() {
                            let kind = part.get("type").and_then(|v| v.as_str());
                            let text = part
                                .get("text")
                                .and_then(|v| v.as_str())
                                .map(str::to_string)
                                .unwrap_or_else(|| part.to_string());
                            let call = part.get("callID").and_then(|v| v.as_str());
                            tx.execute(
                                "INSERT INTO parts(message_id, seq, kind, text, tool_call_id)
                                 VALUES (?1, ?2, ?3, ?4, ?5)",
                                rusqlite::params![id, seq as i64, kind, text, call],
                            )
                            .map_err(|e| format!("part {id}/{seq}: {e}"))?;
                            parts += 1;
                        }
                    }
                }
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json::o(vec![
            ("ok", J::Bool(true)),
            ("sessions", json::n(sessions as f64)),
            ("messages", json::n(messages as f64)),
            ("parts", json::n(parts as f64)),
            ("source", J::Str(source.to_string_lossy().into_owned())),
        ]))
    }
}

fn doc_hash(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// Set by `Store::save`; the mirror thread clears it after a pass.
static DIRTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Marks the in-memory store as changed; the background mirror picks it up within `MIRROR_EVERY`.
pub fn mark_dirty() {
    DIRTY.store(true, std::sync::atomic::Ordering::SeqCst);
}

const MIRROR_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// Starts the thread that mirrors the store into SQLite whenever it changed. Called once from
/// `AppState::new`.
pub fn start_mirror(state: std::sync::Arc<crate::AppState>) {
    let _ = std::thread::Builder::new()
        .name("db-mirror".to_string())
        .spawn(move || loop {
            std::thread::sleep(MIRROR_EVERY);
            // A debounced `save_soon` from the agent's hot paths (per-step appends, todo writes)
            // flushes the JSON store here instead of serializing the whole document synchronously
            // between provider calls. `save()` itself re-marks DIRTY, so the mirror below follows.
            if state.store.take_deferred() {
                state.store.save();
            }
            if !DIRTY.swap(false, std::sync::atomic::Ordering::SeqCst) {
                continue;
            }
            let Ok(db) = db() else { continue };
            let (sessions, messages) = state.store.snapshot();
            match db.mirror(&sessions, &messages) {
                Ok(out) => {
                    let n = out.get("messages").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    if n > 0.0 {
                        crate::note!("db mirror: {n} message(s) written");
                    }
                }
                Err(error) => crate::note!("db mirror failed: {error}"),
            }
        });
}

/// Copies the store into SQLite right now (the `/api/db/sync` route).
pub fn sync_now(sessions: &[J], messages: &[(String, Vec<J>)]) -> Result<J, String> {
    DIRTY.store(false, std::sync::atomic::Ordering::SeqCst);
    db()?.mirror(sessions, messages)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn value_to_json(value: ValueRef<'_>) -> J {
    match value {
        ValueRef::Null => J::Null,
        ValueRef::Integer(number) => json::n(number as f64),
        ValueRef::Real(number) => json::n(number),
        ValueRef::Text(text) => J::Str(String::from_utf8_lossy(text).into_owned()),
        ValueRef::Blob(blob) => J::Str(format!("<blob {} bytes>", blob.len())),
    }
}

fn param(value: &J) -> Value {
    match value {
        J::Null => Value::Null,
        J::Bool(flag) => Value::Integer(*flag as i64),
        J::Num(number) if number.fract() == 0.0 && number.abs() < i64::MAX as f64 => {
            Value::Integer(*number as i64)
        }
        J::Num(number) => Value::Real(*number),
        J::Str(text) => Value::Text(text.clone()),
        other => Value::Text(json::to_string(other)),
    }
}

fn params(input: &J) -> Vec<Value> {
    input
        .get("params")
        .and_then(|v| v.as_arr())
        .map(|items| items.iter().map(param).collect())
        .unwrap_or_default()
}

fn sql_of(input: &J) -> Result<String, String> {
    input
        .get("sql")
        .and_then(|v| v.as_str())
        .filter(|sql| !sql.trim().is_empty())
        .map(str::to_string)
        .ok_or_else(|| "body needs a non-empty `sql` string".to_string())
}

fn db() -> Result<&'static Db, String> {
    static DB: OnceLock<Result<Db, String>> = OnceLock::new();
    DB.get_or_init(|| Db::open(path()))
        .as_ref()
        .map_err(Clone::clone)
}

fn ok(status: u16, body: J) -> (u16, J) {
    (status, body)
}

fn error(status: u16, message: &str) -> (u16, J) {
    (
        status,
        json::o(vec![
            ("_tag", J::Str("DbError".to_string())),
            ("message", J::Str(message.to_string())),
        ]),
    )
}

fn handled(result: Result<J, String>) -> (u16, J) {
    match result {
        Ok(body) => ok(200, body),
        Err(message) => error(400, &message),
    }
}

/// The `/api/db/*` routes. `None` means "not a db route" and the caller falls through.
pub fn route(method: &str, path: &str, body: &J) -> Option<(u16, J)> {
    match (method, path) {
        ("GET", "/api/db/info") => Some(match db() {
            Ok(db) => handled(db.info()),
            Err(message) => error(500, &message),
        }),
        ("GET", "/api/db/schema") => Some(match db() {
            Ok(db) => handled(db.schema()),
            Err(message) => error(500, &message),
        }),
        ("POST", "/api/db/query") => Some(match (db(), sql_of(body)) {
            (Ok(db), Ok(sql)) => handled(db.json_query(&sql, &params(body))),
            (Err(message), _) => error(500, &message),
            (_, Err(message)) => error(400, &message),
        }),
        ("POST", "/api/db/exec") => Some(match (db(), sql_of(body)) {
            (Ok(db), Ok(sql)) => handled(db.exec(&sql, &params(body))),
            (Err(message), _) => error(500, &message),
            (_, Err(message)) => error(400, &message),
        }),
        ("POST", "/api/db/import") => Some(match db() {
            Ok(db) => handled(db.import()),
            Err(message) => error(500, &message),
        }),
        _ => None,
    }
}

/// Opens (and migrates) the database without serving a request. Used by the boot path and tests.
/// On a first boot the empty database is seeded from the legacy `state.json` beside it, so the store
/// always starts with the history that exists on disk.
pub fn ensure() -> Result<PathBuf, String> {
    let db = db()?;
    let empty = db
        .json_query("SELECT count(*) FROM sessions", &[])
        .ok()
        .and_then(|out| {
            out.get("rows")
                .and_then(|v| v.as_arr())
                .and_then(|rows| rows.first().cloned())
                .and_then(|row| row.as_arr().and_then(|cells| cells.first().cloned()))
                .and_then(|cell| cell.as_f64())
        })
        .unwrap_or(0.0)
        == 0.0;
    if empty {
        match db.import() {
            Ok(out) => crate::note!(
                "database seeded from state.json: {} sessions, {} messages",
                out.get("sessions").and_then(|v| v.as_f64()).unwrap_or(0.0),
                out.get("messages").and_then(|v| v.as_f64()).unwrap_or(0.0)
            ),
            Err(error) => crate::note!("database seed skipped: {error}"),
        }
    }
    Ok(db.file.clone())
}

#[allow(dead_code)]
fn is_file(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mcode-db-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir.join("mcode.db")
    }

    #[test]
    fn opens_migrates_and_round_trips() {
        let file = temp_db("roundtrip");
        let db = Db::open(file.clone()).expect("open");
        db.exec(
            "INSERT INTO sessions(id, directory, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            &[
                Value::Text("ses_test".into()),
                Value::Text("/tmp".into()),
                Value::Text("hello".into()),
                Value::Integer(1),
                Value::Integer(2),
            ],
        )
        .expect("insert");
        let out = db
            .json_query(
                "SELECT id, title FROM sessions WHERE id = ?1",
                &[Value::Text("ses_test".into())],
            )
            .expect("query");
        assert_eq!(
            out.get("rows").and_then(|v| v.as_arr()).map(|r| r.len()),
            Some(1)
        );
        let row = &out.get("rows").unwrap().as_arr().unwrap()[0];
        assert_eq!(row.as_arr().unwrap()[0].as_str(), Some("ses_test"));
        let info = db.info().expect("info");
        assert_eq!(
            info.get("journal_mode").and_then(|v| v.as_str()),
            Some("wal")
        );
        let schema = db.schema().expect("schema");
        assert!(
            schema.get("messages").is_some(),
            "messages missing from schema"
        );
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn imports_legacy_state_json() {
        let file = temp_db("import");
        let dir = file.parent().unwrap().to_path_buf();
        std::fs::write(
            dir.join("state.json"),
            r#"{"sessions":[{"id":"ses_a","title":"t","directory":"/tmp","time":{"created":1,"updated":2},"archived":false}],
                "messages":{"ses_a":[{"id":"msg_1","type":"user","time_created":3,"parts":[{"type":"text","text":"hi"}]}]}}"#,
        )
        .expect("write state");
        let db = Db::open(file.clone()).expect("open");
        let out = db.import().expect("import");
        assert_eq!(out.get("sessions").and_then(|v| v.as_f64()), Some(1.0));
        assert_eq!(out.get("messages").and_then(|v| v.as_f64()), Some(1.0));
        assert_eq!(out.get("parts").and_then(|v| v.as_f64()), Some(1.0));
        let row = db
            .json_query("SELECT text FROM parts WHERE message_id='msg_1'", &[])
            .expect("query");
        let text = &row.get("rows").unwrap().as_arr().unwrap()[0]
            .as_arr()
            .unwrap()[0];
        assert_eq!(text.as_str(), Some("hi"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mirror_writes_only_changed_documents() {
        let file = temp_db("mirror");
        let db = Db::open(file.clone()).expect("open");
        let session = json::parse(
            r#"{"id":"ses_m","title":"t","directory":"/tmp","time":{"created":1,"updated":2},"archived":false}"#,
        )
        .unwrap();
        let message = json::parse(
            r#"{"id":"msg_m","type":"user","time_created":3,"parts":[{"type":"text","text":"hi"}]}"#,
        )
        .unwrap();
        let first = db
            .mirror(
                std::slice::from_ref(&session),
                &[("ses_m".to_string(), vec![message.clone()])],
            )
            .expect("first mirror");
        assert_eq!(first.get("sessions").and_then(|v| v.as_f64()), Some(1.0));
        assert_eq!(first.get("messages").and_then(|v| v.as_f64()), Some(1.0));
        assert_eq!(first.get("parts").and_then(|v| v.as_f64()), Some(1.0));
        let second = db
            .mirror(
                std::slice::from_ref(&session),
                &[("ses_m".to_string(), vec![message.clone()])],
            )
            .expect("second mirror");
        assert_eq!(second.get("messages").and_then(|v| v.as_f64()), Some(0.0));
        // a new part rewrites the message, and the parts table still holds exactly one row
        let grown = json::parse(
            r#"{"id":"msg_m","type":"user","time_created":3,"parts":[{"type":"text","text":"hi"},{"type":"text","text":"more"}]}"#,
        )
        .unwrap();
        db.mirror(
            std::slice::from_ref(&session),
            &[("ses_m".to_string(), vec![grown])],
        )
        .expect("third mirror");
        let rows = db
            .json_query("SELECT count(*) FROM parts WHERE message_id='msg_m'", &[])
            .expect("count parts");
        let count = &rows.get("rows").unwrap().as_arr().unwrap()[0]
            .as_arr()
            .unwrap()[0];
        assert_eq!(count.as_f64(), Some(2.0));
        // deleting the message from the store removes it (and its parts) from SQLite
        let pruned = db
            .mirror(
                std::slice::from_ref(&session),
                &[("ses_m".to_string(), Vec::new())],
            )
            .expect("prune mirror");
        assert_eq!(pruned.get("removed").and_then(|v| v.as_f64()), Some(1.0));
        let rows = db
            .json_query("SELECT count(*) FROM messages WHERE id='msg_m'", &[])
            .expect("count messages");
        let count = &rows.get("rows").unwrap().as_arr().unwrap()[0]
            .as_arr()
            .unwrap()[0];
        assert_eq!(count.as_f64(), Some(0.0));
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn routes_answer_and_reject_bad_sql() {
        let file = temp_db("routes");
        let db = Db::open(file.clone()).expect("open");
        drop(db);
        std::env::set_var("MCODE_DB", &file);
        let (status, body) = route("GET", "/api/db/info", &J::Null).expect("info route");
        assert_eq!(status, 200, "info failed: {body:?}");
        let (status, _) = route("POST", "/api/db/query", &J::Null).expect("query route");
        assert_eq!(status, 400);
        let request = json::parse(r#"{"sql":"SELECT 1 AS one"}"#).unwrap();
        let (status, body) = route("POST", "/api/db/query", &request).expect("query route");
        assert_eq!(status, 200, "query failed: {body:?}");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }
}

#[cfg(test)]
mod pool_tests {
    use super::*;

    fn temp_db(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mcode-pool-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir.join("mcode.db")
    }

    /// Two handlers hold a connection at the same time: before the pool, the second one waited on the first.
    #[test]
    fn two_connections_are_live_at_once() {
        let db = Db::open(temp_db("both")).expect("open");
        let a = db.pool.get().expect("a");
        let b = db.pool.get().expect("b");
        let one: i64 = a
            .query_row("SELECT 1", [], |row| row.get(0))
            .expect("a works");
        let two: i64 = b
            .query_row("SELECT 2", [], |row| row.get(0))
            .expect("b works");
        assert_eq!((one, two), (1, 2));
        assert_ne!(
            a.query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
                .expect("pragma"),
            0,
            "a pooled connection keeps the busy timeout"
        );
    }

    /// Readers and one writer run beside each other: WAL plus a per-connection handle, not one shared lock.
    #[test]
    fn readers_run_during_a_write() {
        let db = std::sync::Arc::new(Db::open(temp_db("readers")).expect("open"));
        let writer = {
            let db = db.clone();
            std::thread::spawn(move || {
                for i in 0..50 {
                    db.exec(
                        "INSERT OR REPLACE INTO sessions(id, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
                        &[
                            Value::Text(format!("ses_{i}")),
                            Value::Text("row".into()),
                            Value::Integer(i),
                            Value::Integer(i),
                        ],
                    )
                    .expect("insert");
                }
            })
        };
        let readers: Vec<_> = (0..3)
            .map(|_| {
                let db = db.clone();
                std::thread::spawn(move || {
                    for _ in 0..50 {
                        db.json_query("SELECT count(*) FROM sessions", &[])
                            .expect("count");
                    }
                })
            })
            .collect();
        writer.join().expect("writer");
        for reader in readers {
            reader.join().expect("reader");
        }
        let out = db
            .json_query("SELECT count(*) FROM sessions", &[])
            .expect("rows");
        assert!(out.get("rows").and_then(|r| r.as_arr()).is_some());
    }

    /// The pool hands connections back on drop and does not open past its cap.
    #[test]
    fn the_pool_reuses_and_caps() {
        let db = Db::open(temp_db("cap")).expect("open");
        {
            // Exactly the cap: one more would block, which is the point of the cap.
            let held: Vec<_> = (0..POOL_MAX).map(|_| db.pool.get().expect("get")).collect();
            assert_eq!(db.pool.open.load(Ordering::Relaxed), POOL_MAX);
            assert!(db.pool.idle.lock().expect("idle").is_empty());
        }
        assert_eq!(db.pool.idle.lock().expect("idle").len(), POOL_MAX);
        let again = db.pool.get().expect("again");
        drop(again);
        assert_eq!(
            db.pool.open.load(Ordering::Relaxed),
            POOL_MAX,
            "no connection was opened for a reuse"
        );
    }
}
