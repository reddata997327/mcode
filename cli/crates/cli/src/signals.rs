//! SIGINT and SIGTERM run teardown handlers newest first. A second signal or a 10-second timeout reports pending work
//! and forces exit. SIGHUP is handled only with a terminal attached, preserving nohup behavior.

use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// After a signal, teardown gets this long before the process reports what it is stuck on and exits.
pub const DEADLINE: Duration = Duration::from_secs(10);

static SHUTDOWN: OnceLock<Arc<Shutdown>> = OnceLock::new();

/// Listens for the signals on a thread of its own. Call it once, before the command runs.
pub fn install() {
    let shutdown = SHUTDOWN
        .get_or_init(|| {
            Shutdown::new(
                DEADLINE,
                Arc::new(|code| {
                    crate::telemetry::flush();
                    std::process::exit(code)
                }),
                Arc::new(Mutex::new(std::io::stderr())),
            )
        })
        .clone();
    let hangup = {
        use std::io::IsTerminal;
        std::io::stdin().is_terminal() || std::io::stdout().is_terminal()
    };
    let _ = listen(shutdown, hangup);
}

/// Registers a teardown step that runs when a signal arrives; dropping the guard removes it. `label` names
/// the step in the report when it does not finish in time.
pub fn on_shutdown(label: impl Into<String>, step: impl FnOnce() + Send + 'static) -> Registration {
    let shutdown = SHUTDOWN.get().cloned();
    let id = shutdown.as_ref().map_or(0, |shutdown| {
        shutdown.register(label.into(), Box::new(step))
    });
    Registration { shutdown, id }
}

/// Waits for a foreground child, which may own the terminal. On a signal, teardown sends it SIGTERM when
/// `stop` is set (`less` ignores SIGINT) and waits for it to exit before this process exits, as TS's
/// scoped `AppProcess` does, so the child restores the terminal first.
pub fn wait_child(
    label: impl Into<String>,
    mut child: std::process::Child,
    stop: bool,
) -> std::io::Result<std::process::ExitStatus> {
    let pid = child.id();
    let exited = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let registration = on_shutdown(label, {
        let exited = exited.clone();
        move || {
            let done = lock(&exited.0);
            #[cfg(unix)]
            if stop
                && !*done
                && let Some(pid) = rustix::process::Pid::from_raw(pid as i32)
            {
                let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
            }
            #[cfg(not(unix))]
            let _ = (pid, stop);
            let _done = exited
                .1
                .wait_while(done, |done| !*done)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    });
    let status = child.wait();
    *lock(&exited.0) = true;
    exited.1.notify_all();
    drop(registration);
    park_during_shutdown();
    status
}

/// Teardown owns the exit once it started; a command that returns would race it with its own exit code, so
/// this parks the thread instead.
pub fn park_during_shutdown() {
    while SHUTDOWN
        .get()
        .is_some_and(|shutdown| shutdown.started.load(Ordering::SeqCst))
    {
        std::thread::park();
    }
}

#[cfg(unix)]
fn listen(shutdown: Arc<Shutdown>, hangup: bool) -> std::io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    // Register on this thread, so a signal that arrives once the command starts is already handled.
    let (mut terminate, mut interrupt, mut hangup) = {
        let _guard = runtime.enter();
        (
            signal(SignalKind::terminate())?,
            signal(SignalKind::interrupt())?,
            hangup.then(|| signal(SignalKind::hangup())).transpose()?,
        )
    };
    std::thread::Builder::new()
        .name("mcode-signals".into())
        .spawn(move || {
            runtime.block_on(async move {
                loop {
                    let hangup = async {
                        match &mut hangup {
                            Some(hangup) => hangup.recv().await,
                            None => std::future::pending().await,
                        }
                    };
                    let name = tokio::select! {
                        _ = terminate.recv() => "SIGTERM",
                        _ = interrupt.recv() => "SIGINT",
                        // TS re-sends SIGHUP to itself as SIGTERM.
                        _ = hangup => "SIGTERM",
                    };
                    shutdown.signal(name);
                }
            });
        })?;
    Ok(())
}

// Node reports Ctrl+C as SIGINT and closing the console as SIGHUP. Ctrl+Break is SIGBREAK, which TS does not
// listen to, so it keeps Windows' default and ends the process at once; so does this.
#[cfg(windows)]
fn listen(shutdown: Arc<Shutdown>, hangup: bool) -> std::io::Result<()> {
    use tokio::signal::windows::{ctrl_c, ctrl_close};

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (mut interrupt, mut close) = {
        let _guard = runtime.enter();
        (ctrl_c()?, hangup.then(ctrl_close).transpose()?)
    };
    std::thread::Builder::new()
        .name("mcode-signals".into())
        .spawn(move || {
            runtime.block_on(async move {
                loop {
                    let close = async {
                        match &mut close {
                            Some(close) => close.recv().await,
                            None => std::future::pending().await,
                        }
                    };
                    let name = tokio::select! {
                        _ = interrupt.recv() => "SIGINT",
                        // Windows ends the process about 5 s after the close event, whatever teardown still does.
                        _ = close => "SIGTERM",
                    };
                    shutdown.signal(name);
                }
            });
        })?;
    Ok(())
}

#[must_use = "dropping the registration removes the teardown step"]
pub struct Registration {
    shutdown: Option<Arc<Shutdown>>,
    id: u64,
}

