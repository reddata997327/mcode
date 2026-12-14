//! azfront — a Front Door-style edge proxy, pure Rust, no dependencies.
//!
//! Sits in front of the local pkr-stack replica the way Azure Front Door sits in
//! front of pkr98: terminates the client connection, decrypts the request head,
//! picks an origin by `Host`, strips hop-by-hop and spoofable forwarding headers,
//! injects the AFD header set, then tunnels raw bytes so HTTP/1.1, chunked
//! bodies and WebSocket upgrades all pass through untouched.
//!
//! Usage:
//!   azfront [--listen 127.0.0.1:18088] [--routes FILE] [--route host=up:port]...
//!           [--default up:port] [--print-routes]
//!
//! Control surface (on any Host):
//!   GET /__edge/health   -> {"ok":true,...}
//!   GET /__edge/routes   -> routing table

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const EDGE_ID: &str = "azfront/0.1";
const MAX_HEAD: usize = 64 * 1024;
const HEAD_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Headers a proxy must not forward, plus every forwarding header a client could
/// forge to impersonate its own peer address or scheme.
const STRIP: &[&str] = &[
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authorization",
    "proxy-authenticate",
    "te",
    "trailer",
    "x-forwarded-for",
    "x-forwarded-proto",
    "x-forwarded-host",
    "x-forwarded-port",
    "x-original-host",
    "x-azure-ref",
    "x-azure-clientip",
    "x-azure-fdid",
    "x-arr-clientip",
    "x-afd-edge",
    "true-client-ip",
    "forwarded",
];

struct Edge {
    listen: String,
    default_up: String,
    /// domain suffix -> upstream address
    routes: BTreeMap<String, String>,
    started: Instant,
    /// Emit the Cloudflare header set instead of (as well as) the AFD one.
    cf: bool,
    colo: String,
    country: String,
}

fn default_routes() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let add = |m: &mut BTreeMap<String, String>, h: &str, up: &str| {
        m.insert(h.to_string(), up.to_string());
    };
    add(&mut m, "pkr898.local", "127.0.0.1:18080");
    add(&mut m, "a898rkp.pkr898.local", "127.0.0.1:18080");
    add(&mut m, "a896rkp.pkr898.local", "127.0.0.1:18080");
    add(&mut m, "app.pkr898.local", "127.0.0.1:18081");
    add(&mut m, "db.pkr898.local", "127.0.0.1:18082");
    add(&mut m, "ws.pkr898.local", "127.0.0.1:18083");
    add(&mut m, "wallet.pkr898.local", "127.0.0.1:18084");
    add(&mut m, "game.pkr898.local", "127.0.0.1:18085");
    add(&mut m, "lobby.pkr898.local", "127.0.0.1:18086");
    add(&mut m, "gameserver.pkr898.local", "127.0.0.1:18087");
    add(&mut m, "assets.pkr898.local", "127.0.0.1:18092");
    // the XAMPP lab stack (servers/xampp): Apache-style httpd on 8080
    add(&mut m, "lamp.pkr898.local", "127.0.0.1:8080");
    m
}

