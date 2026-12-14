//! Native agent & service layer — the runtime half of the rebuild.
//!
//! Shared by `xamppctl` (ctl.sh-parity CLI) and `xampp-agent` (built-in
//! AI-agent tools). Everything returns structured, capture-based results so
//! both consumers can render it faithfully:
//!
//! * service control with ctl.sh message/exit-code parity
//!   (`ActionOutcome`: main line + captured child output + ordering flag)
//! * pidfile-driven status (strict parity with ctlscript.sh)
//! * log tailing for apache / mysql / proftpd
//! * raw HTTP probe against the local web server (no dependencies)
//! * MariaDB one-shot query through the bundled `bin/mysql` client
//! * safe config file reader (no traversal outside the install dir)
//! * `doctor` environment checks
//! * non-fatal base-tarball resolution (the core `resolve_base_tarball`
//!   prints a fatal Tcl-style error; agents need a Result instead)

use crate::json::Json;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

/// `XAMPP_INSTALLDIR` override, else `/opt/lampp` (installer default).
pub fn install_dir() -> PathBuf {
    std::env::var_os("XAMPP_INSTALLDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/opt/lampp"))
}

#[derive(Debug, Clone)]
pub struct ServicePaths {
    pub install_dir: PathBuf,
}

impl ServicePaths {
    pub fn new() -> ServicePaths {
        ServicePaths {
            install_dir: install_dir(),
        }
    }

    pub fn httpd(&self) -> PathBuf {
        self.install_dir.join("bin/httpd")
    }
    pub fn httpd_conf(&self) -> PathBuf {
        self.install_dir.join("etc/httpd.conf")
    }
    pub fn httpd_pidfile(&self) -> PathBuf {
        self.install_dir.join("logs/httpd.pid")
    }
    pub fn mysqld_safe(&self) -> PathBuf {
        self.install_dir.join("bin/mysqld_safe")
    }
    pub fn my_cnf(&self) -> PathBuf {
        self.install_dir.join("etc/my.cnf")
    }
    pub fn mysql_datadir(&self) -> PathBuf {
        self.install_dir.join("var/mysql")
    }
    pub fn mysql_sock(&self) -> PathBuf {
        self.install_dir.join("var/mysql/mysql.sock")
    }
    pub fn mysql_pidfile(&self) -> PathBuf {
        self.mysql_datadir().join("mysqld.pid")
    }
    pub fn mysql_log(&self) -> PathBuf {
        self.mysql_datadir().join("mysqld.log")
    }
    pub fn mysql_client(&self) -> PathBuf {
        self.install_dir.join("bin/mysql")
    }
    pub fn proftpd(&self) -> PathBuf {
        self.install_dir.join("sbin/proftpd")
    }
    pub fn proftpd_pidfile(&self) -> PathBuf {
        self.install_dir.join("var/proftpd.pid")
    }
}

impl Default for ServicePaths {
    fn default() -> Self {
        Self::new()
    }
}

/// Read a PID from a pidfile (0 when missing or unreadable).
pub fn read_pid(path: &Path) -> i32 {
    match std::fs::read_to_string(path) {
        Ok(text) => text.trim().parse::<i32>().unwrap_or(0),
        Err(_) => 0,
    }
}

/// `kill -0 $PID` parity.
pub fn pid_alive(pid: i32) -> bool {
    if pid <= 0 {
        return false;
    }
    Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Strict pidfile check (ctlscript.sh parity): running == pidfile readable
/// AND the pid is alive.
pub fn is_running(pidfile: &Path) -> (bool, i32) {
    let pid = read_pid(pidfile);
    (pid_alive(pid), pid)
}

/// `mariadb` → `mysql`, `ftp` → `proftpd` (ctlscript.sh aliases).
pub fn normalize_service(s: &str) -> &str {
    match s {
        "mariadb" => "mysql",
        "ftp" => "proftpd",
        other => other,
    }
}

/// ctl.sh service names in ctlscript.sh order.
pub const SERVICE_ORDER: &[&str] = &["apache", "mysql", "proftpd"];

pub fn is_known_service(s: &str) -> bool {
    matches!(normalize_service(s), "apache" | "mysql" | "proftpd")
}

// ---------------------------------------------------------------------------
// Action outcome — the bridge between captured child output and the two
// consumers (CLI prints detail before or after the main line; agents get
// both fields in JSON).
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ActionOutcome {
    /// ctl.sh exit code (0 ok, 3 could not start, 4 could not stop, 8 config test).
    pub code: i32,
    /// Main message line WITHOUT the `"<bin> <service>: "` prefix.
    pub line: String,
    /// Captured child-process output (config test output, kill errors,
    /// proftpd start.err contents) or "" when silent.
    pub detail: String,
    /// Where the detail belongs relative to the main line:
    /// false → printed before the line (apache/mysql), true → after (proftpd).
    pub detail_after: bool,
}

impl ActionOutcome {
    pub fn new(code: i32, line: impl Into<String>) -> ActionOutcome {
        ActionOutcome {
            code,
            line: line.into(),
            detail: String::new(),
            detail_after: false,
        }
    }

    pub fn ok(&self) -> bool {
        self.code == 0
    }

    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("code", Json::i(self.code as i64)),
            ("ok", Json::b(self.ok())),
            ("message", Json::s(&self.line)),
            ("detail", Json::s(&self.detail)),
        ])
    }
}

