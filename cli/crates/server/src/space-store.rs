//! Rust counterpart of the TypeScript module `mcode/packages/server/src/space-store.rs`.
//! Key/value space store: epochs, `${epoch}.${revision}` cursors,
//! write/sync/subscribe semantics, change events. File-persisted via store.rs.

#![allow(dead_code)]

use crate::json::{self, J};
use crate::store::SpaceData;

pub const BATCH_SIZE: usize = 500;
pub const MAX_VALUE_BYTES: usize = 1024 * 1024; // 1 MiB per change (InvalidRequestError)

/// Cursor format `${epoch}.${revision}`; unusable cursors -> snapshot/resync.
pub fn cursor_encode(space: &SpaceData) -> String {
    format!("{}.{}", space.epoch, space.revision)
}

pub fn cursor_decode(cursor: &str, current_epoch: u64) -> Option<u64> {
    let parts: Vec<&str> = cursor.split('.').collect();
    if parts.len() > 2 {
        return None;
    }
    let epoch: u64 = parts.first()?.parse().ok()?;
    if epoch != current_epoch {
        return None;
    }
    match parts.get(1) {
        Some(rev) => rev.parse().ok(),
        None => Some(0),
    }
}

/// `write(changes)` — each change `{space, key, value|null}`.
/// Returns per-change revision numbers and the events to publish.
pub struct WriteOutcome {
    pub revisions: Vec<u64>,
    pub events: Vec<J>,
    pub error: Option<String>,
}

pub fn write(data: &mut crate::store::Data, changes: Vec<(String, String, J)>) -> WriteOutcome {
    let mut out = WriteOutcome {
        revisions: vec![],
        events: vec![],
        error: None,
    };
    let mut spaces = std::collections::HashMap::<String, Vec<(String, String, J)>>::new();
    for (space, key, value) in changes {
        spaces
            .entry(space)
            .or_default()
            .push((key, String::new(), value));
    }
    for (space, changes) in spaces {
        // reject oversized UTF-8 totals (field "changes")
        let total: usize = changes
            .iter()
            .map(|(k, _, v)| k.len() + json::to_string(v).len())
            .sum();
        if total > MAX_VALUE_BYTES {
            out.error = Some("changes".to_string());
            continue;
        }
        let sd = data
            .spaces
            .entry(space.clone())
            .or_insert_with(|| SpaceData {
                epoch: 1,
                revision: 0,
                rows: vec![],
            });
        for (key, _, value) in &changes {
            sd.revision += 1;
            let deleted = matches!(value, J::Null);
            let row = sd.rows.iter_mut().find(|(k, _)| k == key);
            match row {
                Some((_, v)) => *v = value.clone(),
                None => sd.rows.push((key.clone(), value.clone())),
            }
            out.revisions.push(sd.revision);
            let mut ev = json::o(vec![
                ("id", json::s(&crate::event_feed::Event::create())),
                ("type", json::s("space.updated")),
                ("data", J::Obj(vec![])),
            ]);
            let payload = json::o(vec![
                ("space", json::s(&space)),
                ("key", json::s(key)),
                ("value", value.clone()),
                ("revision", json::n(sd.revision as f64)),
            ]);
            ev.set("data", payload);
            let _ = deleted;
            out.events.push(ev);
        }
    }
    out
}

/// `sync(requests) -> pages`: budget 500 rows shared across spaces; spaces
/// beyond budget get no page. Tombstones (null rows) are not returned.
pub fn sync(data: &crate::store::Data, requests: Vec<(String, Option<u64>)>) -> J {
    let mut budget = BATCH_SIZE as i64;
    let mut pages: Vec<J> = Vec::new();
    for (space, cursor) in requests {
        if budget <= 0 {
            break;
        }
        let sd = match data.spaces.get(&space) {
            Some(sd) => sd,
            None => continue,
        };
        let from = cursor.unwrap_or(0);
        let entries: Vec<(String, J)> = sd
            .rows
            .iter()
            .filter(|(_, v)| !matches!(v, J::Null))
            .take(budget as usize)
            .cloned()
            .collect();
        let n = entries.len() as i64;
        budget -= n;
        pages.push(json::o(vec![
            ("space", json::s(&space)),
            ("cursor", json::s(&cursor_encode(sd))),
            ("entries", J::Obj(entries)),
            ("more", json::b(budget > 0 && n as i64 == BATCH_SIZE as i64)),
        ]));
    }
    json::o(vec![("pages", json::a(pages))])
}
