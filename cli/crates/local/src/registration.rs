//! Reads service registrations and migrates legacy filenames. The registration contains a private password and must
//! have mode 0600.

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::channel;
use crate::paths::Paths;

/// The registration (`Service.Info`). Unknown fields are ignored, as the TypeScript decoder does.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Registration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub url: String,
    pub pid: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

// Keeps the password out of logs.
impl fmt::Debug for Registration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Registration")
            .field("id", &self.id)
            .field("version", &self.version)
            .field("url", &self.url)
            .field("pid", &self.pid)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl Registration {
    /// Parses registration text; `None` when it does not match the schema: `url` a string, `pid` a
    /// positive integer (`3.0` counts, as in JavaScript), and the optional fields absent or strings
    /// (`null` fails, as with `Schema.optional`).
    pub fn parse(text: &str) -> Option<Self> {
        let value: serde_json::Map<String, serde_json::Value> = serde_json::from_str(text).ok()?;
        let optional = |key: &str| match value.get(key) {
            None => Some(None),
            Some(serde_json::Value::String(text)) => Some(Some(text.clone())),
            Some(_) => None,
        };
        let pid = value
            .get("pid")?
            .as_f64()
            .filter(|pid| pid.fract() == 0.0 && *pid > 0.0 && *pid <= f64::from(u32::MAX))?;
        Some(Self {
            id: optional("id")?,
            version: optional("version")?,
            url: value.get("url")?.as_str()?.to_string(),
            pid: pid as u32,
            password: optional("password")?,
        })
    }

    /// Compares service identity without comparing passwords.
    pub fn same(&self, other: &Self) -> bool {
        self.id == other.id
            && self.version == other.version
            && self.url == other.url
            && self.pid == other.pid
    }
}

/// Reads a registration file. A missing or corrupt file is `None`: clients treat both as "no
/// service", and a registering server evicts itself.
pub fn read(file: &Path) -> Option<Registration> {
    Registration::parse(&crate::read_text(file).ok()?)
}

/// The registration file for a channel and the legacy files migrated into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    pub file: PathBuf,
    pub legacy: Vec<PathBuf>,
}

impl Files {
    pub fn new(paths: &Paths, channel: &str) -> Self {
        let name = channel::filename(channel);
        let mut legacy: Vec<PathBuf> = channel::legacy_filename(channel)
            .map(|legacy| paths.state.join(legacy))
            .into_iter()
            .collect();
        // A preview channel once shared `service.json`.
        if name != "service.json" && channel != "local" {
            legacy.push(paths.state.join("service.json"));
        }
        Self {
            file: paths.state.join(name),
            legacy,
        }
    }

    /// Copies each legacy registration whose version belongs to the channel into [`Files::file`],
    /// unless the file exists. The TypeScript CLI does this before every service operation.
    pub fn migrate(&self, channel: &str, installed_version: &str) {
        for legacy in &self.legacy {
            let Ok(text) = crate::read_text(legacy) else {
                continue;
            };
            let Some(info) = Registration::parse(&text) else {
                continue;
            };
            if !channel::version_belongs_to_channel(
                info.version.as_deref(),
                channel,
                installed_version,
            ) {
                continue;
            }
            let _ = write_new_private(&self.file, &text);
        }
    }

    /// Reads [`Files::file`].
    pub fn read(&self) -> Option<Registration> {
        read(&self.file)
    }
}

/// Writes `text` to a file that must not exist yet, mode 0600 (`{ flag: "wx", mode: 0o600 }`).
pub(crate) fn write_new_private(file: &Path, text: &str) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(file)?.write_all(text.as_bytes())
}
