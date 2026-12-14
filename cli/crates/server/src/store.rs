// Platform module (infrastructure, not a packages/server counterpart):
// the `Database.node` / `KV.node` stand-in. One mutex-guarded document store
// persisted as JSON files under the state directory. std-only.
#![allow(dead_code)]

use crate::json::{self, J};
use std::collections::HashMap;
use std::sync::Mutex;

pub struct Store {
    pub dir: std::path::PathBuf,
    pub data: Mutex<Data>,
    /// Serializes writers of `state.json` so two saves cannot interleave tmp files or let an older
    /// snapshot rename over a newer one. Readers of `data` never take this lock.
    write_lock: Mutex<()>,
    /// Set by `save_soon`; the mirror thread flushes the JSON store on its next tick.
    deferred: std::sync::atomic::AtomicBool,
}

pub struct Data {
    /// sessionID -> Session.Info document
    pub sessions: Vec<J>,
    /// sessionID -> ordered messages (append order = creation order)
    pub messages: HashMap<String, Vec<J>>,
    /// sessionID -> forms (Form.Info docs with state field)
    pub forms: HashMap<String, Vec<J>>,
    /// blobID -> {name, mime, size, created, metadata, sessionID?}
    pub blobs: Vec<J>,
    /// artifactID -> Artifact.Info
    pub artifacts: Vec<J>,
    /// automationID -> Automation.Info
    pub automations: Vec<J>,
    /// config document (merged user config)
    pub config: J,
    /// space name -> {epoch, revision, rows: {key -> value-or-null}}
    pub spaces: HashMap<String, SpaceData>,
    /// fs watch registry: path -> expires (epoch ms)
    pub watches: HashMap<String, f64>,
    /// per-session model override {sessionID -> {providerID, modelID}}
    pub session_models: HashMap<String, J>,
    /// per-session agent override
    pub session_agents: HashMap<String, String>,
    /// instruction entries: sessionID -> entries
    pub instructions: HashMap<String, Vec<J>>,
    /// inbox: sessionID -> items {id, delivery, data, time_created}
    pub inbox: HashMap<String, Vec<J>>,
    /// pairing codes: code -> expires (epoch ms)
    pub pairings: HashMap<String, f64>,
    /// session todo lists (`todowrite`): sessionID -> [{content, status}]
    pub todos: HashMap<String, Vec<J>>,
}

#[derive(Debug, Clone, Default)]
pub struct SpaceData {
    pub epoch: u64,
    pub revision: u64,
    /// key -> value (J::Null means tombstone/deleted)
    pub rows: Vec<(String, J)>,
}

impl Default for Data {
    fn default() -> Self {
        Data {
            sessions: Vec::new(),
            messages: HashMap::new(),
            forms: HashMap::new(),
            blobs: Vec::new(),
            artifacts: Vec::new(),
            automations: Vec::new(),
            config: J::Obj(vec![]),
            spaces: HashMap::new(),
            watches: HashMap::new(),
            session_models: HashMap::new(),
            session_agents: HashMap::new(),
            instructions: HashMap::new(),
            inbox: HashMap::new(),
            pairings: HashMap::new(),
            todos: HashMap::new(),
        }
    }
}

