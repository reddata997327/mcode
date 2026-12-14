//! `message` procedure parity (src/color.tcl).
//!
//! * `info` / `info2` / `warning` / `error` / `error2` / `fatalerror`
//! * colors match the original ANSI palette unless `BITNAMI_NOCOLOR` is set
//! * `BITNAMI_QUIET_MODE` suppresses everything except fatal errors
//! * `BITNAMI_STDERR_MESSAGES` moves the default output to stderr

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static QUIET: AtomicBool = AtomicBool::new(false);

const CLEAR: &str = "\x1b[0m";
const BRIGHT_GREY: &str = "\x1b[1;30m";
const BRIGHT_CYAN: &str = "\x1b[1;36m";
const RED: &str = "\x1b[0;31m";
const YELLOW: &str = "\x1b[0;33m";

/// Enable quiet mode (parity: `set ::env(BITNAMI_QUIET_MODE) 1`).
pub fn enable_quiet_mode() {
    QUIET.store(true, Ordering::SeqCst);
}

fn quiet() -> bool {
    QUIET.load(Ordering::SeqCst)
}

fn nocolor() -> bool {
    std::env::var_os("BITNAMI_NOCOLOR").is_some()
}

fn use_stderr() -> bool {
    std::env::var_os("BITNAMI_STDERR_MESSAGES").is_some()
}

fn emit(code: &str, text: &str) {
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let to_stderr = use_stderr();
    let wrapped = if nocolor() {
        text.to_string()
    } else {
        match code {
            "info" => format!("{BRIGHT_CYAN}{text}{CLEAR}"),
            "info2" => format!("{BRIGHT_GREY}{text}{CLEAR}"),
            "warning" => format!("{YELLOW}{text}{CLEAR}"),
            "error" | "fatalerror" => format!("{RED}{text}{CLEAR}"),
            _ => text.to_string(),
        }
    };
    let _ = match code {
        "error2" => writeln!(stderr, "{wrapped}"),
        _ if to_stderr => writeln!(stderr, "{wrapped}"),
        _ => {
            let _ = stdout.flush();
            writeln!(stdout, "{wrapped}")
        }
    };
    let _ = stdout.flush();
    let _ = stderr.flush();
}

/// `message info "..."`
pub fn info(text: impl AsRef<str>) {
    if quiet() {
        return;
    }
    emit("info", text.as_ref());
}

/// `message info2 "..."` (verbose grey output)
pub fn info2(text: impl AsRef<str>) {
    if quiet() {
        return;
    }
    emit("info2", text.as_ref());
}

/// `message warning "..."`
pub fn warning(text: impl AsRef<str>) {
    if quiet() {
        return;
    }
    emit("warning", text.as_ref());
}

/// `message error "..."` — printed, caller decides the exit code.
pub fn error(text: impl AsRef<str>) {
    if quiet() {
        return;
    }
    emit("error", text.as_ref());
}

/// `message error2 "..."` — always goes to stderr.
pub fn error2(text: impl AsRef<str>) {
    if quiet() {
        return;
    }
    emit("error2", text.as_ref());
}

/// `message fatalerror "..."` — printed even in quiet mode, exits 1.
pub fn fatalerror(text: impl AsRef<str>) -> ! {
    emit("fatalerror", text.as_ref());
    std::process::exit(1);
}