fn main() {
    let mut listen = "127.0.0.1:18088".to_string();
    let mut default_up = "127.0.0.1:18080".to_string();
    let mut routes = default_routes();
    let mut print_routes = false;
    let mut cf = false;
    let mut colo = "LHR".to_string();
    let mut country = "PK".to_string();

    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--listen" => {
                i += 1;
                listen = args.get(i).cloned().unwrap_or(listen);
            }
            "--default" => {
                i += 1;
                default_up = args.get(i).cloned().unwrap_or(default_up);
            }
            "--route" => {
                i += 1;
                if let Some(kv) = args.get(i) {
                    match kv.split_once('=') {
                        Some((h, up)) if !h.is_empty() && !up.is_empty() => {
                            routes.insert(h.to_ascii_lowercase(), up.to_string());
                        }
                        _ => {
                            eprintln!("azfront: --route wants host=upstream, got {kv:?}");
                            process::exit(2);
                        }
                    }
                }
            }
            "--routes" => {
                i += 1;
                if let Some(path) = args.get(i) {
                    match load_routes(path) {
                        Ok(extra) => routes.extend(extra),
                        Err(e) => {
                            eprintln!("azfront: routes file {path}: {e}");
                            process::exit(2);
                        }
                    }
                }
            }
            "--cf" => cf = true,
            "--colo" => {
                i += 1;
                colo = args.get(i).cloned().unwrap_or(colo);
            }
            "--country" => {
                i += 1;
                country = args.get(i).cloned().unwrap_or(country);
            }
            "--print-routes" => print_routes = true,
            "-h" | "--help" => {
                print_help();
                return;
            }
            other => {
                eprintln!("azfront: unknown argument {other:?} (see --help)");
                process::exit(2);
            }
        }
        i += 1;
    }

    let edge = Arc::new(Edge {
        listen: listen.clone(),
        default_up,
        routes,
        started: Instant::now(),
        cf,
        colo,
        country,
    });

    if print_routes {
        for (h, up) in &edge.routes {
            println!("{h}\t{up}");
        }
        println!("*\t{}", edge.default_up);
        return;
    }

    let listener = match TcpListener::bind(&listen) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("azfront: bind {listen}: {e}");
            process::exit(1);
        }
    };
    eprintln!(
        "azfront {EDGE_ID} listening on {} — {} host routes, default {}",
        edge.listen,
        edge.routes.len(),
        edge.default_up
    );

    for incoming in listener.incoming() {
        let stream = match incoming {
            Ok(s) => s,
            Err(e) => {
                eprintln!("azfront: accept: {e}");
                continue;
            }
        };
        let edge = Arc::clone(&edge);
        thread::spawn(move || {
            let _ = handle(stream, &edge);
        });
    }
}

fn print_help() {
    println!(
        "azfront {EDGE_ID} — Front Door-style edge for the local pkr-stack replica\n\
         \n\
         --listen ADDR        bind address (default 127.0.0.1:18088)\n\
         --route HOST=UP      add/override a host route (repeatable)\n\
         --routes FILE        load 'host upstream' lines (# comments ok)\n\
         --default UP         upstream when no host matches (default 127.0.0.1:18080)\n\
         --print-routes       dump the table and exit\n\
         \n\
         Control: GET /__edge/health, GET /__edge/routes"
    );
}

fn load_routes(path: &str) -> io::Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path)?;
    let mut out = BTreeMap::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let host = it.next().unwrap_or("");
        let up = it.next().unwrap_or("");
        if host.is_empty() || up.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("line {}: want 'host upstream'", n + 1),
            ));
        }
        out.insert(host.to_ascii_lowercase(), up.to_string());
    }
    Ok(out)
}

