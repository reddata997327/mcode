//! Per-channel TUI storage. Reread values under the file lock before atomic replacement so unrelated fields survive.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use mcode_util::busy;
use serde_json::Value;

use crate::jsonc;
use crate::lock;
use crate::watch::{self, Watch};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid storage segment: {0}")]
    Segment(String),
    #[error("Storage values must be objects")]
    NotObject,
    #[error("A stored value of {0} bytes is past {1}")]
    TooLarge(usize, usize),
    #[error(transparent)]
    Lock(#[from] lock::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// The storage of one storage channel (`channels.storage`).
#[derive(Clone, Debug)]
pub struct Storage {
    directory: PathBuf,
    locks: PathBuf,
    lock: lock::Options,
}

impl Storage {
    /// Opens `<state>/<channel>/tui`, creating it as TypeScript does.
    pub fn new(state: &Path, channel: &str) -> Result<Self, Error> {
        let root = state.join(segment(channel)?);
        let directory = root.join("tui");
        fs::create_dir_all(&directory)?;
        Ok(Self {
            directory,
            locks: root.join("locks"),
            lock: lock::Options::default(),
        })
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn file(&self, key: &str) -> Result<PathBuf, Error> {
        Ok(self.directory.join(format!("{}.json", segment(key)?)))
    }

    /// The stored value of `key`, or `initial` when the file is missing, broken, or not an object.
    pub fn load(&self, key: &str, initial: &Value) -> Result<Value, Error> {
        let file = self.file(key)?;
        Ok(read(&file).unwrap_or_else(|| initial.clone()))
    }

    /// Changes `key` under the lock and returns the value written.
    pub fn update(
        &self,
        key: &str,
        initial: &Value,
        change: impl FnOnce(&mut Value),
    ) -> Result<Value, Error> {
        self.update_within(key, initial, usize::MAX, change)
    }

    /// [`Storage::update`] of a value that may be `bytes` long at most as it is written: the bound is checked on the
    /// value the change makes of what the file holds under the lock, so writers that each fit it alone cannot make a
    /// value past it together. Past it nothing is written.
    pub fn update_within(
        &self,
        key: &str,
        initial: &Value,
        bytes: usize,
        change: impl FnOnce(&mut Value),
    ) -> Result<Value, Error> {
        let file = self.file(key)?;
        lock::with_lock(&self.locks, &file.to_string_lossy(), &self.lock, || {
            let mut draft = read(&file).unwrap_or_else(|| initial.clone());
            change(&mut draft);
            if !is_object(&draft) {
                return Err(Error::NotObject);
            }
            let text = jsonc::stringify(&draft);
            if text.len() > bytes {
                return Err(Error::TooLarge(text.len(), bytes));
            }
            write_text_atomic(&file, &text)?;
            Ok(draft)
        })?
    }

    /// Removes `key` under the lock, so it reads as never stored.
    pub fn remove(&self, key: &str) -> Result<(), Error> {
        let file = self.file(key)?;
        lock::with_lock(
            &self.locks,
            &file.to_string_lossy(),
            &self.lock,
            || match fs::remove_file(&file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(Error::Io(error)),
                _ => Ok(()),
            },
        )?
    }

    /// Calls `on_change` after the storage directory changes, debounced by 50 ms; callers reload the
    /// keys they hold.
    pub fn watch(&self, on_change: impl FnMut() + Send + 'static) -> Option<Watch> {
        watch::watch(&self.directory, |_| true, watch::DEBOUNCE, on_change)
    }
}

fn read(file: &Path) -> Option<Value> {
    let value: Value = serde_json::from_str(&crate::read_lossy(file).ok()?).ok()?;
    is_object(&value).then_some(value)
}

// `typeof value === "object" && value !== null`: arrays count.
fn is_object(value: &Value) -> bool {
    value.is_object() || value.is_array()
}

fn segment(value: &str) -> Result<&str, Error> {
    let mut chars = value.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if valid {
        Ok(value)
    } else {
        Err(Error::Segment(value.to_string()))
    }
}

/// `writeJsonAtomic`: compact `JSON.stringify` to `<file>.<pid>.<uuid>.tmp`, synced, then a rename, tried again while
/// Windows reports the file busy (another TUI reloading it). The temporary file is removed when either step fails.
pub fn write_json_atomic(file: &Path, value: &Value) -> io::Result<()> {
    write_text_atomic(file, &jsonc::stringify(value))
}

/// [`write_json_atomic`] for any text.
pub fn write_text_atomic(file: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = PathBuf::from(format!(
        "{}.{}.{}.tmp",
        file.display(),
        std::process::id(),
        crate::id::v4()
    ));
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    busy::replace(file, &temp, &options, text.as_bytes())
}
