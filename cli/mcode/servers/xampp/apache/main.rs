//! httpd — the Apache-style web server of the XAMPP lab stack, pure Rust.
//!
//!   static files   htdocs/ with mime types, index resolution, directory
//!                  listings, 404/403 — Apache habits, small surface
//!   PHP            .php files run through the `lampp-php` interpreter
//!                  (php.rs) with $_GET/$_POST/$_SERVER/$_SESSION and a
//!                  mysqli_* family that talks to the lab's mysqld console
//!   phpMyAdmin     /phpmyadmin — databases/tables browse + SQL runner,
//!                  rendered server-side, backed by the same console
//!   control        /__lampp/sql (POST {"sql":..,"use":..}) and
//!                  /__lampp/status for the controller and the sec tools
//!   logs           Common Log Format access log + stderr error log
//!
//! Lab conventions: binds loopback only, no TLS, no .htaccess, no CGI.

mod php;

use php::{parse_urlencoded, DbLinks, RunCtx, Sessions, Val};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const SERVER_TOKEN: &str = "Apache/2.4.58 (Unix) lampp/8.2.12";
const MAX_HEAD: usize = 32 * 1024;
const MAX_BODY: usize = 10 * 1024 * 1024;
const HEAD_TIMEOUT_SECS: u64 = 30;

struct Cfg {
    htdocs: PathBuf,
    logdir: PathBuf,
    mysql_console: String,
}

struct Request {
    method: String,
    path: String,
    query: String,
    version: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Response {
    fn new(status: u16) -> Response {
        Response { status, headers: Vec::new(), body: Vec::new() }
    }

    fn html(status: u16, body: &str) -> Response {
        let mut r = Response::new(status);
        r.headers.push(("Content-Type".into(), "text/html; charset=UTF-8".into()));
        r.body = body.as_bytes().to_vec();
        r
    }

    fn json(status: u16, body: &str) -> Response {
        let mut r = Response::new(status);
        r.headers.push(("Content-Type".into(), "application/json".into()));
        r.body = body.as_bytes().to_vec();
        r
    }

    fn text(status: u16, body: &str) -> Response {
        let mut r = Response::new(status);
        r.headers.push(("Content-Type".into(), "text/plain; charset=UTF-8".into()));
        r.body = body.as_bytes().to_vec();
        r
    }
}

fn status_text(code: u16) -> &'static str {
    match code {
        200 => "OK",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        500 => "Internal Server Error",
        _ => "OK",
    }
}

fn mime_of(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" => "application/javascript",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "txt" | "log" | "md" => "text/plain",
        "xml" => "application/xml",
        "pdf" => "application/pdf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "php" | "phtml" => "text/html",
        _ => "application/octet-stream",
    }
}

fn main() {
    let mut listen = "127.0.0.1:8080".to_string();
    let mut htdocs = default_htdocs();
    let mut logdir = default_logdir();
    let mut mysql_console = "127.0.0.1:33061".to_string();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--listen" => {
                i += 1;
                listen = args.get(i).cloned().unwrap_or(listen);
            }
            "--htdocs" => {
                i += 1;
                htdocs = PathBuf::from(args.get(i).cloned().unwrap_or_default());
            }
            "--logdir" => {
                i += 1;
                logdir = PathBuf::from(args.get(i).cloned().unwrap_or_default());
            }
            "--mysql-console" => {
                i += 1;
                mysql_console = args.get(i).cloned().unwrap_or(mysql_console);
            }
            "-h" | "--help" => {
                println!(
                    "httpd — the XAMPP lab web server (Apache-style)\n\
                     --listen ADDR     bind address (default 127.0.0.1:8080)\n\
                     --htdocs DIR      document root (default ~/.local/share/mcode/xampp/htdocs)\n\
                     --logdir DIR      access log directory (default ~/.local/state/mcode/xampp)\n\
                     --mysql-console A JSON console of the lab mysqld (default 127.0.0.1:33061)"
                );
                return;
            }
            other => {
                eprintln!("httpd: unknown argument {other:?}");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    let _ = std::fs::create_dir_all(&htdocs);
    let _ = std::fs::create_dir_all(&logdir);

    let cfg = Arc::new(Cfg { htdocs, logdir, mysql_console });
    let sessions: Sessions = Arc::new(Mutex::new(BTreeMap::new()));

    let listener = match TcpListener::bind(&listen) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("httpd: bind {listen} failed: {e}");
            std::process::exit(1);
        }
    };
    eprintln!("httpd: {SERVER_TOKEN} ready on http://{listen} (docroot {})", cfg.htdocs_display());
    let conns = Arc::new(AtomicU64::new(0));
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            let cfg = Arc::clone(&cfg);
            let sessions = Arc::clone(&sessions);
            let conns = Arc::clone(&conns);
            let n = conns.fetch_add(1, Ordering::Relaxed);
            std::thread::spawn(move || {
                serve_connection(s, &cfg, &sessions, n);
                conns.fetch_sub(1, Ordering::Relaxed);
            });
        }
    }
}

