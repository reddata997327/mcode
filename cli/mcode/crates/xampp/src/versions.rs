//! Version metadata store — parity with `src/versions.tcl`
//! (`versions::get`, `revisions::get`) including the
//! `BITNAMI_VERSIONS_INI_FILE` / `BITNAMI_REVISIONS_INI_FILE` env overrides
//! and the original error messages.

use crate::ini::Ini;
use crate::{CoreError, CoreResult};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct VersionStore {
    pub versions: Ini,
    pub revisions: Ini,
    pub versions_file: PathBuf,
    pub revisions_file: PathBuf,
}

/// Locate the root of the (ported) build system: the directory that contains
/// `metadata/versions/versions.ini`.
///
/// Resolution order:
///   1. `BITNAMI_ROOT` env var
///   2. the installed data directory (`~/.local/share/mcode/xampp`, `~/.mcode/xampp`),
///      where the mcode install script copies `metadata/`, so an installed binary works
///      from any directory without an env var
///   3. current directory and its ancestors
///   4. the executable's directory and its ancestors
pub fn find_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("BITNAMI_ROOT") {
        let p = PathBuf::from(root);
        if p.join("metadata/versions/versions.ini").is_file() {
            return Some(p);
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        for relative in [".local/share/mcode/xampp", ".mcode/xampp"] {
            let p = PathBuf::from(&home).join(relative);
            if p.join("metadata/versions/versions.ini").is_file() {
                return Some(p);
            }
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.to_path_buf());
        }
    }
    for start in candidates {
        let mut dir: Option<&Path> = Some(start.as_path());
        while let Some(d) = dir {
            if d.join("metadata/versions/versions.ini").is_file() {
                return Some(d.to_path_buf());
            }
            dir = d.parent();
        }
    }
    None
}

impl VersionStore {
    pub fn load(root: &Path) -> CoreResult<VersionStore> {
        let versions_file = std::env::var_os("BITNAMI_VERSIONS_INI_FILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("metadata/versions/versions.ini"));
        let revisions_file = std::env::var_os("BITNAMI_REVISIONS_INI_FILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("metadata/versions/revisions.ini"));
        if !versions_file.is_file() {
            return crate::fatal(format!("{} does not exist", versions_file.display()));
        }
        let versions = Ini::from_file(&versions_file)?;
        let revisions = Ini::from_file(&revisions_file).unwrap_or_default();
        Ok(VersionStore {
            versions,
            revisions,
            versions_file,
            revisions_file,
        })
    }

    /// `versions::get $component $id` — errors keep the original wording.
    pub fn get(&self, component: &str, id: &str) -> CoreResult<String> {
        if component.is_empty() {
            return crate::fatal("Provide a component to get the version from");
        }
        if id.is_empty() {
            return crate::fatal("Provide an id to get the version from");
        }
        let value = self.versions.get(component, id, "undefined");
        if value == "undefined" {
            return Err(CoreError::Fatal(format!(
                "Unknown component '{}' or id '{}'",
                component, id
            )));
        }
        Ok(value)
    }

    /// `revisions::get $component $id`
    pub fn revision(&self, component: &str, id: &str) -> CoreResult<String> {
        if component.is_empty() {
            return crate::fatal("Provide a component to get the revision from");
        }
        let value = self.revisions.get(component, id, "undefined");
        if value == "undefined" {
            return Err(CoreError::Fatal(format!(
                "Unknown component '{}' or id '{}'",
                component, id
            )));
        }
        Ok(value)
    }

    /// `::xampp::php::getXAMPPVersion $id` (src/xampp-components.tcl)
    pub fn php_version(&self, id: &str) -> CoreResult<String> {
        self.get("PHP", id)
    }

    /// `::xampp::php::getXAMPPRevision $id` — section `xamppstack` in
    /// revisions.ini.
    pub fn php_revision(&self, id: &str) -> CoreResult<String> {
        self.revision("xamppstack", id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> VersionStore {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        VersionStore::load(&root).unwrap()
    }

    #[test]
    fn php_versions_match_versions_ini() {
        let s = store();
        assert_eq!(s.php_version("82").unwrap(), "8.2.36");
        assert_eq!(s.php_version("85").unwrap(), "8.5.13");
        assert_eq!(s.php_version("86").unwrap(), "8.6.0");
        assert_eq!(s.get("Apache", "stable").unwrap(), "2.4.71");
        assert_eq!(s.get("MariaDB", "10").unwrap(), "10.11.19");
        assert_eq!(s.get("Perl", "stable").unwrap(), "5.44.0");
        assert_eq!(s.get("OpenSSL", "stable").unwrap(), "3.6.5");
        assert_eq!(s.get("ICU4C", "stable").unwrap(), "79.1");
        assert_eq!(s.get("Curl", "stable").unwrap(), "8.17.0");
        assert_eq!(s.get("PostgreSQL", "14").unwrap(), "14.24");
    }

    #[test]
    fn xampp_revisions_match_revisions_ini() {
        let s = store();
        for id in ["82", "83", "84", "85", "86"] {
            assert_eq!(s.php_revision(id).unwrap(), "1");
        }
        assert!(s.php_revision("80").is_err());
    }

    #[test]
    fn unknown_component_error_message_is_preserved() {
        let s = store();
        let err = s.get("NoSuch", "stable").unwrap_err().to_string();
        assert_eq!(err, "Unknown component 'NoSuch' or id 'stable'");
    }
}