/// Run a child capturing both output streams; returns (success, output).
fn capture(cmd: &mut Command) -> (bool, String) {
    match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).output() {
        Ok(o) => {
            let mut text = String::from_utf8_lossy(&o.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&o.stderr));
            (o.status.success(), text)
        }
        Err(_) => (false, String::new()),
    }
}

// ---------------------------------------------------------------------------
// Apache (apps/nativeadapter/files/xampp/linux/apache2/scripts/ctl.sh)
// ---------------------------------------------------------------------------

/// `$HTTPD -t -f $conf` parity, output captured.
fn apache_test_config(p: &ServicePaths) -> (bool, String) {
    if !p.httpd().exists() {
        return (true, String::new()); // nothing installed yet; nothing to test
    }
    capture(
        Command::new(p.httpd())
            .arg("-t")
            .arg("-f")
            .arg(p.httpd_conf()),
    )
}

pub fn apache_status(p: &ServicePaths) -> ActionOutcome {
    let (running, _) = is_running(&p.httpd_pidfile());
    if running {
        ActionOutcome::new(0, "apache already running")
    } else {
        ActionOutcome::new(0, "apache not running")
    }
}

pub fn apache_start(p: &ServicePaths) -> ActionOutcome {
    let mut detail = String::new();
    let (cfg_ok, out) = apache_test_config(p);
    detail.push_str(&out);
    if !cfg_ok {
        return ActionOutcome {
            code: 8,
            line: "apache config test fails, aborting".into(),
            detail,
            detail_after: false,
        };
    }
    let (running, pid) = is_running(&p.httpd_pidfile());
    if running {
        return ActionOutcome::new(0, format!("httpd (pid {pid}) already running"));
    }
    let (ok, out) = capture(
        Command::new(p.httpd())
            .arg("-f")
            .arg(p.httpd_conf())
            .arg("-k")
            .arg("start"),
    );
    detail.push_str(&out);
    // parity: ctl.sh re-checks the pidfile after starting (sleep 5)
    thread::sleep(Duration::from_secs(2));
    let (running, pid) = is_running(&p.httpd_pidfile());
    if ok && running {
        ActionOutcome {
            code: 0,
            line: format!("httpd started at pid {pid}"),
            detail,
            detail_after: false,
        }
    } else {
        ActionOutcome {
            code: 3,
            line: "httpd could not be started".into(),
            detail,
            detail_after: false,
        }
    }
}

pub fn apache_stop(p: &ServicePaths) -> ActionOutcome {
    let mut detail = String::new();
    let (cfg_ok, out) = apache_test_config(p);
    detail.push_str(&out);
    if !cfg_ok {
        return ActionOutcome {
            code: 8,
            line: "apache config test fails, aborting".into(),
            detail,
            detail_after: false,
        };
    }
    let (running, pid) = is_running(&p.httpd_pidfile());
    if !running {
        return ActionOutcome::new(0, "apache not running");
    }
    let (_ok, out) = capture(
        Command::new(p.httpd())
            .arg("-f")
            .arg(p.httpd_conf())
            .arg("-k")
            .arg(if pid > 0 { "graceful-stop" } else { "stop" }),
    );
    detail.push_str(&out);
    thread::sleep(Duration::from_secs(2));
    let (running, _) = is_running(&p.httpd_pidfile());
    if !running {
        let _ = std::fs::remove_file(p.httpd_pidfile());
        ActionOutcome {
            code: 0,
            line: "httpd stopped".into(),
            detail,
            detail_after: false,
        }
    } else {
        ActionOutcome {
            code: 4,
            line: "httpd could not be stopped".into(),
            detail,
            detail_after: false,
        }
    }
}

// ---------------------------------------------------------------------------
// MySQL / MariaDB (base/mysql/ctl.sh)
// ---------------------------------------------------------------------------