impl Cfg {
    fn htdocs_display(&self) -> String {
        self.htdocs.display().to_string()
    }
}

fn default_htdocs() -> PathBuf {
    if let Ok(x) = std::env::var("XAMPP_HTDOCS") {
        return PathBuf::from(x);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/mcode/xampp/htdocs")
}

fn default_logdir() -> PathBuf {
    if let Ok(x) = std::env::var("XAMPP_LOGDIR") {
        return PathBuf::from(x);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/state/mcode/xampp")
}

// ================================================================ HTTP core

fn serve_connection(stream: TcpStream, cfg: &Cfg, sessions: &Sessions, conn_no: u64) {
    stream.set_nodelay(true).ok();
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(HEAD_TIMEOUT_SECS)))
        .ok();
    let peer = stream
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".into());
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut writer = stream;

    loop {
        let req = match read_request(&mut reader, &mut writer) {
            Some(r) => r,
            None => return,
        };

        let keep_alive = req
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("connection"))
            .map(|(_, v)| !v.eq_ignore_ascii_case("close"))
            .unwrap_or(req.version != "HTTP/1.0");

        let started = now_http_date();
        let resp = route(&req, cfg, sessions);
        let wrote = resp.body.len();

        let mut head = format!(
            "HTTP/1.1 {} {}\r\nServer: {}\r\nDate: {}\r\n",
            resp.status,
            status_text(resp.status),
            SERVER_TOKEN,
            started
        );
        for (k, v) in &resp.headers {
            head.push_str(&format!("{k}: {v}\r\n"));
        }
        head.push_str(&format!("Content-Length: {}\r\n", resp.body.len()));
        head.push_str(if keep_alive {
            "Connection: keep-alive\r\n"
        } else {
            "Connection: close\r\n"
        });
        head.push_str("\r\n");
        if writer.write_all(head.as_bytes()).is_err() {
            return;
        }
        if req.method != "HEAD" && writer.write_all(&resp.body).is_err() {
            return;
        }
        if writer.flush().is_err() {
            return;
        }
        access_log(cfg, &peer, &req, resp.status, wrote, conn_no);
        if !keep_alive {
            return;
        }
    }
}

fn read_request(reader: &mut BufReader<TcpStream>, writer: &mut TcpStream) -> Option<Request> {
    // request line
    let mut line = String::new();
    if reader.read_line(&mut line).ok()? == 0 {
        return None;
    }
    let line = line.trim_end().to_string();
    if line.is_empty() {
        return None;
    }
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_uppercase();
    let target = parts.next()?.to_string();
    let version = parts.next().unwrap_or("HTTP/1.1").to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.clone(), String::new()),
    };

    // headers
    let mut headers = Vec::new();
    let mut total = line.len();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).ok()? == 0 {
            return None;
        }
        total += h.len();
        if total > MAX_HEAD {
            return None;
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }

    // body
    let mut body = Vec::new();
    if let Some((_, v)) = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
    {
        let n: usize = v.parse().unwrap_or(0);
        if n > MAX_BODY {
            let r = Response::text(413, "413 Payload Too Large");
            let head = format!(
                "HTTP/1.1 413 {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                status_text(413),
                r.body.len()
            );
            let _ = writer.write_all(head.as_bytes());
            let _ = writer.write_all(&r.body);
            return None;
        }
        body.resize(n, 0);
        if n > 0 {
            reader.read_exact(&mut body).ok()?;
        }
    }

    Some(Request { method, path, query, version, headers, body })
}