impl Store {
    /// State directory resolution: `MCODE_SERVER_MINI_HOME`, else
    /// `$HOME/.mcode-server-mini`, else `./.mcode-server-mini`.
    /// `MCODE_SERVER_HOME`, else the older `MCODE_SERVER_MINI_HOME`, else an existing `~/.mcode-server-mini`
    /// (so earlier data stays where it is), else `$XDG_DATA_HOME/mcode/server` (`~/.local/share/mcode/server`).
    pub fn resolve_dir() -> std::path::PathBuf {
        for name in ["MCODE_SERVER_HOME", "MCODE_SERVER_MINI_HOME"] {
            if let Ok(d) = std::env::var(name) {
                if !d.is_empty() {
                    return std::path::PathBuf::from(d);
                }
            }
        }
        let set = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        let home = set("HOME")
            .or_else(|| set("USERPROFILE"))
            .unwrap_or_else(|| ".".into());
        let legacy = std::path::PathBuf::from(&home).join(".mcode-server-mini");
        if legacy.is_dir() {
            return legacy;
        }
        let data = set("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(&home).join(".local").join("share"));
        data.join("mcode").join("server")
    }

    pub fn open(dir: std::path::PathBuf) -> Store {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::create_dir_all(dir.join("blobs"));
        let mut data = Data::default();
        // load persisted documents
        if let Ok(txt) = std::fs::read_to_string(dir.join("state.json")) {
            if let Ok(v) = json::parse(&txt) {
                if let Some(ss) = v.get("sessions").and_then(|x| x.as_arr()) {
                    data.sessions = ss.to_vec();
                }
                if let Some(J::Obj(pairs)) = v.get("messages") {
                    for (k, val) in pairs {
                        if let Some(arr) = val.as_arr() {
                            data.messages.insert(k.clone(), arr.to_vec());
                        }
                    }
                }
                if let Some(cfg) = v.get("config") {
                    data.config = crate::mcp::migrate_config(cfg.clone());
                }
                if let Some(J::Obj(pairs)) = v.get("spaces") {
                    for (k, val) in pairs {
                        let mut sd = SpaceData::default();
                        sd.epoch = val.get("epoch").and_then(|x| x.as_f64()).unwrap_or(1.0) as u64;
                        sd.revision =
                            val.get("revision").and_then(|x| x.as_f64()).unwrap_or(0.0) as u64;
                        if let Some(J::Obj(rows)) = val.get("rows") {
                            sd.rows = rows.clone();
                        }
                        data.spaces.insert(k.clone(), sd);
                    }
                }
                if let Some(bs) = v.get("blobs").and_then(|x| x.as_arr()) {
                    data.blobs = bs.to_vec();
                }
                if let Some(J::Obj(pairs)) = v.get("todos") {
                    for (k, val) in pairs {
                        if let Some(arr) = val.as_arr() {
                            data.todos.insert(k.clone(), arr.to_vec());
                        }
                    }
                }
            }
        }
        Store {
            dir,
            data: Mutex::new(data),
            write_lock: Mutex::new(()),
            deferred: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Persist the mutable core (sessions, messages, config, spaces, blobs).
    ///
    /// The write lock is taken before the snapshot, so a save can never rename an older document
    /// over a newer one. The `data` lock is held only for the clone; the serialize + write run
    /// outside it, so API readers are never blocked by the disk.
    pub fn save(&self) {
        let _guard = self.write_lock.lock().unwrap();
        let root = self.snapshot_root();
        let tmp = self.dir.join("state.json.tmp");
        if std::fs::write(&tmp, json::to_string(&root)).is_ok() {
            let _ = std::fs::rename(&tmp, self.dir.join("state.json"));
        }
        drop(_guard);
        // the SQLite mirror rewrites only the documents whose hash changed
        crate::db::mark_dirty();
    }

    /// The whole persisted document, cloned under the data lock and nothing else.
    fn snapshot_root(&self) -> J {
        let data = self.data.lock().unwrap();
        let mut root = J::Obj(vec![]);
        root.set("sessions", J::Arr(data.sessions.clone()));
        let mut msgs = Vec::new();
        for (k, v) in &data.messages {
            msgs.push((k.clone(), J::Arr(v.clone())));
        }
        root.set("messages", J::Obj(msgs));
        root.set("config", data.config.clone());
        let mut spaces = Vec::new();
        for (k, sd) in &data.spaces {
            spaces.push((
                k.clone(),
                json::o(vec![
                    ("epoch", json::n(sd.epoch as f64)),
                    ("revision", json::n(sd.revision as f64)),
                    ("rows", J::Obj(sd.rows.clone())),
                ]),
            ));
        }
        root.set("spaces", J::Obj(spaces));
        root.set("blobs", J::Arr(data.blobs.clone()));
        let mut todos = Vec::new();
        for (k, v) in &data.todos {
            todos.push((k.clone(), J::Arr(v.clone())));
        }
        root.set("todos", J::Obj(todos));
        root
    }

    /// Marks the store for a background write instead of serializing the whole document on the
    /// caller's thread. For hot paths that save once per agent step: the clone + serialize of the
    /// full store used to run synchronously between provider calls, so every step paid O(total
    /// transcript) and the UI stalled on long sessions. The mirror thread flushes within
    /// `MIRROR_EVERY`; explicit `save()` calls (config, prompts, inbox) keep their old semantics.
    pub fn save_soon(&self) {
        self.deferred
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// Takes the deferred flag; `true` means the caller should run `save()` now.
    pub fn take_deferred(&self) -> bool {
        self.deferred
            .swap(false, std::sync::atomic::Ordering::SeqCst)
    }

    /// The live sessions and messages, cloned for the SQLite mirror.
    pub fn snapshot(&self) -> (Vec<J>, Vec<(String, Vec<J>)>) {
        let data = self.data.lock().unwrap();
        let messages = data
            .messages
            .iter()
            .map(|(session, list)| (session.clone(), list.clone()))
            .collect();
        (data.sessions.clone(), messages)
    }

    pub fn blob_path(&self, blob_id: &str) -> std::path::PathBuf {
        self.dir.join("blobs").join(blob_id)
    }
}