fn handle(mut client: TcpStream, edge: &Edge) -> io::Result<()> {
    let peer = client
        .peer_addr()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 0)));
    client.set_read_timeout(Some(HEAD_TIMEOUT))?;
    client.set_nodelay(true).ok();

    let (head, rest) = match read_head(&mut client)? {
        Some(v) => v,
        None => return Ok(()),
    };

    let req = match Request::parse(&head) {
        Some(r) => r,
        None => {
            respond(&mut client, 400, "Bad Request", "malformed request head\n")?;
            return Ok(());
        }
    };

    // Control surface, served by the edge itself on any Host.
    match req.path() {
        "/__edge/health" => {
            let body = format!(
                "{{\"ok\":true,\"edge\":\"{EDGE_ID}\",\"listen\":\"{}\",\"routes\":{},\"uptime_s\":{}}}",
                edge.listen,
                edge.routes.len(),
                edge.started.elapsed().as_secs()
            );
            return respond(&mut client, 200, "OK", &body);
        }
        "/__edge/routes" => {
            let mut body = String::from("{\"routes\":{");
            let mut first = true;
            for (h, up) in &edge.routes {
                if !first {
                    body.push(',');
                }
                first = false;
                body.push_str(&format!("\"{h}\":\"{up}\""));
            }
            body.push_str(&format!("}},\"default\":\"{}\"}}", edge.default_up));
            return respond(&mut client, 200, "OK", &body);
        }
        _ => {}
    }

    let host_raw = req.host().unwrap_or_default();
    let host = normalize_host(&host_raw);
    let upstream = edge.resolve(&host);

    let mut up = match TcpStream::connect_timeout(&to_sockaddr(&upstream)?, CONNECT_TIMEOUT) {
        Ok(s) => s,
        Err(e) => {
            respond(
                &mut client,
                502,
                "Bad Gateway",
                &format!("upstream {upstream} unreachable: {e}\n"),
            )?;
            return Ok(());
        }
    };
    up.set_nodelay(true).ok();

    let forwarded = rebuild_head(
        &req,
        &head,
        &host_raw,
        peer.ip().to_string(),
        edge.cf,
        &edge.colo,
        &edge.country,
    );

    // Upstream sees the rewritten head followed by whatever body bytes we already read.
    up.write_all(&forwarded)?;
    if !rest.is_empty() {
        up.write_all(&rest)?;
    }

    client.set_read_timeout(None)?;
    up.set_read_timeout(None)?;

    if req.is_upgrade() {
        // WebSocket / h2c: full-duplex tunnel until either side closes.
        let mut c2 = client.try_clone()?;
        let mut u2 = up.try_clone()?;
        let up_thread = thread::spawn(move || {
            let _ = io::copy(&mut c2, &mut u2);
            let _ = u2.shutdown(Shutdown::Write);
        });
        let _ = io::copy(&mut up, &mut client);
        let _ = client.shutdown(Shutdown::Write);
        let _ = up_thread.join();
    } else {
        // Plain HTTP/1.1 with Connection: close: the request body (Content-Length
        // or chunked) is streamed up while the response is streamed back, both
        // byte-for-byte, so no framing is ever rewritten.
        let mut c2 = client.try_clone()?;
        let mut u2 = up.try_clone()?;
        thread::spawn(move || {
            let _ = io::copy(&mut c2, &mut u2);
            let _ = u2.shutdown(Shutdown::Write);
        });
        let _ = io::copy(&mut up, &mut client);
        let _ = client.shutdown(Shutdown::Write);
    }
    Ok(())
}

impl Edge {
    /// Exact host, then longest matching domain suffix. `a898rkp.pkr898.local`
    /// falls back to `pkr898.local`, which is how Front Door routes wildcards.
    fn resolve(&self, host: &str) -> String {
        if let Some(up) = self.routes.get(host) {
            return up.clone();
        }
        let mut best: Option<(&str, &String)> = None;
        for (suffix, up) in &self.routes {
            if host == suffix.as_str() || host.ends_with(&format!(".{suffix}")) {
                match best {
                    Some((s, _)) if s.len() >= suffix.len() => {}
                    _ => best = Some((suffix.as_str(), up)),
                }
            }
        }
        best.map(|(_, up)| up.clone())
            .unwrap_or_else(|| self.default_up.clone())
    }
}

struct Request {
    method: String,
    target: String,
    version: String,
    headers: Vec<(String, String)>,
}

