//! Commands delegated to the `mcode` CLI inherit the arguments, stdio and exit status. Remote access uses the
//! CLI command because it owns the OpenTunnel SDK.

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Child, Command, ExitStatus};

use mcode_local::paths::Paths;

use crate::server_command::CliCommand;

/// The `mcode` CLI binary could not be started.
#[derive(Debug, thiserror::Error)]
#[error(
    "Failed to start {program}: {source}. Install mcode or set {var} to the mcode CLI binary.",
    var = CliCommand::VAR
)]
pub struct StartError {
    program: String,
    source: io::Error,
}

/// Runs `command` with `args` in place of this process and returns only when it cannot start.
///
/// On Unix the CLI binary replaces this process, so it keeps the pid, the terminal, signal handling, and the
/// exit status. On Windows this
/// process waits for the child and exits with its code. Ctrl+C and Ctrl+Break reach the child, which
/// shares the console, so this process ignores them rather than exit before it.
pub fn exec(command: &CliCommand, args: impl IntoIterator<Item = OsString>) -> StartError {
    let mut process = build(command, args);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let source = process.exec();
        start_error(command, source)
    }
    #[cfg(windows)]
    {
        // Children do not inherit the handler, so it can go first and leave no gap before the wait.
        let _ = mcode_util::win::ignore_interrupts();
        match process.status() {
            Ok(status) => std::process::exit(exit_code(status)),
            Err(source) => start_error(command, source),
        }
    }
}

/// Runs the `mcode` CLI from the environment with this process's arguments, as [`exec`] does:
/// a delegated command gets exactly what the user typed, global flags included.
pub fn forward() -> StartError {
    exec(&CliCommand::from_env(), std::env::args_os().skip(1))
}

/// Starts `command` with `args` as a child that shares this process's stdio. The caller waits for it, so
/// a signal can wait for the child to finish its own teardown first.
pub fn spawn(
    command: &CliCommand,
    args: impl IntoIterator<Item = OsString>,
) -> Result<Child, StartError> {
    build(command, args)
        .spawn()
        .map_err(|source| start_error(command, source))
}

/// Starts `mcode service set remote true` in the foreground. The child creates the tunnel, stops the service and
/// saves the route.
pub fn enable_remote(command: &CliCommand) -> Result<Child, StartError> {
    spawn(
        command,
        ["service", "set", "remote", "true"].map(OsString::from),
    )
}

/// Returns the route hostname once the OpenTunnel token, key, certificate and chain are present.
pub fn tunnel_hostname(paths: &Paths, route: &str) -> io::Result<Option<String>> {
    let data_home = paths.data.parent().unwrap_or(&paths.data);
    let root = data_home.join("opentunnel").join("default");
    let Some(metadata) = read_optional(&root.join("tunnel.json"))? else {
        return Ok(None);
    };
    for name in ["token", "private-key.pem", "certificate.pem", "chain.pem"] {
        let content = read_optional(&root.join(name))?;
        // The SDK accepts an empty chain but no empty token, key, or certificate.
        if content.is_none_or(|content| content.is_empty() && name != "chain.pem") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Incomplete tunnel identity for default",
            ));
        }
    }
    let hostname = serde_json::from_str::<serde_json::Value>(&metadata)
        .map_err(io::Error::other)?
        .get("hostname")
        .and_then(serde_json::Value::as_str)
        .map(|hostname| format!("{route}.{hostname}"));
    Ok(hostname)
}

/// The process exit code for a child's status: its code, else `128 + signal` as a shell reports it.
pub fn exit_code(status: ExitStatus) -> i32 {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return 128 + signal;
        }
    }
    status.code().unwrap_or(1)
}

fn build(command: &CliCommand, args: impl IntoIterator<Item = OsString>) -> Command {
    let mut process = Command::new(&command.program);
    process.args(&command.args).args(args);
    process
}

fn start_error(command: &CliCommand, source: io::Error) -> StartError {
    StartError {
        program: command.program.to_string_lossy().into_owned(),
        source,
    }
}

fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