pub fn mysql_status(p: &ServicePaths) -> ActionOutcome {
    let (running, _) = is_running(&p.mysql_pidfile());
    if running {
        ActionOutcome::new(0, "mariadb already running")
    } else {
        ActionOutcome::new(0, "mariadb not running")
    }
}

pub fn mysql_start(p: &ServicePaths) -> ActionOutcome {
    let (running, pid) = is_running(&p.mysql_pidfile());
    if running {
        return ActionOutcome::new(0, format!("mariadb (pid {pid}) already running"));
    }
    if !p.mysqld_safe().exists() {
        return ActionOutcome::new(
            3,
            format!(
                "mariadb could not be started ({} not found)",
                p.mysqld_safe().display()
            ),
        );
    }
    let _ = std::fs::create_dir_all(p.mysql_datadir());
    let spawn = Command::new(p.mysqld_safe())
        .arg(format!("--defaults-file={}", p.my_cnf().display()))
        .arg(format!("--socket={}", p.mysql_sock().display()))
        .arg(format!("--datadir={}", p.mysql_datadir().display()))
        .arg(format!("--log-error={}", p.mysql_log().display()))
        .arg(format!("--pid-file={}", p.mysql_pidfile().display()))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if spawn.is_err() {
        return ActionOutcome::new(3, "mariadb could not be started");
    }
    // parity: wait loop, 40 iterations of 3s
    let mut counter = 40;
    let mut running = false;
    while counter > 0 {
        thread::sleep(Duration::from_secs(3));
        let (r, _) = is_running(&p.mysql_pidfile());
        running = r;
        if running {
            break;
        }
        counter -= 1;
    }
    if running {
        thread::sleep(Duration::from_secs(2));
        ActionOutcome::new(0, "mariadb started")
    } else {
        ActionOutcome::new(3, "mariadb could not be started")
    }
}

pub fn mysql_stop(p: &ServicePaths) -> ActionOutcome {
    let (running, pid) = is_running(&p.mysql_pidfile());
    if !running {
        return ActionOutcome::new(0, "mariadb not running");
    }
    // parity: `kill $MYSQL_PID` (SIGTERM), then wait up to 40×3s
    let (_, kill_out) = capture(Command::new("kill").arg(pid.to_string()));
    let mut counter = 40;
    let mut still_running = true;
    while counter > 0 {
        thread::sleep(Duration::from_secs(3));
        let (r, _) = is_running(&p.mysql_pidfile());
        still_running = r;
        if !still_running {
            break;
        }
        counter -= 1;
    }
    if !still_running {
        let _ = std::fs::remove_file(p.mysql_pidfile());
        ActionOutcome {
            code: 0,
            line: "mariadb stopped".into(),
            detail: kill_out,
            detail_after: false,
        }
    } else {
        ActionOutcome {
            code: 4,
            line: "mariadb could not be stopped".into(),
            detail: kill_out,
            detail_after: false,
        }
    }
}

// ---------------------------------------------------------------------------
// ProFTPD (base/xampp-skeleton/unix/xampp: startProFTPD/stopProFTPD)
// ---------------------------------------------------------------------------

pub fn proftpd_status(p: &ServicePaths) -> ActionOutcome {
    let (running, _) = is_running(&p.proftpd_pidfile());
    if running {
        ActionOutcome::new(0, "proftpd already running")
    } else {
        ActionOutcome::new(0, "proftpd not running")
    }
}

pub fn proftpd_start(p: &ServicePaths) -> ActionOutcome {
    let (running, pid) = is_running(&p.proftpd_pidfile());
    if running {
        return ActionOutcome::new(0, format!("proftpd (pid {pid}) already running"));
    }
    if !p.proftpd().exists() {
        return ActionOutcome::new(
            3,
            format!(
                "proftpd could not be started ({} not found)",
                p.proftpd().display()
            ),
        );
    }
    let err_file = p.install_dir.join("var/proftpd/start.err");
    if let Some(parent) = err_file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let err = std::fs::File::create(&err_file);
    let spawn = Command::new(p.proftpd())
        .stdout(Stdio::null())
        .stderr(match err {
            Ok(f) => Stdio::from(f),
            Err(_) => Stdio::null(),
        })
        .spawn();
    if spawn.is_err() {
        // parity: the start.err contents are printed AFTER the failure line
        let mut detail = String::new();
        if err_file.is_file() {
            detail.push_str(&format!("Contents of \"{}\":\n", err_file.display()));
            if let Ok(t) = std::fs::read_to_string(&err_file) {
                detail.push_str(&t);
            }
        }
        return ActionOutcome {
            code: 3,
            line: "proftpd could not be started".into(),
            detail,
            detail_after: true,
        };
    }
    thread::sleep(Duration::from_secs(1));
    // proftpd writes its own pidfile; if it has not appeared yet, accept a
    // live process without pidfile as started (parity with testrun fallback)
    let (running, pid) = is_running(&p.proftpd_pidfile());
    if running {
        ActionOutcome::new(0, format!("proftpd started at pid {pid}"))
    } else {
        ActionOutcome::new(0, "proftpd started")
    }
}

