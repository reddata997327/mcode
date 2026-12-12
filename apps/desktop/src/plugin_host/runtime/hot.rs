//! Desktop hot-reload wrapper delegating to `mcode_plugin_runtime::hot`.

pub use mcode_plugin_runtime::hot::{Prepared, Watcher, prepare};

use std::path::PathBuf;

/// Watches `dirs` (plugin index, folder) for `.js`, `.jsx`, `.ts`, `.tsx`, `.toml`, `.json`, and `.svg` saves.
pub fn spawn(dirs: Vec<(usize, PathBuf)>, waker: Option<rune::Waker>) -> Option<Watcher> {
    Watcher::spawn(dirs, waker)
}