// ================================================================ routing

fn route(req: &Request, cfg: &Cfg, sessions: &Sessions) -> Response {
    let path = php::urldecode(&req.path);

    // control endpoints (used by the lampp controller, sec_xampp and curl)
    if path == "/__lampp/sql" {
        return control_sql(req, cfg);
    }
    if path == "/__lampp/status" {
        return control_status(cfg);
    }
    if path == "/__lampp/health" {
        return Response::json(200, "{\"ok\":true,\"server\":\"lampp-httpd\"}");
    }
    if path == "/phpmyadmin" || path.starts_with("/phpmyadmin/") {
        return phpmyadmin(req, cfg, &path);
    }

    // static files + PHP under htdocs
    serve_docroot(req, cfg, sessions, &path)
}

fn safe_join(docroot: &Path, sub: &str) -> Option<PathBuf> {
    // reject traversal before it happens (Apache returns 403 for `..` outside)
    let mut clean = PathBuf::new();
    for comp in Path::new(sub).components() {
        match comp {
            std::path::Component::Normal(c) => clean.push(c),
            std::path::Component::CurDir => {}
            // RootDir/Prefix start the URL; only the normal parts matter.
            // ParentDir cannot appear for a real component listing unless the
            // client encoded one — reject those outright.
            std::path::Component::ParentDir => return None,
            _ => continue,
        }
    }
    Some(docroot.join(clean))
}

fn serve_docroot(req: &Request, cfg: &Cfg, sessions: &Sessions, path: &str) -> Response {
    let full = match safe_join(&cfg.htdocs, path) {
        Some(p) => p,
        None => return Response::text(403, "403 Forbidden\n"),
    };

    if full.is_dir() {
        // index resolution: index.php then index.html
        let index_php = full.join("index.php");
        let index_html = full.join("index.html");
        if index_php.is_file() {
            return run_php(req, cfg, sessions, &index_php, path);
        }
        if index_html.is_file() {
            return send_static(&index_html);
        }
        return dir_listing(cfg, &full, path);
    }

    if !full.is_file() {
        return Response::html(
            404,
            "<!DOCTYPE HTML PUBLIC \"-//IETF//DTD HTML 2.0//EN\"><html><head><title>404 Not Found</title></head><body><h1>Not Found</h1><p>The requested URL was not found on this server.</p><hr><address>lampp-httpd at local</address></body></html>",
        );
    }

    let is_php = full
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e == "php" || e == "phtml")
        .unwrap_or(false);
    if is_php {
        return run_php(req, cfg, sessions, &full, path);
    }
    send_static(&full)
}

fn send_static(path: &Path) -> Response {
    match std::fs::read(path) {
        Ok(bytes) => {
            let mut r = Response::new(200);
            r.headers.push(("Content-Type".into(), mime_of(path).into()));
            r.headers
                .push(("Accept-Ranges".into(), "bytes".into()));
            r.body = bytes;
            r
        }
        Err(_) => Response::text(403, "403 Forbidden\n"),
    }
}

fn dir_listing(cfg: &Cfg, full: &Path, url_path: &str) -> Response {
    let mut rows = String::new();
    if let Ok(entries) = std::fs::read_dir(full) {
        let mut names: Vec<String> = entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        names.sort();
        for name in names {
            let slash = full.join(&name).is_dir();
            rows.push_str(&format!(
                "<tr><td><a href=\"{}/{name}{}\">{name}{}</a></td></tr>",
                url_path.trim_end_matches('/'),
                if slash { "/" } else { "" },
                if slash { "/" } else { "" }
            ));
        }
    }
    Response::html(
        200,
        &format!(
            "<html><head><title>Index of {url_path}</title></head><body><h1>Index of {url_path}</h1><hr><table>{rows}</table><hr><address>lampp-httpd at local</address></body></html>"
        ),
    )
    .tap_cfg(cfg)
}

trait Tap {
    fn tap_cfg(self, cfg: &Cfg) -> Response;
}
impl Tap for Response {
    fn tap_cfg(self, cfg: &Cfg) -> Response {
        let _ = cfg;
        self
    }
}

// ================================================================ PHP