pub fn proftpd_stop(p: &ServicePaths) -> ActionOutcome {
    if !p.proftpd_pidfile().is_file() {
        return ActionOutcome::new(0, "proftpd not running");
    }
    let pid = read_pid(&p.proftpd_pidfile());
    if pid <= 0 {
        let _ = std::fs::remove_file(p.proftpd_pidfile());
        return ActionOutcome::new(0, "proftpd not running");
    }
    let (_, kill_out) = capture(Command::new("kill").arg(pid.to_string()));
    thread::sleep(Duration::from_secs(1));
    let _ = std::fs::remove_file(p.proftpd_pidfile());
    ActionOutcome {
        code: 0,
        line: "proftpd stopped".into(),
        detail: kill_out,
        detail_after: false,
    }
}

// ---------------------------------------------------------------------------
// Dispatchers
// ---------------------------------------------------------------------------

pub fn service_status(p: &ServicePaths, service: &str) -> Result<ActionOutcome, String> {
    match normalize_service(service) {
        "apache" => Ok(apache_status(p)),
        "mysql" => Ok(mysql_status(p)),
        "proftpd" => Ok(proftpd_status(p)),
        _ => Err(format!("unrecognized service {service}")),
    }
}

pub fn service_start(p: &ServicePaths, service: &str) -> Result<ActionOutcome, String> {
    match normalize_service(service) {
        "apache" => Ok(apache_start(p)),
        "mysql" => Ok(mysql_start(p)),
        "proftpd" => Ok(proftpd_start(p)),
        _ => Err(format!("unrecognized service {service}")),
    }
}

pub fn service_stop(p: &ServicePaths, service: &str) -> Result<ActionOutcome, String> {
    match normalize_service(service) {
        "apache" => Ok(apache_stop(p)),
        "mysql" => Ok(mysql_stop(p)),
        "proftpd" => Ok(proftpd_stop(p)),
        _ => Err(format!("unrecognized service {service}")),
    }
}

/// ctlscript.sh restart parity: stop (errors ignored) then start.
pub fn service_restart(
    p: &ServicePaths,
    service: &str,
) -> Result<(ActionOutcome, ActionOutcome), String> {
    let stop = service_stop(p, service)?;
    let start = service_start(p, service)?;
    Ok((stop, start))
}

// ---------------------------------------------------------------------------
// Status snapshots (machine readable)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ServiceStatus {
    pub name: &'static str,
    pub running: bool,
    pub pid: i32,
}

impl ServiceStatus {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("name", Json::s(self.name)),
            ("running", Json::b(self.running)),
            ("pid", Json::i(self.pid as i64)),
        ])
    }
}

fn status_of(pidfile: &Path, name: &'static str) -> ServiceStatus {
    let (running, pid) = is_running(pidfile);
    ServiceStatus { name, running, pid }
}

pub fn status_one(p: &ServicePaths, service: &str) -> Option<ServiceStatus> {
    match normalize_service(service) {
        "apache" => Some(status_of(&p.httpd_pidfile(), "apache")),
        "mysql" => Some(status_of(&p.mysql_pidfile(), "mysql")),
        "proftpd" => Some(status_of(&p.proftpd_pidfile(), "proftpd")),
        _ => None,
    }
}

/// All three services in ctlscript.sh order.
pub fn status_all(p: &ServicePaths) -> Vec<ServiceStatus> {
    SERVICE_ORDER
        .iter()
        .filter_map(|s| status_one(p, s))
        .collect()
}

// ---------------------------------------------------------------------------
// Log tailing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct LogTail {
    pub file: String,
    pub lines: Vec<String>,
    pub truncated: bool,
}

impl LogTail {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("file", Json::s(&self.file)),
            ("lines", Json::arr(self.lines.iter().map(Json::s).collect())),
            ("truncated", Json::b(self.truncated)),
        ])
    }
}

/// Log file candidates per service, in lookup order.
pub fn log_candidates(p: &ServicePaths, service: &str) -> Vec<PathBuf> {
    match normalize_service(service) {
        "apache" => vec![
            p.install_dir.join("logs/error_log"),
            p.install_dir.join("logs/access_log"),
        ],
        "mysql" => vec![p.mysql_log()],
        "proftpd" => vec![p.install_dir.join("var/proftpd/start.err")],
        _ => vec![],
    }
}

