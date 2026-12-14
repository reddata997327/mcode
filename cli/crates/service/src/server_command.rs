//! Resolves the server binary from `MCODE_SERVER_BIN`, the bundled `mcode-server` beside the client, or
//! `PATH`, in that order.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The program that runs the server binary, with the arguments that come before a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerCommand {
    pub program: OsString,
    pub args: Vec<OsString>,
}

impl ServerCommand {
    /// The variable that names the server binary.
    pub const VAR: &str = "MCODE_SERVER_BIN";

    pub fn from_env() -> Self {
        Self::from_vars(|name| std::env::var_os(name))
    }

    /// `MCODE_SERVER_BIN` (one executable path; an empty value counts as unset), else the native
    /// `mcode-server` installed beside this executable ([`mcode_util::bundle::server_binary`]),
    /// else `mcode-server`, found on `PATH` when it runs. On Windows `mcode-server` is looked up
    /// here through `PATHEXT`, because `Command` finds only `mcode-server.exe`.
    pub fn from_vars(var: impl Fn(&str) -> Option<OsString>) -> Self {
        Self::resolve(var, cfg!(windows), mcode_util::bundle::server_binary())
    }

    /// `from_vars` as it runs on Windows when `windows` is set, so tests on other systems reach the lookup,
    /// with `bundled` as the server binary beside this executable.
    pub fn resolve(
        var: impl Fn(&str) -> Option<OsString>,
        windows: bool,
        bundled: Option<PathBuf>,
    ) -> Self {
        if let Some(program) = var(Self::VAR).filter(|program| !program.is_empty()) {
            return Self::new(program);
        }
        if let Some(bundled) = bundled {
            return Self::new(bundled);
        }
        let found = if windows {
            var("PATH").and_then(|path| {
                search(
                    &path,
                    var("PATHEXT").as_deref(),
                    "mcode-server",
                    |path| path.is_file(),
                    |path| std::fs::read_to_string(path).ok(),
                )
            })
        } else {
            None
        };
        Self::new(found.map_or_else(|| "mcode-server".into(), PathBuf::into_os_string))
    }

    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
        }
    }

    /// `mcode serve --service`.
    pub fn service(&self) -> Vec<OsString> {
        self.with(&["serve", "--service"])
    }

    /// `mcode serve --stdio --port 0`.
    pub fn standalone(&self) -> Vec<OsString> {
        self.with(&["serve", "--stdio", "--port", "0"])
    }

    /// The program, its leading arguments, then `args`.
    pub fn with(&self, args: &[&str]) -> Vec<OsString> {
        [self.program.clone()]
            .into_iter()
            .chain(self.args.iter().cloned())
            .chain(args.iter().map(OsString::from))
            .collect()
    }
}

/// The program that runs the `mcode` CLI, with the arguments that come before a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliCommand {
    pub program: OsString,
    pub args: Vec<OsString>,
}

impl CliCommand {
    /// The variable that names the CLI binary.
    pub const VAR: &str = "MCODE_BIN";

    pub fn from_env() -> Self {
        Self::from_vars(|name| std::env::var_os(name))
    }

    /// `MCODE_BIN` (one executable path; an empty value counts as unset), else the bundled
    /// `mcode` beside this executable ([`mcode_util::bundle::server`]), else `mcode`, found on
    /// `PATH` when it runs. On Windows `mcode` is looked up here, through `PATHEXT`, because
    /// `Command` finds only `mcode.exe` and npm installs an `mcode.cmd` shim.
    pub fn from_vars(var: impl Fn(&str) -> Option<OsString>) -> Self {
        Self::resolve(var, cfg!(windows), mcode_util::bundle::server())
    }

    /// `from_vars` as it runs on Windows when `windows` is set, so tests on other systems reach the lookup,
    /// with `bundled` as the binary beside this executable.
    pub fn resolve(
        var: impl Fn(&str) -> Option<OsString>,
        windows: bool,
        bundled: Option<PathBuf>,
    ) -> Self {
        if let Some(program) = var(Self::VAR).filter(|program| !program.is_empty()) {
            return Self::new(program);
        }
        if let Some(bundled) = bundled {
            return Self::new(bundled);
        }
        let found = if windows {
            var("PATH").and_then(|path| {
                search(
                    &path,
                    var("PATHEXT").as_deref(),
                    "mcode",
                    |path| path.is_file(),
                    |path| std::fs::read_to_string(path).ok(),
                )
            })
        } else {
            None
        };
        Self::new(found.map_or_else(|| "mcode".into(), PathBuf::into_os_string))
    }

    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
        }
    }
}