fn run_php(req: &Request, cfg: &Cfg, sessions: &Sessions, script: &Path, url_path: &str) -> Response {
    let source = match std::fs::read_to_string(script) {
        Ok(s) => s,
        Err(e) => return Response::text(500, &format!("PHP open error: {e}\n")),
    };

    // --- superglobals ---
    let mut globals: BTreeMap<String, Val> = BTreeMap::new();
    let get = parse_urlencoded(&req.query);
    globals.insert("_GET".into(), get.clone());

    let content_type = req
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let post = if req.method == "POST"
        && (content_type.contains("application/x-www-form-urlencoded") || content_type.is_empty())
    {
        parse_urlencoded(&String::from_utf8_lossy(&req.body))
    } else {
        Val::Arr(vec![])
    };
    globals.insert("_POST".into(), post.clone());

    let mut merged = Vec::new();
    if let Val::Arr(a) = &get {
        merged.extend(a.iter().cloned());
    }
    if let Val::Arr(a) = &post {
        merged.extend(a.iter().cloned());
    }
    if let Some(cookie_v) = cookie_header(&req.headers) {
        if let Val::Arr(a) = parse_urlencoded(&cookie_v.replace("; ", "&")) {
            merged.extend(a.iter().cloned());
        }
    }
    globals.insert("_REQUEST".into(), Val::Arr(merged));

    let mut server = Vec::new();
    server.push((Val::Str("REQUEST_METHOD".into()), Val::Str(req.method.clone())));
    server.push((Val::Str("QUERY_STRING".into()), Val::Str(req.query.clone())));
    server.push((Val::Str("REQUEST_URI".into()), Val::Str(format!("{}{}", req.path, if req.query.is_empty() { String::new() } else { format!("?{}", req.query) }))));
    server.push((Val::Str("SCRIPT_NAME".into()), Val::Str(url_path.to_string())));
    server.push((Val::Str("PHP_SELF".into()), Val::Str(url_path.to_string())));
    server.push((Val::Str("SCRIPT_FILENAME".into()), Val::Str(script.display().to_string())));
    server.push((Val::Str("SERVER_PROTOCOL".into()), Val::Str("HTTP/1.1".into())));
    server.push((Val::Str("SERVER_SOFTWARE".into()), Val::Str(SERVER_TOKEN.into())));
    server.push((Val::Str("SERVER_NAME".into()), Val::Str("localhost".into())));
    server.push((Val::Str("SERVER_PORT".into()), Val::Str("8080".into())));
    server.push((Val::Str("REMOTE_ADDR".into()), Val::Str("127.0.0.1".into())));
    server.push((Val::Str("DOCUMENT_ROOT".into()), Val::Str(cfg.htdocs.display().to_string())));
    server.push((Val::Str("REQUEST_TIME".into()), Val::Int(unix_secs() as i64)));
    for (k, v) in &req.headers {
        let name = format!(
            "HTTP_{}",
            k.to_uppercase().replace('-', "_")
        );
        if name != "HTTP_CONTENT_TYPE" && name != "HTTP_CONTENT_LENGTH" {
            server.push((Val::Str(name), Val::Str(v.clone())));
        }
    }
    server.push((Val::Str("CONTENT_TYPE".into()), Val::Str(content_type.clone())));
    server.push((Val::Str("CONTENT_LENGTH".into()), Val::Str(req.body.len().to_string())));
    globals.insert("_SERVER".into(), Val::Arr(server));
    globals.insert("_FILES".into(), Val::Arr(vec![]));
    globals.insert("__raw_body".into(), Val::Str(String::from_utf8_lossy(&req.body).to_string()));

    // cookies
    if let Some(cookie_v) = cookie_header(&req.headers) {
        globals.insert("_COOKIE".into(), parse_urlencoded(&cookie_v.replace("; ", "&")));
    } else {
        globals.insert("_COOKIE".into(), Val::Arr(vec![]));
    }

    // --- PHP run ---
    let docroot_str = cfg.htdocs.display().to_string();
    let mut db = DbLinks::new(cfg.mysql_console.clone());
    // resume the session when the client presents a PHPSESSID the store knows;
    // an unknown id falls through and session_start() issues a fresh one
    let mut session_id: Option<String> = None;
    if let Val::Arr(items) = &globals["_COOKIE"] {
        if let Some((_, v)) = items.iter().find(|(k, _)| k.key_text() == "PHPSESSID") {
            let sid = v.to_display();
            if !sid.is_empty() && sessions.lock().unwrap().contains_key(&sid) {
                session_id = Some(sid);
            }
        }
    }
    let mut set_cookies: Vec<String> = Vec::new();
    let mut headers: Vec<(String, String)> = Vec::new();
    let mut status: u16 = 200;
    let mut fatal_msg: Option<String> = None;
    let mut interp_output = String::new();
    {
        let mut ctx = RunCtx {
            docroot: &docroot_str,
            script_path: script.display().to_string(),
            sessions,
            session_id: &mut session_id,
            set_cookies: &mut set_cookies,
            headers: &mut headers,
            status: &mut status,
            db: &mut db,
            depth: 0,
        };
        let interp = php::run_script(&source, globals, &mut ctx);

        // session write-back
        if let Some(sid) = session_id.clone() {
            let mut store = sessions.lock().unwrap();
            let entry = store.entry(sid).or_default();
            entry.clear();
            for (k, v) in &interp.globals {
                if k == "_SESSION" {
                    if let Val::Arr(items) = v {
                        for (ik, iv) in items {
                            entry.insert(ik.key_text(), iv.clone());
                        }
                    }
                }
            }
        }
        fatal_msg = interp.fatal;
        interp_output = interp.output;
    }

    // --- response assembly ---
    let mut resp = Response::new(status);
    let mut ctype_set = false;
    for (k, v) in &headers {
        if k.eq_ignore_ascii_case("content-type") {
            resp.headers.push(("Content-Type".into(), v.clone()));
            ctype_set = true;
        } else {
            resp.headers.push((k.clone(), v.clone()));
        }
    }
    for ck in &set_cookies {
        resp.headers.push(("Set-Cookie".into(), ck.clone()));
    }
    if !ctype_set {
        resp.headers
            .push(("Content-Type".into(), "text/html; charset=UTF-8".into()));
    }
    let mut body = interp_output;
    if let Some(f) = fatal_msg {
        body.push('\n');
        body.push_str(&f);
    }
    resp.body = body.into_bytes();
    resp
}