/// Tail the newest existing log of a service (last `max_lines` lines).
pub fn tail_log(p: &ServicePaths, service: &str, max_lines: usize) -> Result<LogTail, String> {
    let candidates = log_candidates(p, service);
    for f in &candidates {
        if !f.is_file() {
            continue;
        }
        let bytes = std::fs::read(f).map_err(|e| format!("cannot read {}: {e}", f.display()))?;
        let text = String::from_utf8_lossy(&bytes);
        let all: Vec<&str> = text.lines().collect();
        let start = all.len().saturating_sub(max_lines);
        return Ok(LogTail {
            file: f.display().to_string(),
            lines: all[start..].iter().map(|s| s.to_string()).collect(),
            truncated: start > 0,
        });
    }
    Err(format!(
        "no log file found for {service} (looked at {})",
        candidates
            .iter()
            .map(|c| c.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

// ---------------------------------------------------------------------------
// HTTP probe (raw std::net — verifies the web server actually serves)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub host: String,
    pub port: u16,
    pub path: String,
    pub connected: bool,
    pub status: u16,
    pub server: String,
    /// First bytes of the body (snippet).
    pub body: String,
    pub error: String,
}

impl ProbeResult {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("connected", Json::b(self.connected)),
            ("host", Json::s(&self.host)),
            ("port", Json::i(self.port as i64)),
            ("path", Json::s(&self.path)),
            ("status", Json::i(self.status as i64)),
            ("server", Json::s(&self.server)),
            ("body", Json::s(&self.body)),
            ("error", Json::s(&self.error)),
        ])
    }
}

/// One-shot `GET http://host:port/path` with connect timeout; returns the
/// status line, `Server:` header and a body snippet.
pub fn http_probe(host: &str, port: u16, path: &str, timeout_ms: u64) -> ProbeResult {
    let mut res = ProbeResult {
        host: host.to_string(),
        port,
        path: path.to_string(),
        connected: false,
        status: 0,
        server: String::new(),
        body: String::new(),
        error: String::new(),
    };
    let addrs = match (host, port).to_socket_addrs() {
        Ok(it) => it,
        Err(e) => {
            res.error = format!("cannot resolve {host}: {e}");
            return res;
        }
    };
    let timeout = Duration::from_millis(timeout_ms.max(1));
    for addr in addrs {
        let stream = TcpStream::connect_timeout(&addr, timeout);
        let mut stream = match stream {
            Ok(s) => s,
            Err(e) => {
                res.error = format!("connect {addr} failed: {e}");
                continue;
            }
        };
        res.connected = true;
        res.error.clear();
        let _ = stream.set_read_timeout(Some(Duration::from_millis(2000)));
        let req = format!(
            "GET {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: xampp-agent\r\nConnection: close\r\n\r\n"
        );
        if stream.write_all(req.as_bytes()).is_err() {
            res.error = "write failed".into();
            continue;
        }
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        let text = String::from_utf8_lossy(&buf);
        let (head, body) = match text.find("\r\n\r\n") {
            Some(i) => (&text[..i], &text[i + 4..]),
            None => (text.as_ref(), ""),
        };
        let mut head_lines = head.split("\r\n");
        if let Some(status_line) = head_lines.next() {
            // "HTTP/1.1 200 OK"
            if let Some(code_str) = status_line.split_whitespace().nth(1) {
                res.status = code_str.parse().unwrap_or(0);
            }
        }
        for line in head_lines {
            if let Some(v) = header_value(line, "server") {
                res.server = v;
            }
        }
        res.body = body.chars().take(400).collect();
        return res;
    }
    if res.error.is_empty() {
        res.error = format!("no address reachable for {host}:{port}");
    }
    res
}

fn header_value<'a>(line: &'a str, name: &str) -> Option<String> {
    let (k, v) = line.split_once(':')?;
    if k.trim().eq_ignore_ascii_case(name) {
        Some(v.trim().to_string())
    } else {
        None
    }
}

/// Is something listening on 127.0.0.1:port?
pub fn port_in_use(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_err()
}

// ---------------------------------------------------------------------------
// MariaDB one-shot query (bundled bin/mysql, socket transport)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct DbOutcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl DbOutcome {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("code", Json::i(self.code as i64)),
            ("ok", Json::b(self.code == 0)),
            ("stdout", Json::s(&self.stdout)),
            ("stderr", Json::s(&self.stderr)),
        ])
    }
}