impl Request {
    fn parse(head: &[u8]) -> Option<Request> {
        let text = std::str::from_utf8(head).ok()?;
        let mut lines = text.split("\r\n");
        let first = lines.next()?;
        let mut parts = first.split_whitespace();
        let method = parts.next()?.to_string();
        let target = parts.next()?.to_string();
        let version = parts.next().unwrap_or("HTTP/1.1").to_string();
        let mut headers = Vec::new();
        for line in lines {
            if line.is_empty() {
                break;
            }
            if let Some((k, v)) = line.split_once(':') {
                headers.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
        Some(Request {
            method,
            target,
            version,
            headers,
        })
    }

    fn path(&self) -> &str {
        self.target
            .split(['?', '#'])
            .next()
            .unwrap_or(self.target.as_str())
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn host(&self) -> Option<String> {
        self.header("host").map(|s| s.to_string())
    }

    fn is_upgrade(&self) -> bool {
        self.header("upgrade").is_some()
            || self
                .header("connection")
                .map(|v| v.to_ascii_lowercase().contains("upgrade"))
                .unwrap_or(false)
    }
}

/// Rewrite the request head: drop hop-by-hop and spoofable headers, add the AFD set.
fn rebuild_head(
    req: &Request,
    original: &[u8],
    host_raw: &str,
    client_ip: String,
    cf: bool,
    colo: &str,
    country: &str,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(original.len() + 256);
    out.extend_from_slice(
        format!("{} {} {}\r\n", req.method, req.target, req.version).as_bytes(),
    );

    for (k, v) in &req.headers {
        let lower = k.to_ascii_lowercase();
        if STRIP.contains(&lower.as_str()) {
            continue;
        }
        out.extend_from_slice(k.as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(v.as_bytes());
        out.extend_from_slice(b"\r\n");
    }

    let conn = if req.is_upgrade() {
        "Upgrade"
    } else {
        "close"
    };
    let ref_id = request_ref();
    let injected = [
        ("X-Forwarded-For", client_ip.clone()),
        ("X-Forwarded-Proto", "http".to_string()),
        ("X-Forwarded-Host", host_raw.to_string()),
        ("X-Original-Host", host_raw.to_string()),
        ("X-Azure-Ref", ref_id),
        ("X-Azure-ClientIP", client_ip.clone()),
        ("True-Client-IP", client_ip.clone()),
        ("X-AFD-Edge", EDGE_ID.to_string()),
        ("Connection", conn.to_string()),
    ];
    for (k, v) in injected {
        out.extend_from_slice(format!("{k}: {v}\r\n").as_bytes());
    }
    if cf {
        let ray = format!("{}-{}", request_ref(), colo);
        let cf_headers = [
            ("CF-Connecting-IP", client_ip.clone()),
            ("CF-Ray", ray),
            ("CF-Visitor", "{\"scheme\":\"http\"}".to_string()),
            ("CF-IPCountry", country.to_string()),
        ];
        for (k, v) in cf_headers {
            out.extend_from_slice(format!("{k}: {v}\r\n").as_bytes());
        }
    }
    out.extend_from_slice(b"\r\n");
    out
}

static REF_SEQ: AtomicU64 = AtomicU64::new(0);

/// 16 hex chars, the shape AFD puts in `X-Azure-Ref`.
fn request_ref() -> String {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
        ^ (process::id() as u64).rotate_left(17)
        ^ REF_SEQ.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    format!("{:016x}", mix64(n))
}

fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn normalize_host(raw: &str) -> String {
    let h = raw.trim();
    let h = match h.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) && !host.is_empty() => host,
        _ => h,
    };
    h.trim_end_matches('.').to_ascii_lowercase()
}

fn to_sockaddr(up: &str) -> io::Result<SocketAddr> {
    use std::net::ToSocketAddrs;
    up.to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::AddrNotAvailable, "no address"))
}

fn read_head(s: &mut TcpStream) -> io::Result<Option<(Vec<u8>, Vec<u8>)>> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    loop {
        if let Some(pos) = find(&buf, b"\r\n\r\n") {
            let head = buf[..pos + 4].to_vec();
            let rest = buf[pos + 4..].to_vec();
            return Ok(Some((head, rest)));
        }
        if buf.len() > MAX_HEAD {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "head too large"));
        }
        let n = s.read(&mut tmp)?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

fn respond(s: &mut TcpStream, code: u16, reason: &str, body: &str) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nX-AFD-Edge: {EDGE_ID}\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes())?;
    s.write_all(body.as_bytes())?;
    let _ = s.shutdown(Shutdown::Write);
    Ok(())
}