fn cookie_header(headers: &[(String, String)]) -> Option<String> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("cookie"))
        .map(|(_, v)| v.clone())
}

fn unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn now_http_date() -> String {
    // RFC 7231 date, UTC
    let secs = unix_secs();
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let wd = ((days + 4) % 7) as usize; // epoch was Thursday
    let wdays = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    let z = days as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mth = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if mth <= 2 { y + 1 } else { y };
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{wd}, {d:02} {m} {year:04} {h:02}:{m:02}:{s:02} GMT",
        wd = wdays[wd],
        m = months[(mth - 1) as usize]
    )
}

// ================================================================ control + pma

fn control_sql(req: &Request, cfg: &Cfg) -> Response {
    if req.method != "POST" {
        return Response::json(405, "{\"ok\":false,\"error\":\"POST required\"}");
    }
    let body = String::from_utf8_lossy(&req.body).to_string();
    let sql = json_str_field(&body, "sql").unwrap_or_default();
    let use_db = json_str_field(&body, "use");
    let _ = cfg;
    match sql_console(&cfg.mysql_console, &sql, use_db.as_deref()) {
        Ok(resp) => Response::json(200, &resp),
        Err(e) => Response::json(200, &format!("{{\"ok\":false,\"error\":{}}}", php::json_quote(&e))),
    }
}

fn control_status(cfg: &Cfg) -> Response {
    let up = std::net::TcpStream::connect(&cfg.mysql_console).is_ok();
    Response::json(
        200,
        &format!(
            "{{\"ok\":true,\"server\":\"{SERVER_TOKEN}\",\"docroot\":{},\"mysql_console\":{},\"mysql_console_up\":{},\"php\":\"7.2.12-lampp\"}}",
            php::json_quote(&cfg.htdocs_display()),
            php::json_quote(&cfg.mysql_console),
            up
        ),
    )
}