/// Run `bin/mysql -u root -S <socket> [--batch] [-D db] -e <sql>` and capture
/// the result. `--batch` gives tab-separated, escape-safe output that agents
/// can parse reliably.
pub fn db_query(p: &ServicePaths, sql: &str, database: Option<&str>) -> Result<DbOutcome, String> {
    let mysql = p.mysql_client();
    if !mysql.is_file() {
        return Err(format!("mysql client not found at {}", mysql.display()));
    }
    let mut cmd = Command::new(&mysql);
    cmd.arg("-u").arg("root");
    cmd.arg("-S").arg(p.mysql_sock());
    cmd.arg("--batch");
    if let Some(db) = database {
        cmd.arg("-D").arg(db);
    }
    cmd.arg("-e").arg(sql);
    match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).output() {
        Ok(o) => Ok(DbOutcome {
            code: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        }),
        Err(e) => Err(format!("failed to run {}: {e}", mysql.display())),
    }
}

// ---------------------------------------------------------------------------
// Safe config reader (no traversal outside the install dir)
// ---------------------------------------------------------------------------

/// Read a file inside the install dir. `path` may be relative
/// (`etc/httpd.conf`) or absolute inside the install dir; `..` segments and
/// escapes are rejected. Output is capped to keep agent contexts small.
pub fn read_install_file(p: &ServicePaths, path: &str) -> Result<String, String> {
    let rel = path.trim_start_matches('/');
    if rel.is_empty() {
        return Err("empty path".into());
    }
    if rel.split(['/', '\\']).any(|c| c == "..") {
        return Err("path traversal rejected".into());
    }
    let full = p.install_dir.join(rel);
    let canon = full
        .canonicalize()
        .map_err(|e| format!("cannot open {}: {e}", full.display()))?;
    if !canon.starts_with(&p.install_dir) {
        return Err("path escapes the install directory".into());
    }
    if !canon.is_file() {
        return Err(format!("{} is not a regular file", canon.display()));
    }
    const CAP: usize = 1_000_000;
    let bytes =
        std::fs::read(&canon).map_err(|e| format!("cannot read {}: {e}", canon.display()))?;
    if bytes.len() > CAP {
        let mut text = String::from_utf8_lossy(&bytes[..CAP]).into_owned();
        text.push_str("\n... [truncated at 1000000 bytes]");
        Ok(text)
    } else {
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

// ---------------------------------------------------------------------------
// Doctor
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    /// Failures of non-critical checks do not flip the overall verdict.
    pub critical: bool,
    pub detail: String,
}

impl Check {
    fn new(name: &str, ok: bool, critical: bool, detail: impl Into<String>) -> Check {
        Check {
            name: name.to_string(),
            ok,
            critical,
            detail: detail.into(),
        }
    }

    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("name", Json::s(&self.name)),
            ("ok", Json::b(self.ok)),
            ("critical", Json::b(self.critical)),
            ("detail", Json::s(&self.detail)),
        ])
    }
}

fn find_in_path(bin: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(bin);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

/// Environment readiness checks for both runtime (serve) and build scenarios.
/// Overall verdict = all critical checks pass.
pub fn doctor(p: &ServicePaths) -> Vec<Check> {
    let mut checks = Vec::new();

    // runtime: install layout
    checks.push(Check::new(
        "install-dir",
        p.install_dir.is_dir(),
        true,
        p.install_dir.display().to_string(),
    ));
    for (name, bin) in [
        ("apache-binary", p.httpd()),
        ("mysql-binary", p.mysqld_safe()),
        ("proftpd-binary", p.proftpd()),
    ] {
        checks.push(Check::new(
            name,
            bin.is_file(),
            true,
            if bin.is_file() {
                bin.display().to_string()
            } else {
                format!("missing: {}", bin.display())
            },
        ));
    }
    for (name, cfg) in [
        ("apache-config", p.httpd_conf()),
        ("mysql-config", p.my_cnf()),
    ] {
        checks.push(Check::new(
            name,
            cfg.is_file(),
            true,
            if cfg.is_file() {
                cfg.display().to_string()
            } else {
                format!("missing: {}", cfg.display())
            },
        ));
    }

    // services
    for s in status_all(p) {
        checks.push(Check::new(
            &format!("service-{}", s.name),
            s.running,
            false,
            if s.running {
                format!("running (pid {})", s.pid)
            } else {
                "not running".to_string()
            },
        ));
    }

    // ports: expected pairings (80→apache, 3306→mysql, 21→proftpd)
    for (port, svc) in [(80u16, "apache"), (3306, "mysql"), (21, "proftpd")] {
        let in_use = port_in_use(port);
        let running = status_one(p, svc).map(|s| s.running).unwrap_or(false);
        let consistent = in_use == running;
        checks.push(Check::new(
            &format!("port-{port}"),
            consistent,
            false,
            if in_use {
                format!("listening ({svc} running)")
            } else {
                format!("free ({svc} not running)")
            },
        ));
    }

    // build toolchain (needed for `build` tool, not for runtime)
    for bin in ["gcc", "make", "tar", "gzip"] {
        let found = find_in_path(bin);
        checks.push(Check::new(
            &format!("toolchain-{bin}"),
            found.is_some(),
            false,
            found
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "not found in PATH".to_string()),
        ));
    }

    // build system root + tarball pools
    match crate::versions::find_root() {
        Some(root) => checks.push(Check::new("build-root", true, false, root.display().to_string())),
        None => checks.push(Check::new(
            "build-root",
            false,
            false,
            "build system root not found (set BITNAMI_ROOT or run from the workspace; only needed for builds)",
        )),
    }
    let tarballs = std::env::var_os("BITNAMI_TARBALLS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/tarballs"));
    let count = std::fs::read_dir(&tarballs)
        .map(|it| {
            it.flatten()
                .filter(|e| {
                    let n = e.file_name();
                    let n = n.to_string_lossy();
                    n.ends_with(".tar.gz")
                        || n.ends_with(".tgz")
                        || n.ends_with(".tar.bz2")
                        || n.ends_with(".tar.xz")
                })
                .count()
        })
        .unwrap_or(0);
    checks.push(Check::new(
        "tarballs-dir",
        tarballs.is_dir(),
        false,
        format!("{} ({} tarballs)", tarballs.display(), count),
    ));
    let base = std::env::var_os("BITNAMI_BASE_TARBALLS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/base-tarballs"));
    checks.push(Check::new(
        "base-tarballs-dir",
        base.is_dir(),
        false,
        base.display().to_string(),
    ));

    checks
}