impl Drop for Registration {
    fn drop(&mut self) {
        if let Some(shutdown) = &self.shutdown {
            shutdown.unregister(self.id);
        }
    }
}

type Step = Box<dyn FnOnce() + Send>;
type Exit = Arc<dyn Fn(i32) + Send + Sync>;
type Stderr = Arc<Mutex<dyn Write + Send>>;

pub struct Shutdown {
    deadline: Duration,
    exit: Exit,
    stderr: Stderr,
    next: AtomicU64,
    steps: Mutex<Vec<(u64, String, Step)>>,
    /// The teardown steps not finished yet, in run order, with the start of the running one.
    queue: Mutex<Vec<(String, Option<Instant>)>>,
    started: AtomicBool,
    done: AtomicBool,
}

impl Shutdown {
    pub fn new(deadline: Duration, exit: Exit, stderr: Stderr) -> Arc<Self> {
        Arc::new(Self {
            deadline,
            exit,
            stderr,
            next: AtomicU64::new(1),
            steps: Mutex::new(Vec::new()),
            queue: Mutex::new(Vec::new()),
            started: AtomicBool::new(false),
            done: AtomicBool::new(false),
        })
    }

    fn register(&self, label: String, step: Step) -> u64 {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        lock(&self.steps).push((id, label, step));
        id
    }

    fn unregister(&self, id: u64) {
        lock(&self.steps).retain(|(step, _, _)| *step != id);
    }

    /// Handles one signal: the first starts teardown and the deadline, a second reports and exits.
    pub fn signal(self: &Arc<Self>, name: &str) {
        if self.started.swap(true, Ordering::SeqCst) {
            self.report(&format!("received {name} again during shutdown"));
            (self.exit)(1);
            return;
        }
        log::info!(signal = name; "shutdown started");
        let steps: Vec<(String, Step)> = std::mem::take(&mut *lock(&self.steps))
            .into_iter()
            .rev()
            .map(|(_, label, step)| (label, step))
            .collect();
        *lock(&self.queue) = steps
            .iter()
            .map(|(label, _)| (label.clone(), None))
            .collect();
        let teardown = self.clone();
        // `runMain` reports every signal interruption as 130; the CLI turns a SIGTERM into 143.
        let code = if name == "SIGTERM" { 143 } else { 130 };
        let spawned = std::thread::Builder::new()
            .name("mcode-shutdown".into())
            .spawn(move || {
                for (_, step) in steps {
                    if let Some(first) = lock(&teardown.queue).first_mut() {
                        first.1 = Some(Instant::now());
                    }
                    step();
                    lock(&teardown.queue).remove(0);
                }
                if !teardown.done.swap(true, Ordering::SeqCst) {
                    (teardown.exit)(code);
                }
            });
        if let Err(error) = spawned {
            log::error!(
                "failed to start the shutdown thread: {error}; no teardown runs, and the deadline exits"
            );
        }
        let timer = self.clone();
        let spawned = std::thread::Builder::new()
            .name("mcode-shutdown-deadline".into())
            .spawn(move || {
                std::thread::sleep(timer.deadline);
                if timer.done.swap(true, Ordering::SeqCst) {
                    return;
                }
                let deadline = format_duration(timer.deadline);
                let pending = timer.pending();
                timer.report(&format!("shutdown did not finish within {deadline}"));
                log::error!(
                    deadline = deadline.as_str(),
                    pending = pending.join(", ").as_str();
                    "shutdown deadline exceeded"
                );
                (timer.exit)(1);
            });
        if let Err(error) = spawned {
            log::error!(
                "failed to start the shutdown deadline thread: {error}; a teardown that hangs is not ended"
            );
        }
    }

    /// The running step and the steps after it, as `<label> for <ms>ms`, like `Teardown.pending()`.
    fn pending(&self) -> Vec<String> {
        self.pending_items()
            .into_iter()
            .map(|(label, elapsed)| format!("{label} for {}ms", elapsed.as_millis()))
            .collect()
    }

    fn pending_items(&self) -> Vec<(String, Duration)> {
        lock(&self.queue)
            .iter()
            .map(|(label, since)| {
                (
                    label.clone(),
                    since.map_or(Duration::ZERO, |since| since.elapsed()),
                )
            })
            .collect()
    }

    fn report(&self, reason: &str) {
        let text = report(reason, &self.pending_items());
        let _ = lock(&self.stderr).write_all(text.as_bytes());
    }
}

pub fn report(reason: &str, pending: &[(String, Duration)]) -> String {
    let lines = if pending.is_empty() {
        vec!["  nothing tracked; the stuck work is not a registered teardown step".to_owned()]
    } else {
        pending
            .iter()
            .map(|(label, elapsed)| format!("  {:.1}s  {label}", elapsed.as_secs_f64()))
            .collect()
    };
    format!("{reason}; exiting. Still pending:\n{}\n", lines.join("\n"))
}

/// Effect's `Duration.format` for the deadlines used here: whole seconds as `10s`, else milliseconds.
fn format_duration(duration: Duration) -> String {
    let millis = duration.as_millis();
    if millis.is_multiple_of(1000) {
        return format!("{}s", millis / 1000);
    }
    format!("{millis}ms")
}

fn lock<T: ?Sized>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
