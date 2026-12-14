//! Resolves client directories from the XDG environment.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use mcode_util::path::Flavor;

/// The application directory name under each XDG root.
pub const APP: &str = "mcode";

/// The global paths of the TypeScript `Global.Service`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    pub home: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
    pub config: PathBuf,
    pub state: PathBuf,
    pub tmp: PathBuf,
    pub bin: PathBuf,
    pub log: PathBuf,
    pub repos: PathBuf,
}

impl Paths {
    /// Paths from the process environment.
    pub fn from_env() -> io::Result<Self> {
        Self::from_vars(|name| std::env::var_os(name))
    }

    /// Empty XDG values are unset. `MCODE_CONFIG_DIR` replaces only config; locks and registration stay in state.
    /// Roots are joined and normalized as `path.join` does, because the lock of a file is keyed by its path text.
    pub fn from_vars(var: impl Fn(&str) -> Option<OsString>) -> io::Result<Self> {
        let set = |name: &str| {
            var(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let home = home_dir(Flavor::NATIVE, &var).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "cannot find the home directory: HOME is not set",
            )
        })?;
        let root = |name: &str, fallback: &[&str]| {
            join(
                &set(name).unwrap_or_else(|| {
                    fallback
                        .iter()
                        .fold(home.clone(), |path, part| path.join(part))
                }),
                APP,
            )
        };
        let data = root("XDG_DATA_HOME", &[".local", "share"]);
        let cache = root("XDG_CACHE_HOME", &[".cache"]);
        let state = root("XDG_STATE_HOME", &[".local", "state"]);
        let config =
            set("MCODE_CONFIG_DIR").unwrap_or_else(|| root("XDG_CONFIG_HOME", &[".config"]));
        Ok(Self {
            // `MCODE_TEST_HOME` overrides only the home directory.
            home: var("MCODE_TEST_HOME").map(PathBuf::from).unwrap_or(home),
            bin: cache.join("bin"),
            log: data.join("log"),
            repos: data.join("repos"),
            tmp: join(&tmpdir(Flavor::NATIVE, &var), APP),
            data,
            cache,
            config,
            state,
        })
    }

    pub fn locks(&self) -> PathBuf {
        self.state.join("locks")
    }
}

/// `path.join(base, part)`. A path that is not Unicode is only joined, rather than becoming another directory.
pub(crate) fn join(base: &Path, part: &str) -> PathBuf {
    match base.to_str() {
        Some(text) => PathBuf::from(Flavor::NATIVE.join(&[text, part])),
        None => base.join(part),
    }
}

/// The user's home directory, `os.homedir()`: `USERPROFILE`, then `HOME` on Windows, the reverse elsewhere. Empty
/// values count as unset. Empty when neither is set.
pub fn home() -> String {
    home_dir(Flavor::NATIVE, &|name| std::env::var_os(name))
        .map(|home| home.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The system's temporary directory, Node's `os.tmpdir()`.
pub fn temp() -> PathBuf {
    tmpdir(Flavor::NATIVE, &|name| std::env::var_os(name))
}

// Git Bash and MSYS set `HOME` on Windows, sometimes to another directory; libuv reads `USERPROFILE` first there.
fn home_dir(flavor: Flavor, var: &impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let order = match flavor {
        Flavor::Posix => ["HOME", "USERPROFILE"],
        Flavor::Windows => ["USERPROFILE", "HOME"],
    };
    order
        .iter()
        .find_map(|name| var(name).filter(|value| !value.is_empty()))
        .map(PathBuf::from)
}

// Node's `os.tmpdir()`. POSIX: TMPDIR, TMP, TEMP, else /tmp, without a trailing slash. Windows: TEMP, TMP, else
// `%SystemRoot%\temp` or `%windir%\temp`, without one trailing `\` unless the path is a drive root.
fn tmpdir(flavor: Flavor, var: &impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let set = |name: &&str| {
        var(name)
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string_lossy().into_owned())
    };
    if flavor == Flavor::Windows {
        let value = ["TEMP", "TMP"].iter().find_map(set).unwrap_or_else(|| {
            // Node appends to `undefined` when both are unset; Windows always sets `SystemRoot`.
            let system = ["SystemRoot", "windir"]
                .iter()
                .find_map(set)
                .unwrap_or_else(|| "C:\\Windows".to_owned());
            format!("{system}\\temp")
        });
        let trim = value.len() > 1 && value.ends_with('\\') && !value.ends_with(":\\");
        return PathBuf::from(if trim {
            &value[..value.len() - 1]
        } else {
            &value
        });
    }
    let value = ["TMPDIR", "TMP", "TEMP"]
        .iter()
        .find_map(|name| var(name).filter(|value| !value.is_empty()))
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/tmp".to_string());
    let trimmed = value.trim_end_matches('/');
    PathBuf::from(if trimmed.is_empty() { "/" } else { trimmed })
}

/// Changes the process working directory to `root` and returns the resolved working directory.
/// The error says "Failed to change directory to <root>", the TypeScript message.
pub fn enter(root: &Path) -> io::Result<PathBuf> {
    std::env::set_current_dir(root)
        .and_then(|()| current_dir())
        .map_err(|err| {
            io::Error::new(
                err.kind(),
                format!("Failed to change directory to {}", root.display()),
            )
        })
}

/// The process working directory as Unix's `getcwd` gives it: the real path. Windows keeps the spelling it was entered
/// by (another letter case, a `\\?\` prefix; an 8.3 name it expands), which made one directory several locations,
/// each with its own sessions and plugin approvals (win11-runs D3). So the working directory becomes its canonical path
/// without the verbatim prefix, which names it as the file system does; one that cannot become that stays as it is.
pub fn current_dir() -> io::Result<PathBuf> {
    let dir = std::env::current_dir()?;
    let real = std::fs::canonicalize(&dir).ok().and_then(|real| {
        real.to_str()
            .map(|text| PathBuf::from(mcode_util::path::strip_verbatim(text).into_owned()))
    });
    match real.filter(|real| *real == dir || std::env::set_current_dir(real).is_ok()) {
        Some(real) => Ok(real),
        None => Ok(dir),
    }
}
