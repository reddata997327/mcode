use mcode_server::{Mode, ServeOptions};
use mcode_util::error;

use super::Context;
use crate::args::ServeArgs;

pub fn run(_context: &Context, _args: &ServeArgs) -> error::Result<()> {
    // The queued telemetry records go first; the server then runs in this process.
    crate::telemetry::flush();
    let options = parse(
        std::env::args_os()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned()),
    );
    mcode_server::run(ServeOptions {
        mode: options.mode,
        hostname: options.hostname,
        port: options.port,
        print_logs: std::env::var("MCODE_PRINT_LOGS").as_deref() == Ok("1"),
    })
    .map_err(|message| {
        eprintln!("{message}");
        crate::output::Exit(1).into()
    })
}

/// The `serve` flags, parsed with the same leniency the server binary applies.
fn parse(args: impl IntoIterator<Item = String>) -> ServeOptions {
    let mut options = ServeOptions::default();
    let mut it = args.into_iter().peekable();
    // Skip everything up to and including the `serve` command word.
    while let Some(a) = it.next() {
        if a == "serve" {
            break;
        }
    }
    while let Some(a) = it.next() {
        match a.as_str() {
            "--service" => options.mode = Mode::Service,
            "--stdio" => options.mode = Mode::Stdio,
            "--port" => {
                if let Some(v) = it.next().and_then(|v| v.parse().ok()) {
                    options.port = Some(v);
                }
            }
            "--hostname" => options.hostname = it.next(),
            "--print-logs" => {}
            "--log-level" | "--mdns-domain" | "--cors" => {
                let _ = it.next();
            }
            _ => {}
        }
    }
    options
}
