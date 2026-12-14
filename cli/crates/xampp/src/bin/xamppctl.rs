//! xamppctl — Pure Rust rebuild of the XAMPP service controller
//! (ctlscript.sh + the per-service ctl.sh scripts).
//!
//! Layout parity (the installer's `@@XAMPP_INSTALLDIR@@` → `/opt/lampp`):
//!   apache   : /opt/lampp/bin/httpd -f /opt/lampp/etc/httpd.conf
//!              pid: /opt/lampp/logs/httpd.pid           (httpd-mpm.conf)
//!   mysql    : /opt/lampp/bin/mysqld_safe --defaults-file=/opt/lampp/etc/my.cnf
//!              --datadir=/opt/lampp/var/mysql
//!              --pid-file=/opt/lampp/var/mysql/mysqld.pid
//!              --socket=/opt/lampp/var/mysql/mysql.sock (base/mysql/ctl.sh)
//!   proftpd  : /opt/lampp/sbin/proftpd
//!              pid: /opt/lampp/var/proftpd.pid          (lampp startProFTPD)
//!
//! Commands: start|stop|restart|status [apache|mysql|proftpd|ftp], help.
//! Message format and exit codes follow the ctl.sh originals:
//!   * "<bin> <service>: <name> started"
//!   * "<bin> <service>: <name> (pid N) already running"
//!   * exit 3 = could not start, exit 4 = could not stop
//!
//! Agent extension (additive, does not change classic behavior):
//!   * `status --json` prints a machine-readable status snapshot
//!
//! The heavy lifting lives in `xampp_build_core::agent` so the same logic
//! powers `xampp-agent` (built-in AI-agent tools) without any duplication.

use std::process::exit;
use xampp_build_core::agent::{self, ActionOutcome, ServicePaths};
use xampp_build_core::json::Json;

const BIN: &str = "xamppctl";

/// Render one action outcome with ctl.sh ordering semantics: captured child
/// output goes before the main line for apache/mysql, after it for proftpd.
fn print_outcome(outcome: &ActionOutcome, service_arg: &str) {
    if !outcome.detail_after && !outcome.detail.is_empty() {
        print_detail(&outcome.detail);
    }
    println!("{BIN} {service_arg}: {}", outcome.line);
    if outcome.detail_after && !outcome.detail.is_empty() {
        print_detail(&outcome.detail);
    }
}

fn print_detail(detail: &str) {
    print!("{detail}");
    if !detail.ends_with('\n') {
        println!();
    }
}

fn run_service(p: &ServicePaths, action: &str, service: &str, service_arg: &str) -> i32 {
    let result = match action {
        "status" => agent::service_status(p, service),
        "start" => agent::service_start(p, service),
        "stop" => agent::service_stop(p, service),
        _ => Ok(ActionOutcome::new(0, "")),
    };
    match result {
        Ok(o) => {
            print_outcome(&o, service_arg);
            o.code
        }
        Err(_) => 0, // unreachable: the service name is validated in main()
    }
}

/// ctlscript.sh restart parity: stop (errors ignored) + start.
fn restart_service(p: &ServicePaths, service: &str, service_arg: &str) -> i32 {
    match agent::service_restart(p, service) {
        Ok((stop, start)) => {
            print_outcome(&stop, service_arg);
            print_outcome(&start, service_arg);
            start.code
        }
        Err(_) => 0, // unreachable
    }
}

fn status_json(p: &ServicePaths, service: Option<&str>) {
    let statuses = match service {
        Some(s) => agent::status_one(p, s).into_iter().collect::<Vec<_>>(),
        None => agent::status_all(p),
    };
    let j = Json::obj(vec![(
        "services",
        Json::arr(statuses.iter().map(|s| s.to_json()).collect()),
    )]);
    println!("{}", j.dump_pretty());
}

fn help(p: &ServicePaths) {
    println!("usage: {BIN} help");
    println!("       {BIN} (start|stop|restart|status)");
    println!("       {BIN} (start|stop|restart|status) apache");
    println!("       {BIN} (start|stop|restart|status) mysql");
    println!("       {BIN} (start|stop|restart|status) proftpd");
    println!();
    println!("start      - start the service(s)");
    println!("stop       - stop the service(s)");
    println!("restart    - restart or start the service(s)");
    println!("status     - show the status of the service(s)");
    println!("status --json - status as JSON (AI-agent mode)");
    println!();
    println!("install dir: {}", p.install_dir.display());
}

fn main() {
    let p = ServicePaths::new();
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || args[0] == "help" {
        help(&p);
        exit(0);
    }

    let action = args[0].clone();
    if !matches!(action.as_str(), "start" | "stop" | "restart" | "status") {
        help(&p);
        exit(1);
    }

    // `--json` may appear anywhere after the action; the first remaining
    // argument is the service name.
    let json_flag = args[1..].iter().any(|a| a.as_str() == "--json");
    let rest: Vec<String> = args[1..]
        .iter()
        .filter(|a| a.as_str() != "--json")
        .cloned()
        .collect();
    let service_arg = rest.first().cloned().unwrap_or_default();

    if action == "status" && json_flag {
        if service_arg.is_empty() {
            status_json(&p, None);
        } else {
            if !agent::is_known_service(&service_arg) {
                eprintln!("{BIN}: unrecognized service {service_arg}");
                help(&p);
                exit(1);
            }
            status_json(&p, Some(agent::normalize_service(&service_arg)));
        }
        exit(0);
    }

    let exit_code = match action.as_str() {
        "restart" => {
            // ctlscript.sh restart parity: restart = stop (ignore errors) + start
            let mut code = 0;
            if service_arg.is_empty() {
                for s in ["apache", "mysql", "proftpd"] {
                    code |= restart_service(&p, s, s);
                }
            } else {
                if !agent::is_known_service(&service_arg) {
                    eprintln!("{BIN}: unrecognized service {service_arg}");
                    help(&p);
                    exit(1);
                }
                code |= restart_service(&p, agent::normalize_service(&service_arg), &service_arg);
            }
            code
        }
        "start" | "stop" | "status" => {
            if service_arg.is_empty() {
                // parity: all services in ctlscript.sh order
                let mut code = 0;
                for s in ["apache", "mysql", "proftpd"] {
                    code |= run_service(&p, &action, s, s);
                }
                code
            } else {
                if !agent::is_known_service(&service_arg) {
                    eprintln!("{BIN}: unrecognized service {service_arg}");
                    help(&p);
                    exit(1);
                }
                run_service(
                    &p,
                    &action,
                    agent::normalize_service(&service_arg),
                    &service_arg,
                )
            }
        }
        _ => 0,
    };
    exit(exit_code);
}