// ---------------------------------------------------------------------------
// Non-fatal base tarball resolution
// ---------------------------------------------------------------------------

/// `resolve_base_tarball` without the Tcl fatal error: returns None instead
/// of exiting the process, so agents can report a clean error.
pub fn base_tarball_safe(
    root: &Path,
    base_name_for_platform: &str,
    php_id: &str,
    target_platform: &str,
) -> Option<String> {
    match php_id {
        // linux64XamppInstaller85/86Stack set the base tarball directly
        "85" => Some(format!("xampp85-{target_platform}")),
        "86" => Some(format!("xampp86-{target_platform}")),
        _ => {
            let ini = crate::ini::Ini::from_file(&root.join("metadata/versions/base_tarballs.ini"))
                .ok()?;
            let platform_key = crate::stacks_xampp::target_platform_platform_key(target_platform);
            let specific = ini.get(base_name_for_platform, target_platform, "null");
            let default = ini.get(base_name_for_platform, "default", "null");
            if specific != "null" {
                Some(specific.replace("@@target@@", platform_key))
            } else if default != "null" {
                Some(default.replace("@@target@@", platform_key))
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("xampp-agent-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn normalize_service_aliases() {
        assert_eq!(normalize_service("mariadb"), "mysql");
        assert_eq!(normalize_service("ftp"), "proftpd");
        assert_eq!(normalize_service("apache"), "apache");
        assert!(is_known_service("mariadb"));
        assert!(!is_known_service("nginx"));
    }

    #[test]
    fn read_pid_parity() {
        let d = temp_dir("pid");
        let f = d.join("x.pid");
        assert_eq!(read_pid(&f), 0); // missing
        std::fs::write(&f, "123\n").unwrap();
        assert_eq!(read_pid(&f), 123);
        std::fs::write(&f, "not-a-pid").unwrap();
        assert_eq!(read_pid(&f), 0);
        assert!(!pid_alive(0));
        assert!(!pid_alive(-1));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn service_paths_layout() {
        let p = ServicePaths {
            install_dir: PathBuf::from("/opt/lampp"),
        };
        assert_eq!(p.httpd(), PathBuf::from("/opt/lampp/bin/httpd"));
        assert_eq!(
            p.httpd_pidfile(),
            PathBuf::from("/opt/lampp/logs/httpd.pid")
        );
        assert_eq!(
            p.mysql_pidfile(),
            PathBuf::from("/opt/lampp/var/mysql/mysqld.pid")
        );
        assert_eq!(
            p.proftpd_pidfile(),
            PathBuf::from("/opt/lampp/var/proftpd.pid")
        );
    }

    #[test]
    fn status_snapshot_json() {
        let d = temp_dir("status");
        let mut p = ServicePaths::new();
        p.install_dir = d.clone();
        let all = status_all(&p);
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].name, "apache");
        assert!(!all[0].running);
        let j = all[0].to_json();
        assert_eq!(j.get("name").unwrap().as_str(), Some("apache"));
        assert_eq!(j.get("running").unwrap().as_bool(), Some(false));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn tail_log_takes_last_lines() {
        let d = temp_dir("log");
        let mut p = ServicePaths::new();
        p.install_dir = d.clone();
        std::fs::create_dir_all(d.join("var/proftpd")).unwrap();
        let mut content = String::new();
        for i in 1..=10 {
            content.push_str(&format!("line{i}\n"));
        }
        std::fs::write(d.join("var/proftpd/start.err"), &content).unwrap();
        let t = tail_log(&p, "proftpd", 3).unwrap();
        assert_eq!(t.lines, vec!["line8", "line9", "line10"]);
        assert!(t.truncated);
        assert!(tail_log(&p, "apache", 3).is_err()); // no apache logs
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn http_probe_against_local_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let n = sock.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let ok = req.starts_with("GET / HTTP/1.0");
            let body = if ok { "hello from xampp" } else { "bad" };
            let resp = "HTTP/1.1 200 OK\r\nServer: TestServer\r\nContent-Length: ".to_string()
                + &body.len().to_string()
                + "\r\n\r\n"
                + body;
            let _ = sock.write_all(resp.as_bytes());
        });
        let res = http_probe("127.0.0.1", port, "/", 2000);
        handle.join().unwrap();
        assert!(res.connected, "error: {}", res.error);
        assert_eq!(res.status, 200);
        assert_eq!(res.server, "TestServer");
        assert_eq!(res.body, "hello from xampp");
        let j = res.to_json();
        assert_eq!(j.get("status").unwrap().as_i64(), Some(200));
    }

    #[test]
    fn http_probe_connection_refused() {
        // port 1 is virtually never open in the sandbox
        let res = http_probe("127.0.0.1", 1, "/", 300);
        assert!(!res.connected);
        assert!(!res.error.is_empty());
    }

    #[test]
    fn port_in_use_detects_bound_listener() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        assert!(port_in_use(port));
        drop(l);
        // the freed port may be reused by the OS for other tests; only assert
        // that binding an ephemeral port reports "free" semantics indirectly.
    }

    #[test]
    fn read_install_file_safety() {
        let d = temp_dir("read");
        let mut p = ServicePaths::new();
        p.install_dir = d.clone();
        std::fs::create_dir_all(d.join("etc")).unwrap();
        std::fs::write(d.join("etc/test.conf"), "key=value\n").unwrap();
        assert_eq!(
            read_install_file(&p, "etc/test.conf").unwrap(),
            "key=value\n"
        );
        assert_eq!(
            read_install_file(&p, "/etc/test.conf").unwrap(),
            "key=value\n"
        );
        assert!(read_install_file(&p, "../outside").is_err());
        assert!(read_install_file(&p, "etc/../../etc/passwd").is_err());
        assert!(read_install_file(&p, "etc/missing.conf").is_err());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn doctor_reports_critical_layout() {
        let d = temp_dir("doctor");
        let mut p = ServicePaths::new();
        p.install_dir = d.clone();
        // empty install dir: critical checks must fail
        let checks = doctor(&p);
        let critical_failed = checks.iter().filter(|c| c.critical).any(|c| !c.ok);
        assert!(critical_failed);
        let j: Vec<Json> = checks.iter().map(|c| c.to_json()).collect();
        assert!(j
            .iter()
            .any(|c| c.get("name").unwrap().as_str() == Some("install-dir")));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn base_tarball_safe_85_86_overrides() {
        // 85/86 are class overrides; no ini needed
        assert_eq!(
            base_tarball_safe(
                Path::new("/nonexistent"),
                "XamppInstaller85Stack",
                "85",
                "linux-x64"
            ),
            Some("xampp85-linux-x64".to_string())
        );
        assert_eq!(
            base_tarball_safe(
                Path::new("/nonexistent"),
                "XamppInstaller86Stack",
                "86",
                "linux-x64"
            ),
            Some("xampp86-linux-x64".to_string())
        );
        // 82 needs the ini; a missing root yields None instead of exiting
        assert_eq!(
            base_tarball_safe(
                Path::new("/nonexistent"),
                "XamppInstaller82Stack",
                "82",
                "linux-x64"
            ),
            None
        );
    }

    #[test]
    fn outcome_json_shape() {
        let o = ActionOutcome::new(3, "httpd could not be started");
        let j = o.to_json();
        assert_eq!(j.get("code").unwrap().as_i64(), Some(3));
        assert_eq!(j.get("ok").unwrap().as_bool(), Some(false));
    }
}
