//! Finds `themes/*.json` in configuration directories.

use std::io;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde_json::Value;

/// Searches the config directory, then `.mcode` directories from root to working directory, once per directory.
pub fn config_directories(config: &Path, cwd: &Path) -> Vec<PathBuf> {
    let mut ancestors: Vec<&Path> = cwd.ancestors().collect();
    ancestors.reverse();
    let mut result = vec![config.to_path_buf()];
    for directory in ancestors
        .into_iter()
        .map(|directory| directory.join(".mcode"))
    {
        if !result.contains(&directory) {
            result.push(directory);
        }
    }
    result
}

/// Reads every `themes/*.json` under `directories`, in order and sorted by path within a directory. A later file
/// with the same name replaces an earlier one but keeps its place. A missing `themes` directory is skipped; any other
/// read or JSON error fails the whole discovery, as in TypeScript. Blocking: run it off the UI thread.
pub fn discover(directories: &[PathBuf]) -> io::Result<IndexMap<String, Value>> {
    let mut result = IndexMap::new();
    for directory in directories {
        let entries = match std::fs::read_dir(directory.join("themes")) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let mut files = Vec::new();
        for entry in entries {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if (kind.is_file() || kind.is_symlink())
                && path
                    .extension()
                    .is_some_and(|extension| extension == "json")
            {
                files.push(path);
            }
        }
        files.sort();
        for file in files {
            let value =
                serde_json::from_str(&std::fs::read_to_string(&file)?).map_err(|error| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{}: {error}", file.display()),
                    )
                })?;
            let name = file
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default();
            result.insert(name, value);
        }
    }
    Ok(result)
}
