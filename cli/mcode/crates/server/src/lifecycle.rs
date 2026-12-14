//! The `serve --service` lifecycle the client relies on (`crates/local/src/registration.rs`, `contender.rs`):
//! claim the channel's registration file atomically (mode 0600), exit 0 when another contender already owns it, and
//! remove the file again on SIGTERM/SIGINT so a stopped service leaves nothing stale to probe.

#![allow(dead_code)]

use crate::json;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The channel's default service port, shared by `latest`, `dev`, `beta` and `next`.
pub const SERVICE_PORT: u16 = 0xC0DE;

pub fn channel() -> String {
    std::env::var("MCODE_CHANNEL")
        .ok()
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "latest".to_string())
}

pub fn shared(channel: &str) -> bool {
    matches!(channel, "latest" | "dev" | "beta" | "next")
}

/// `service.json` for the shared channels, else `service-<channel>.json` (`channel::filename` in mcode-local).
pub fn registration_filename(channel: &str) -> String {
    if shared(channel) {
        return "service.json".to_string();
    }
    let safe: String = channel
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c.to_string()
            } else {
                "-".repeat(c.len_utf16())
            }
        })
        .collect();
    format!("service-{safe}.json")
}

/// `<XDG_STATE_HOME or ~/.local/state>/mcode`.
pub fn state_dir() -> PathBuf {
    let set = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let root = set("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| {
        let home = set("HOME")
            .or_else(|| set("USERPROFILE"))
            .unwrap_or_else(|| ".".to_string());
        PathBuf::from(home).join(".local").join("state")
    });
    root.join("mcode")
}

#[derive(Debug, PartialEq)]
pub enum Claim {
    Won,
    /// A live process (its pid) already owns the registration.
    Lost(u32),
}

/// Writes `text` to `file` (mode 0600) unless a live process owns it. The file of a dead process, or one that does not
/// parse, is replaced.
pub fn claim(file: &Path, text: &str, me: u32) -> std::io::Result<Claim> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    for _ in 0..5 {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        match options.open(file) {
            Ok(mut f) => {
                f.write_all(text.as_bytes())?;
                return Ok(Claim::Won);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let owner = std::fs::read_to_string(file)
                    .ok()
                    .and_then(|t| registered_pid(&t));
                match owner {
                    Some(pid) if pid != me && alive(pid) => return Ok(Claim::Lost(pid)),
                    _ => {
                        let _ = std::fs::remove_file(file);
                    }
                }
            }
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "the registration kept being recreated",
    ))
}

pub fn registered_pid(text: &str) -> Option<u32> {
    let pid = json::parse(text).ok()?.get("pid")?.as_f64()?;
    (pid.fract() == 0.0 && pid > 0.0 && pid <= u32::MAX as f64).then_some(pid as u32)
}

#[cfg(target_os = "linux")]
fn alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(all(unix, not(target_os = "linux")))]
fn alive(pid: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn alive(_pid: u32) -> bool {
    // no cheap std check: count the owner as alive and let the client's stop/replace logic decide
    true
}

/// The state directory's lifecycle log: `start`, panics with backtraces, and shutdown signals.
///
/// The service's stderr is the spawning client's pipe; once that client exits, every stderr write
/// fails silently, so a crash or a stop would otherwise leave no trace at all.
pub fn record_event(line: &str) {
    use std::io::Write as _;
    let dir = state_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("server.log"))
        .and_then(|mut file| writeln!(file, "{} {line}", utc_stamp(json::now_ms() as u64)));
}

/// `2026-12-08T00:17:50.588Z` from epoch milliseconds (civil date, std-only).
pub fn utc_stamp(ms: u64) -> String {
    let secs = ms / 1000;
    let millis = ms % 1000;
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (hour, minute, second) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Howard Hinnant's `civil_from_days`.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

static SHUTDOWN: AtomicBool = AtomicBool::new(false);

/// True once SIGTERM/SIGINT has asked the process to stop. Long waits poll this so a stop does not have to sit
/// out a retry ladder or a sleep before the process can exit.
pub fn stopping() -> bool {
    SHUTDOWN.load(Ordering::SeqCst)
}
/// The signal that asked for the stop, for the log (`0` until then).
static SHUTDOWN_SIGNAL: AtomicI32 = AtomicI32::new(0);

/// On SIGTERM/SIGINT: remove our registration (only while it is still ours) and exit 0.
pub fn install_shutdown(file: PathBuf, state: Arc<crate::AppState>) {
    #[cfg(unix)]
    {
        extern "C" {
            fn signal(signum: i32, handler: usize) -> usize;
        }
        extern "C" fn on_signal(signum: i32) {
            // only atomic stores: async-signal-safe
            SHUTDOWN_SIGNAL.store(signum, Ordering::SeqCst);
            SHUTDOWN.store(true, Ordering::SeqCst);
        }
        #[allow(unsafe_code)]
        // SAFETY: `signal(2)` is handed a valid `extern "C" fn(i32)`, and the handler only stores to an atomic.
        unsafe {
            signal(2, on_signal as extern "C" fn(i32) as usize); // SIGINT
            signal(15, on_signal as extern "C" fn(i32) as usize); // SIGTERM
        }
    }
    std::thread::spawn(move || {
        while !SHUTDOWN.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
        }
        let signal = SHUTDOWN_SIGNAL.load(Ordering::SeqCst);
        record_event(&format!(
            "shutdown pid={} signal={} ({})",
            std::process::id(),
            signal,
            match signal {
                2 => "SIGINT",
                15 => "SIGTERM",
                _ => "unknown",
            }
        ));
        // A turn the stop cuts off must not vanish: record the interruption and a note per session
        // before the process exits, so the next connection reads an ended turn and its transcript.
        let ended = crate::interrupt_running(&state);
        if ended > 0 {
            record_event(&format!("shutdown interrupted {ended} running turn(s)"));
        }
        state.status.begin_stopping();
        let ours = std::fs::read_to_string(&file)
            .ok()
            .and_then(|t| registered_pid(&t))
            == Some(std::process::id());
        if ours {
            let _ = std::fs::remove_file(&file);
        }
        std::process::exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_stamp_formats_epoch_milliseconds() {
        assert_eq!(utc_stamp(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(utc_stamp(1_796_689_070_588), "2026-12-08T00:17:50.588Z");
        // a leap day, and a late-evening value that must not roll the wrong way
        assert_eq!(utc_stamp(1_709_164_800_000), "2024-02-29T00:00:00.000Z");
    }
}
