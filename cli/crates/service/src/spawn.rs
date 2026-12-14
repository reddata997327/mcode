//! Starts a detached `mcode` service with closed stdin and stdout and a bounded stderr tail.

use std::ffi::OsString;
use std::io::Read;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};

/// How much of a contender's stderr is kept (`stderrLimit`).
pub const STDERR_LIMIT: usize = 8 * 1024;

// Set by the AppImage runtime for Desktop itself. Tools that inherit them can mistake Desktop's AppImage for their own.
const APPIMAGE_ENV: [&str; 4] = ["APPIMAGE", "APPDIR", "ARGV0", "OWD"];

// Process creation flags (`winbase.h`).
#[cfg(windows)]
const DETACHED_PROCESS: u32 = 0x0000_0008;
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
#[cfg(windows)]
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A started service process.
#[derive(Clone)]
pub struct Contender {
    pub pid: u32,
    state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    /// Set once stderr is closed and the process has exited, like Node's `close` event.
    status: Option<ExitStatus>,
    stderr: Vec<u8>,
    released: bool,
}

impl Contender {
    /// Starts `command` (program first) with `env` added to the inherited environment, minus
    /// AppImage runtime variables. A variable with no value is removed, as `undefined` is in a Node
    /// `env`.
    pub fn spawn(command: &[OsString], env: &[(String, Option<String>)]) -> std::io::Result<Self> {
        let mut child = build_command(command, env)?.spawn()?;
        let mut stderr = child.stderr.take().expect("stderr is piped");
        let contender = Self {
            pid: child.id(),
            state: Arc::default(),
        };
        let state = contender.state.clone();
        // One thread drains stderr, then reaps the process. A detached thread keeps draining after
        // release, so the service never blocks on a full pipe.
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(read) = stderr.read(&mut buffer) {
                if read == 0 {
                    break;
                }
                let mut state = state.lock().unwrap();
                if !state.released {
                    state.stderr.extend_from_slice(&buffer[..read]);
                    let excess = state.stderr.len().saturating_sub(STDERR_LIMIT);
                    state.stderr.drain(..excess);
                }
            }
            let status = child.wait();
            state.lock().unwrap().status = Some(status.unwrap_or_else(|_| exit_failure()));
        });
        Ok(contender)
    }

    /// The exit status, once stderr is closed and the process has exited.
    pub fn status(&self) -> Option<ExitStatus> {
        self.state.lock().unwrap().status
    }

    /// The stderr tail, trimmed.
    pub fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.state.lock().unwrap().stderr)
            .trim()
            .to_owned()
    }

    /// Stops keeping stderr; it is still drained.
    pub fn release(&self) {
        let mut state = self.state.lock().unwrap();
        state.released = true;
        state.stderr = Vec::new();
    }
}

fn build_command(
    command: &[OsString],
    env: &[(String, Option<String>)],
) -> std::io::Result<Command> {
    let (program, args) = command
        .split_first()
        .ok_or_else(|| std::io::Error::other("Missing service command"))?;
    let mut process = Command::new(program);
    process
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    for name in APPIMAGE_ENV {
        process.env_remove(name);
    }
    for (name, value) in env {
        match value {
            Some(value) => process.env(name, value),
            None => process.env_remove(name),
        };
    }
    // `detached: true`: its own process group, so a terminal's Ctrl+C does not reach it.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut process, 0);
    // On Windows, libuv's `detached` and `windowsHide`: no console, so closing the terminal does not end it, its
    // own group for Ctrl+Break, and no window.
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(
        &mut process,
        DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW,
    );
    Ok(process)
}

fn exit_failure() -> ExitStatus {
    #[cfg(unix)]
    return std::os::unix::process::ExitStatusExt::from_raw(1 << 8);
    #[cfg(not(unix))]
    return std::os::windows::process::ExitStatusExt::from_raw(1);
}