/// Where Windows finds `name` on `path`: each directory in order, trying `.exe` first and then the other `PATHEXT`
/// extensions (`.COM;.EXE;.BAT;.CMD` when unset). An npm `.cmd` shim that runs an `.exe` resolves to that `.exe`, so
/// delegated arguments reach it without `cmd.exe` quoting. `exists` and `read` stand in for the file system.
pub fn search(
    path: &std::ffi::OsStr,
    pathext: Option<&std::ffi::OsStr>,
    name: &str,
    exists: impl Fn(&Path) -> bool,
    read: impl Fn(&Path) -> Option<String>,
) -> Option<PathBuf> {
    let pathext = pathext.map_or_else(
        || ".COM;.EXE;.BAT;.CMD".to_owned(),
        |ext| ext.to_string_lossy().into_owned(),
    );
    let extensions: Vec<&str> = std::iter::once(".exe")
        .chain(
            pathext
                .split(';')
                .filter(|ext| !ext.is_empty() && !ext.eq_ignore_ascii_case(".exe")),
        )
        .collect();
    // `std::env::split_paths` on Windows: a `;` inside double quotes is part of the directory, and quotes are dropped.
    let mut dirs = vec![String::new()];
    let mut quoted = false;
    for c in path.to_string_lossy().chars() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => dirs.push(String::new()),
            _ => dirs.last_mut().expect("one directory at least").push(c),
        }
    }
    let found = dirs
        .iter()
        .filter(|dir| !dir.is_empty())
        .flat_map(|dir| {
            extensions
                .iter()
                .map(move |ext| Path::new(dir).join(format!("{name}{}", ext.to_ascii_lowercase())))
        })
        .find(|candidate| exists(candidate))?;
    let shim = found
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd") || ext.eq_ignore_ascii_case("bat"));
    let target = shim
        .then(|| read(&found))
        .flatten()
        .and_then(|text| {
            let dir = found.parent().unwrap_or(Path::new("")).to_path_buf();
            let target = shim_target(&text)?;
            Some(
                target
                    .split(['\\', '/'])
                    .filter(|part| !part.is_empty())
                    .fold(dir, |dir, part| dir.join(part)),
            )
        })
        .filter(|target| exists(target));
    Some(target.unwrap_or(found))
}

/// The `.exe` an npm `cmd-shim` runs, relative to the shim's directory: the first quoted word of the line that passes
/// `%*` on, when it is `%dp0%\…\x.exe` (`%~dp0\…` in older shims). A shim that runs a script through `node` starts
/// that line with `"%_prog%"` instead, so it has none.
pub fn shim_target(text: &str) -> Option<&str> {
    let line = text.lines().find(|line| line.contains("%*"))?;
    let quoted = line.split('"').nth(1)?;
    let relative = quoted
        .strip_prefix("%dp0%")
        .or_else(|| quoted.strip_prefix("%~dp0"))?;
    let exe = relative.len() > 4
        && relative
            .get(relative.len() - 4..)
            .is_some_and(|ext| ext.eq_ignore_ascii_case(".exe"));
    (exe && !relative.contains('%')).then_some(relative)
}

/// For tests: writes an executable script that stands in for the server binary. `sh` writes it, because a
/// write descriptor open in the test process can leak into a child that another test thread forks, and an exec
/// of the script then fails with ETXTBSY.
#[doc(hidden)]
#[cfg(unix)]
pub fn write_script(path: &std::path::Path, script: &str) {
    let status = std::process::Command::new("sh")
        .args(["-c", "printf %s \"$1\" > \"$0\" && chmod 755 \"$0\""])
        .arg(path)
        .arg(script)
        .status()
        .unwrap();
    assert!(status.success(), "write {}", path.display());
}
