#![allow(unsafe_code)]

//! The setuid-root helper behind the `root` tool.
//!
//! Installed once by `scripts/grant-root-access.sh` as root:root mode 4755 at
//! `/usr/local/libexec/mcode-root`. It refuses every caller except the machine owner (real uid
//! 1000), logs each command to `/var/log/mcode-root.log`, sanitizes the environment, and then
//! execs the command with real and effective uid 0.
//!
//! Why a helper instead of a `sudoers` rule: the privilege stays attached to one auditable binary
//! that the agent reaches through one tool, and no user-wide NOPASSWD entry is added. The server
//! itself keeps running unprivileged, so a bug in the HTTP surface cannot touch the kernel; only an
//! explicit `root` tool call crosses the boundary.
//!
//! This binary is not part of the server's library; it is its own `[[bin]]` target.

use std::io::Write as _;
use std::process::Command;

/// The machine owner. Hardcoded on purpose: an environment variable would let any local user claim
/// ownership and gain a root shell.
const OWNER_UID: u32 = 1000;
const LOG: &str = "/var/log/mcode-root.log";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // SAFETY: getuid/geteuid take no arguments and cannot fail.
    let real = unsafe { libc::getuid() };
    // SAFETY: as above.
    let euid = unsafe { libc::geteuid() };

    if args.get(1).map(String::as_str) == Some("--check") {
        // Must not need root to report: the server calls this to show why `root` is or is not ready.
        println!(
            "real_uid={real} euid={euid} owner={OWNER_UID} setuid={} helper=ok",
            if euid == 0 { "yes" } else { "no" }
        );
        std::process::exit(if euid == 0 { 0 } else { 2 });
    }

    if real != OWNER_UID {
        fail(
            &format!("denied: caller uid {real}, owner is {OWNER_UID}"),
            1,
        );
    }
    if euid != 0 {
        fail(
            "not setuid root: reinstall with `sudo bash scripts/grant-root-access.sh`",
            2,
        );
    }

    let request = args.get(1).map(String::as_str).unwrap_or("");
    let command = match request {
        "--shell" => args.get(2).cloned().unwrap_or_default(),
        "--" => args[2..].join(" "),
        _ => fail(
            "usage: mcode-root --check | --shell <command> | -- <argv…>",
            64,
        ),
    };
    if command.trim().is_empty() {
        fail("empty command", 64);
    }

    log(&format!(
        "start uid={real} {}",
        command.replace('\n', " ; ")
    ));

    // Full transition to root: supplementary groups, gid, then uid (real+effective+saved).
    // SAFETY: we are euid 0 here; these calls only discard the caller's identity.
    unsafe {
        libc::setgroups(0, std::ptr::null());
        if libc::setgid(0) != 0 {
            fail("setgid(0) failed", 70);
        }
        if libc::setuid(0) != 0 {
            fail("setuid(0) failed", 70);
        }
    }

    // A clean environment: nothing the caller exported reaches a root shell.
    for (key, value) in [
        ("HOME", "/root"),
        ("USER", "root"),
        ("LOGNAME", "root"),
        ("SHELL", "/bin/bash"),
        (
            "PATH",
            "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
        ),
        ("TERM", "dumb"),
        ("LANG", "C.UTF-8"),
    ] {
        std::env::set_var(key, value);
    }
    for key in std::env::vars().map(|(key, _)| key).collect::<Vec<_>>() {
        if key.starts_with("LD_")
            || key.starts_with("PYTHON")
            || matches!(key.as_str(), "BASH_ENV" | "ENV" | "CDPATH" | "GLOBIGNORE")
        {
            std::env::remove_var(key);
        }
    }

    let status = if request == "--shell" {
        Command::new("/bin/bash").arg("-lc").arg(&command).status()
    } else {
        let argv: Vec<&str> = args[2..].iter().map(String::as_str).collect();
        Command::new(argv[0]).args(&argv[1..]).status()
    };

    let code = match status {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            log(&format!("spawn failed: {error}"));
            127
        }
    };
    log(&format!("exit {code} {}", command.replace('\n', " ; ")));
    std::process::exit(code);
}

fn fail(message: &str, code: i32) -> ! {
    log(&format!("refused: {message}"));
    eprintln!("mcode-root: {message}");
    std::process::exit(code);
}

/// Best-effort audit trail. A failure to log never blocks the command; it falls back to /tmp so the
/// operator still sees the record when /var/log is read-only.
fn log(line: &str) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let entry = format!("{stamp} mcode-root {line}\n");
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG)
        .and_then(|mut file| file.write_all(entry.as_bytes()));
    if written.is_err() {
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("/tmp/mcode-root.log")
            .and_then(|mut file| file.write_all(entry.as_bytes()));
    }
}