/// Tiny JSON-line console client (mirrors the one in lampp / sec_xampp).
pub fn sql_console(addr: &str, sql: &str, use_db: Option<&str>) -> Result<String, String> {
    use std::io::BufRead;
    let mut s = std::net::TcpStream::connect(addr).map_err(|e| e.to_string())?;
    let mut req = format!("{{\"sql\":{}}}", php::json_quote(sql));
    if let Some(db) = use_db {
        req = format!(
            "{{\"sql\":{},\"use\":{}}}",
            php::json_quote(sql),
            php::json_quote(db)
        );
    }
    req.push('\n');
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut reader = std::io::BufReader::new(s);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(line.trim().to_string())
}

fn json_str_field(req: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let start = req.find(&pat)? + pat.len();
    let rest = req[start..].trim_start();
    let colon = rest.find(':')? + 1;
    let rest = rest[colon..].trim_start();
    if !rest.starts_with('"') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut val = String::new();
    let mut i = 1usize;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '\\' && i + 1 < bytes.len() {
            let n = bytes[i + 1] as char;
            match n {
                'n' => val.push('\n'),
                'r' => val.push('\r'),
                't' => val.push('\t'),
                'u' => {
                    if i + 5 < bytes.len() {
                        if let Ok(cp) = u32::from_str_radix(&rest[i + 2..i + 6], 16) {
                            if let Some(ch) = char::from_u32(cp) {
                                val.push(ch);
                            }
                        }
                        i += 4;
                    }
                }
                other => val.push(other),
            }
            i += 2;
            continue;
        }
        if c == '"' {
            return Some(val);
        }
        val.push(c);
        i += 1;
    }
    None
}

// ---- phpMyAdmin-lite ----

fn pma_query(cfg: &Cfg, sql: &str, db: Option<&str>) -> Result<(Vec<String>, Vec<Vec<Option<String>>>, String), String> {
    let resp = sql_console(&cfg.mysql_console, sql, db)?;
    let ok = resp.contains("\"ok\":true");
    if !ok {
        let err = json_str_field(&resp, "error").unwrap_or_else(|| "unknown error".into());
        return Err(err);
    }
    let columns = json_array_strings(&resp, "columns").unwrap_or_default();
    let rows = json_array_rows(&resp, "rows").unwrap_or_default();
    Ok((columns, rows, String::new()))
}

fn json_array_strings(resp: &str, key: &str) -> Option<Vec<String>> {
    let pat = format!("\"{key}\":");
    let start = resp.find(&pat)? + pat.len();
    let rest = &resp[start..];
    let open = rest.find('[')? + 1;
    let close = rest[open..].find(']')? + open;
    let inner = &rest[open..close];
    let mut out = Vec::new();
    let mut i = 0usize;
    let b = inner.as_bytes();
    while i < b.len() {
        if b[i] == b'"' {
            let s = json_str_field(&format!("\"x\":{}", &inner[i..]), "x")?;
            out.push(s);
            // skip past this string: naive scan for the closing quote handled by
            // json_str_field reading exactly one string; advance manually
            let mut j = i + 1;
            while j < b.len() {
                if b[j] == b'\\' {
                    j += 2;
                    continue;
                }
                if b[j] == b'"' {
                    break;
                }
                j += 1;
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    Some(out)
}

fn json_array_rows(resp: &str, key: &str) -> Option<Vec<Vec<Option<String>>>> {
    let pat = format!("\"{key}\":");
    let start = resp.find(&pat)? + pat.len();
    let rest = &resp[start..];
    let open = rest.find('[')? + 1;
    // find the matching close bracket of the outer array
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    let b = rest.as_bytes();
    let mut end = b.len();
    for (i, c) in b.iter().enumerate().skip(open.saturating_sub(1).min(b.len() - 1)) {
        if in_str {
            if esc {
                esc = false;
            } else if *c == b'\\' {
                esc = true;
            } else if *c == b'"' {
                in_str = false;
            }
            continue;
        }
        match *c {
            b'"' => in_str = true,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    end = i;
                    break;
                }
            }
            _ => {}
        }
    }
    let inner = &rest[open..end];
    let mut rows = Vec::new();
    // split rows on top-level commas
    let mut row_texts: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut cur = String::new();
    let mut in_str = false;
    let mut esc = false;
    for c in inner.chars() {
        if in_str {
            cur.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                cur.push(c);
            }
            '[' => {
                depth += 1;
                cur.push(c);
            }
            ']' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                row_texts.push(cur.clone());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        row_texts.push(cur);
    }
    for rt in row_texts {
        let cells = json_array_strings(&format!("{{\"x\":{rt}}}"), "x").unwrap_or_default();
        let row = cells.into_iter().map(Some).collect();
        rows.push(row);
    }
    Some(rows)
}

fn esc_html(s: &str) -> String {
    let mut res = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => res.push_str("&amp;"),
            '<' => res.push_str("&lt;"),
            '>' => res.push_str("&gt;"),
            '"' => res.push_str("&quot;"),
            c => res.push(c),
        }
    }
    res
}

