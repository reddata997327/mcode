//! Changes to `<state>/session.json` reread the file under its lock so concurrent pins and unrelated fields survive.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::lock;
use crate::storage::write_json_atomic;

pub fn file(state: &Path) -> PathBuf {
    state.join("session.json")
}

/// The pinned session IDs, oldest pin first; none when the file is missing or broken.
pub fn load(state: &Path) -> Vec<String> {
    pinned(&read(&file(state)))
}

/// Adds `id` at the end, or with `pinned: false` removes it, and returns the list written.
pub fn set(state: &Path, id: &str, pinned: bool) -> Result<Vec<String>, lock::Error> {
    let file = file(state);
    lock::with_lock(
        &state.join("locks"),
        &file.to_string_lossy(),
        &lock::Options::default(),
        || {
            let mut document = read(&file);
            let mut list = self::pinned(&document);
            let present = list.iter().any(|pin| pin == id);
            if present == pinned {
                return Ok(list);
            }
            if pinned {
                list.push(id.to_owned());
            } else {
                list.retain(|pin| pin != id);
            }
            document.insert(
                "pinned".into(),
                Value::Array(list.iter().cloned().map(Value::String).collect()),
            );
            write_json_atomic(&file, &Value::Object(document))?;
            Ok(list)
        },
    )?
    .map_err(lock::Error::Io)
}

fn read(file: &Path) -> Map<String, Value> {
    crate::read_lossy(file)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| match value {
            Value::Object(map) => Some(map),
            _ => None,
        })
        .unwrap_or_default()
}

fn pinned(document: &Map<String, Value>) -> Vec<String> {
    document
        .get("pinned")
        .and_then(Value::as_array)
        .map(|pinned| {
            pinned
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
