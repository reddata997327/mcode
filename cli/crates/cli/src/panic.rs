//! Worker panics go to the log, leaving the renderer in control of the screen. An uncaught UI-thread panic restores
//! the terminal and exits with 101. A panic caught by the plugin host must leave both the app and its terminal
//! running.

use std::backtrace::Backtrace;

/// Installs the hook. Call it on the UI thread before the TUI's `App` is created.
pub fn install() {
    let ui = std::thread::current().id();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let backtrace = Backtrace::force_capture().to_string();
        log::error!(
            thread = thread.name().unwrap_or("<unnamed>"),
            backtrace = backtrace.as_str();
            "panic {info}"
        );
        if thread.id() != ui || mcode_plugin::contain::catching() {
            return;
        }
        // A dead terminal makes stderr writes fail; the hook must never panic while reporting a panic.
        use std::io::Write as _;
        let _ = match crate::telemetry::file() {
            Some(path) => writeln!(
                std::io::stderr(),
                "mcode {info}\nThe backtrace is in {}",
                path.display()
            ),
            None => writeln!(std::io::stderr(), "mcode {info}\n{backtrace}"),
        };
        crate::telemetry::flush();
        std::process::exit(101);
    }));
}
