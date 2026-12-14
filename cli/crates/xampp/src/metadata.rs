//! Component metadata from `metadata/components/general.ini`
//! (`getMetadataFromRemoteSource` parity). Sections are keyed by the
//! component's unique identifier, lowercased.

use crate::ini::Ini;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct ComponentMetadata {
    pub ohloh_id: String,
    pub name: String,
    pub download_url: String,
    pub licenses: String,
    pub main_license: String,
    pub url: String,
    pub license_url: String,
    pub license_notes: String,
}

#[derive(Debug, Clone)]
pub struct MetadataStore {
    pub ini: Ini,
}

impl MetadataStore {
    pub fn load(root: &Path) -> std::io::Result<MetadataStore> {
        let path = root.join("metadata/components/general.ini");
        Ok(MetadataStore {
            ini: Ini::from_file(&path)?,
        })
    }

    pub fn get(&self, unique_identifier: &str) -> ComponentMetadata {
        let section = unique_identifier.to_lowercase();
        let m = ComponentMetadata {
            ohloh_id: self.ini.get(&section, "ohloh_id", ""),
            name: self.ini.get(&section, "name", ""),
            download_url: self.ini.get(&section, "download_url", ""),
            licenses: self.ini.get(&section, "licenses", ""),
            main_license: self.ini.get(&section, "main_license", ""),
            url: self.ini.get(&section, "url", ""),
            license_url: self.ini.get(&section, "license_url", ""),
            license_notes: self.ini.get(&section, "license_notes", ""),
        };
        m
    }
}
