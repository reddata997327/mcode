use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use mcode_util::time;
use romatui::prelude::*;
use serde_json::{Value, json};

/// `MCODE_SHOW_TTFD` is `1` or `true`, in any case.
pub fn show_timing() -> bool {
    std::env::var("MCODE_SHOW_TTFD")
        .is_ok_and(|value| matches!(value.to_lowercase().as_str(), "1" | "true"))
}

/// The JSONL trace (`createTrace`), on when `MCODE_DIRECT_TRACE` is set and not empty.
#[derive(Clone)]
pub struct Trace {
    path: PathBuf,
    pid: u32,
    file: Arc<Mutex<fs::File>>,
}

impl Trace {
    /// Starts a trace under `<log>/direct/<stamp>-<pid>.jsonl` and points `<log>/direct/latest.json` at it.
    pub fn from_env(log: &Path, cwd: &str, argv: &[String]) -> Option<Self> {
        std::env::var_os("MCODE_DIRECT_TRACE").filter(|value| !value.is_empty())?;
        Self::start(log, std::process::id(), cwd, argv)
            .inspect_err(|error| log::warn!("mini trace failed to start: {error}"))
            .ok()
    }

    fn start(log: &Path, pid: u32, cwd: &str, argv: &[String]) -> std::io::Result<Self> {
        let directory = log.join("direct");
        let stamp = time::UTC
            .at(time::now_ms())
            .map(|now| now.compact())
            .unwrap_or_default();
        let path = directory.join(format!("{stamp}-{pid}.jsonl"));
        fs::create_dir_all(&directory)?;
        let latest = json!({ "time": now(), "pid": pid, "cwd": cwd, "argv": argv, "path": path });
        fs::write(directory.join("latest.json"), format!("{latest}\n"))?;
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let trace = Self {
            path: path.clone(),
            pid,
            file: Arc::new(Mutex::new(file)),
        };
        trace.write(
            "trace.start",
            json!({ "argv": argv, "cwd": cwd, "path": path }),
        );
        Ok(trace)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends one record: `{ time, pid, type, data }`.
    pub fn write(&self, kind: &str, data: Value) {
        let mut record = json!({ "time": now(), "pid": self.pid, "type": kind });
        if !data.is_null() {
            record["data"] = data;
        }
        if let Ok(mut file) = self.file.lock() {
            let _ = writeln!(file, "{record}");
        }
    }
}

/// `new Date().toISOString()`.
fn now() -> String {
    time::iso(time::now_ms()).unwrap_or_default()
}

/// Sent to the app on each SIGUSR2 (`signals.sigusr2`); mini reloads its theme.
pub struct ThemeReload;

/// Delivers [`ThemeReload`] to the app's message handlers for every SIGUSR2 until the guard drops.
#[cfg(unix)]
pub fn on_sigusr2(app: &App) -> Subscription {
    use tokio::signal::unix::{SignalKind, signal};

    let proxy = app.proxy();
    let task = app.runtime().spawn(async move {
        let Ok(mut signals) = signal(SignalKind::user_defined2()) else {
            log::warn!("mini could not listen for SIGUSR2");
            return;
        };
        while signals.recv().await.is_some() {
            if proxy.send(ThemeReload).is_err() {
                return;
            }
        }
    });
    Subscription(Some(task))
}

#[cfg(not(unix))]
pub fn on_sigusr2(_app: &App) -> Subscription {
    Subscription(None)
}

/// Stops listening when dropped.
pub struct Subscription(Option<tokio::task::JoinHandle<()>>);

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(task) = self.0.take() {
            task.abort();
        }
    }
}