fn phpmyadmin(req: &Request, cfg: &Cfg, path: &str) -> Response {
    if path != "/phpmyadmin" && path != "/phpmyadmin/" && path != "/phpmyadmin/index.php" {
        // phpMyAdmin assets are not shipped: any deep path lands on the front page
    }
    let qs = parse_urlencoded(&req.query);
    let get = |k: &str| -> String {
        match &qs {
            Val::Arr(items) => items
                .iter()
                .find(|(ik, _)| ik.key_text() == k)
                .map(|(_, v)| v.to_display())
                .unwrap_or_default(),
            _ => String::new(),
        }
    };

    // POST: run SQL from the box
    let mut sql_result: Option<Result<(Vec<String>, Vec<Vec<Option<String>>>), String>> = None;
    let mut posted_sql = String::new();
    if req.method == "POST" {
        let body = String::from_utf8_lossy(&req.body).to_string();
        let form = parse_urlencoded(&body);
        if let Val::Arr(items) = &form {
            for (k, v) in items {
                if k.key_text() == "sql" {
                    posted_sql = v.to_display();
                }
            }
        }
        if !posted_sql.is_empty() {
            let db = {
                let d = get("db");
                if d.is_empty() {
                    None
                } else {
                    Some(d)
                }
            };
            sql_result = Some(pma_query(cfg, &posted_sql, db.as_deref()).map(|(c, r, _)| (c, r)));
        }
    }

    let db = get("db");
    let table = get("table");

    let mut page = String::from(
        "<!DOCTYPE html><html><head><title>phpMyAdmin (lampp)</title><style>",
    );
    page.push_str(
        "body{font:13px/1.4 Verdana,Arial,sans-serif;margin:0;background:#f3f3f3;color:#333}",
    );
    page.push_str(
        "#body{margin:0;padding:0}#top{background:#ddd;padding:8px 16px;border-bottom:1px solid #ccc;display:flex;gap:16px;align-items:center}",
    );
    page.push_str(".logo{color:#ff6600;font-weight:bold;font-size:18px}#main{padding:16px}table.data{border-collapse:collapse;background:#fff}table.data td,table.data th{border:1px solid #ccc;padding:4px 10px;font-size:12px}table.data th{background:#eee}a{color:#00c}nav{font-size:12px}nav a{margin-right:8px}.err{color:#c00;background:#fee;padding:8px;border:1px solid #caa}textarea{width:100%;height:90px;font-family:monospace}");
    page.push_str("</style></head><body><div id=\"top\"><span class=\"logo\">phpMyAdmin</span><span>lampp lab</span><span><a href=\"/phpmyadmin\">Databases</a></span></div><div id=\"main\">");

    if db.is_empty() {
        match pma_query(cfg, "SHOW DATABASES", None) {
            Ok((cols, rows, _)) => {
                page.push_str("<h2>Databases</h2><table class=\"data\"><tr><th>");
                page.push_str(&cols.join("</th><th>"));
                page.push_str("</th></tr>");
                for r in rows {
                    page.push_str("<tr>");
                    for c in r {
                        let name = c.unwrap_or_default();
                        page.push_str(&format!(
                            "<td><a href=\"/phpmyadmin?db={name}\">{name}</a></td>"
                        ));
                    }
                    page.push_str("</tr>");
                }
                page.push_str("</table>");
            }
            Err(e) => page.push_str(&format!("<div class=\"err\">{}</div>", esc_html(&e))),
        }
    } else if !table.is_empty() {
        // browse table (first 50 rows)
        page.push_str(&format!(
            "<nav><a href=\"/phpmyadmin\">&laquo; databases</a> &middot; <a href=\"/phpmyadmin?db={db}\">{db}</a> &middot; {table}</nav>"
        ));
        let sql = format!("SELECT * FROM `{table}` LIMIT 50");
        match pma_query(cfg, &sql, Some(&db)) {
            Ok((cols, rows, _)) => {
                let shown = rows.len();
                page.push_str(&format!(
                    "<h3>{db}.{table} <small>({shown} rows, limit 50)</small></h3><table class=\"data\"><tr>"
                ));
                for c in &cols {
                    page.push_str(&format!("<th>{}</th>", esc_html(c)));
                }
                page.push_str("</tr>");
                for r in rows {
                    page.push_str("<tr>");
                    for c in r {
                        page.push_str(&format!(
                            "<td>{}</td>",
                            esc_html(&c.unwrap_or_else(|| "NULL".into()))
                        ));
                    }
                    page.push_str("</tr>");
                }
                page.push_str("</table>");
            }
            Err(e) => page.push_str(&format!("<div class=\"err\">{}</div>", esc_html(&e))),
        }
    } else {
        // tables of the db
        page.push_str(&format!(
            "<nav><a href=\"/phpmyadmin\">&laquo; databases</a> &middot; {db}</nav><h2>Tables</h2><table class=\"data\">"
        ));
        match pma_query(cfg, "SHOW TABLES", Some(&db)) {
            Ok((_, rows, _)) => {
                for r in rows {
                    if let Some(Some(t)) = r.into_iter().next() {
                        page.push_str(&format!(
                            "<tr><td><a href=\"/phpmyadmin?db={db}&table={t}\">{t}</a></td></tr>"
                        ));
                    }
                }
            }
            Err(e) => page.push_str(&format!("<tr><td class=\"err\">{}</td></tr>", esc_html(&e))),
        }
        page.push_str("</table>");
    }

    // SQL box always present
    page.push_str("<h3>SQL</h3><form method=\"post\" action=\"/phpmyadmin\">");
    if !db.is_empty() {
        page.push_str(&format!("<input type=\"hidden\" name=\"db\" value=\"{db}\">"));
    }
    page.push_str(&format!(
        "<textarea name=\"sql\" placeholder=\"SELECT * FROM product LIMIT 10\">{}</textarea><br><input type=\"submit\" value=\"Run\"></form>",
        esc_html(&posted_sql)
    ));
    if let Some(res) = sql_result {
        match res {
            Ok((cols, rows)) => {
                page.push_str("<h3>Result</h3><table class=\"data\">");
                if !cols.is_empty() {
                    page.push_str("<tr>");
                    for c in &cols {
                        page.push_str(&format!("<th>{}</th>", esc_html(c)));
                    }
                    page.push_str("</tr>");
                    for r in rows {
                        page.push_str("<tr>");
                        for c in r {
                            page.push_str(&format!(
                                "<td>{}</td>",
                                esc_html(&c.unwrap_or_else(|| "NULL".into()))
                            ));
                        }
                        page.push_str("</tr>");
                    }
                    page.push_str("</table>");
                } else {
                    page.push_str("<p>Query OK.</p>");
                }
            }
            Err(e) => page.push_str(&format!("<div class=\"err\">{}</div>", esc_html(&e))),
        }
    }

    page.push_str("</div></body></html>");
    Response::html(200, &page)
}

// ================================================================ logs

fn access_log(cfg: &Cfg, peer: &str, req: &Request, status: u16, bytes: usize, conn_no: u64) {
    let line = format!(
        "{} - - [{date}] \"{method} {target} {version}\" {status} {bytes} \"-\" \"{agent}\"\n",
        date = now_http_date(),
        method = req.method,
        target = req.path,
        version = req.version.trim_start_matches("HTTP/"),
        agent = req
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("user-agent"))
            .map(|(_, v)| v.clone())
            .unwrap_or_default(),
    );
    let path = cfg.logdir.join("access.log");
    use std::io::Write as _;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
    eprintln!(
        "[{conn_no}] {peer} - \"{} {}\" {} {}",
        req.method, req.path, status, bytes
    );
}
