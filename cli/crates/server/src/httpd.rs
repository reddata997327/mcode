// Platform module (infrastructure, not a packages/server counterpart):
// tiny std-only HTTP/1.1 server core — request parse, response helpers,
// SSE write path, wildcard route matching. The node:http stand-in.
#![allow(dead_code)]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>, // lowercased keys
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, k: &str) -> Option<&str> {
        self.headers
            .get(&k.to_ascii_lowercase())
            .map(|s| s.as_str())
    }
    pub fn body_json(&self) -> Option<crate::json::J> {
        if self.body.is_empty() {
            return None;
        }
        let txt = String::from_utf8_lossy(&self.body);
        crate::json::parse(&txt).ok()
    }
    /// `location[directory]` deep-object query param, else the
    /// `x-mcode-directory` header, else None (caller falls back to cwd).
    pub fn directory_ref(&self) -> Option<String> {
        if let Some(d) = self.query.get("location[directory]") {
            if !d.is_empty() {
                return Some(d.clone());
            }
        }
        if let Some(d) = self.query.get("directory") {
            if !d.is_empty() {
                return Some(d.clone());
            }
        }
        match self.header("x-mcode-directory") {
            Some(raw) => {
                let dec = url_decode(raw);
                Some(if dec.is_empty() { raw.to_string() } else { dec })
            }
            None => None,
        }
    }
    /// The `sec-fetch-site` request-site classification.
    pub fn sec_fetch_site(&self) -> Option<String> {
        self.header("sec-fetch-site").map(|s| s.to_string())
    }
}

pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub sse: bool,
}

impl Response {
    pub fn json(status: u16, body: String) -> Response {
        Response {
            status,
            content_type: "application/json",
            headers: vec![],
            body: body.into_bytes(),
            sse: false,
        }
    }
    pub fn json_v(status: u16, v: &crate::json::J) -> Response {
        Response::json(status, crate::json::to_string(v))
    }
    pub fn empty(status: u16) -> Response {
        Response {
            status,
            content_type: "application/json",
            headers: vec![],
            body: vec![],
            sse: false,
        }
    }
    pub fn text(status: u16, body: &str, content_type: &'static str) -> Response {
        Response {
            status,
            content_type,
            headers: vec![],
            body: body.as_bytes().to_vec(),
            sse: false,
        }
    }
    pub fn bytes(status: u16, body: Vec<u8>, content_type: String) -> Response {
        Response {
            status,
            content_type: boxed(content_type),
            headers: vec![],
            body,
            sse: false,
        }
    }
    pub fn sse() -> Response {
        Response {
            status: 200,
            content_type: "text/event-stream",
            headers: vec![],
            body: vec![],
            sse: true,
        }
    }
    pub fn header(mut self, k: &str, v: &str) -> Response {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
}

fn boxed(ct: String) -> &'static str {
    Box::leak(ct.into_boxed_str())
}

pub fn status_text(code: u16) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        206 => "Partial Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        416 => "Range Not Satisfiable",
        422 => "Unprocessable Entity",
        426 => "Upgrade Required",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}

/// CORS middleware constants (see cors.rs): allowed methods/headers, maxAge 86400.
pub const CORS_METHODS: &str = "GET,POST,PUT,PATCH,DELETE,OPTIONS";
pub const CORS_HEADERS: &str =
    "content-type,authorization,x-mcode-directory,x-mcode-capabilities,x-mcode-browser-ticket,sec-fetch-mode,sec-fetch-site";
pub const CORS_MAX_AGE: &str = "86400";

pub fn write_response(
    stream: &mut TcpStream,
    resp: &Response,
    keep_alive: bool,
) -> std::io::Result<()> {
    // SSE streams stay open: no content-length, no framing — just headers + raw writes.
    let len_field = if resp.sse {
        String::new()
    } else {
        format!("content-length: {}\r\n", resp.body.len())
    };
    let mut head = format!(
        "HTTP/1.1 {} {}\r\ncontent-type: {}\r\n{}connection: {}\r\n",
        resp.status,
        status_text(resp.status),
        resp.content_type,
        len_field,
        if keep_alive { "keep-alive" } else { "close" },
    );
    for (k, v) in &resp.headers {
        head.push_str(k);
        head.push_str(": ");
        head.push_str(v);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    if !resp.body.is_empty() {
        stream.write_all(&resp.body)?;
    }
    stream.flush()
}

/// Write one raw chunk to an established SSE stream (no re-headers).
pub fn write_sse_chunk(stream: &mut TcpStream, chunk: &str) -> std::io::Result<()> {
    stream.write_all(chunk.as_bytes())?;
    stream.flush()
}

/// Parse one request from the buffered reader. Returns None on clean EOF.
pub fn read_request(reader: &mut BufReader<TcpStream>) -> std::io::Result<Option<Request>> {
    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    let mut parts = line.trim_end().split_whitespace();
    let method = parts.next().unwrap_or("").to_uppercase();
    let target = parts.next().unwrap_or("/").to_string();
    if method.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "bad request line",
        ));
    }
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), parse_query(q)),
        None => (target.clone(), HashMap::new()),
    };
    let mut headers = HashMap::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h)? == 0 {
            break;
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; len];
    if len > 0 {
        reader.read_exact(&mut body)?;
    }
    Ok(Some(Request {
        method,
        path,
        query,
        headers,
        body,
    }))
}

fn parse_query(q: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        out.insert(url_decode(k), url_decode(v));
    }
    out
}

pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz");
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(b[i]);
                    i += 1;
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `/api/session/:sessionID/message` -> ["api","session",":sessionID","message"]
pub fn segments(path: &str) -> Vec<String> {
    path.split('/')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

/// Match concrete segments against a pattern like ["api","session",":sessionID"].
/// `:name` captures one segment; `*name` captures the rest (may be empty at end).
/// Returns Some(params) on match.
pub fn match_route(pattern: &[&str], segs: &[String]) -> Option<Vec<(String, String)>> {
    let mut params = Vec::new();
    for (idx, p) in pattern.iter().enumerate() {
        if let Some(name) = p.strip_prefix('*') {
            let rest = segs.get(idx..).unwrap_or(&[]);
            params.push((name.to_string(), rest.join("/")));
            return Some(params);
        }
        match segs.get(idx) {
            Some(sgv) => {
                if let Some(name) = p.strip_prefix(':') {
                    params.push((name.to_string(), sgv.clone()));
                } else if *p != sgv.as_str() {
                    return None;
                }
            }
            None => return None,
        }
    }
    if segs.len() != pattern.len() {
        return None;
    }
    Some(params)
}

/// Percent-encode a URI component (encodeURIComponent parity: unreserved
/// `A-Z a-z 0-9 - _ . ! ~ * ' ( )` stay literal; everything else is escaped,
/// with `'()*` upper-hex escaped per the RFC 6266 filename* codec).
pub fn uri_component_encode(s: &str) -> String {
    let mut out = String::new();
    for byte in s.as_bytes() {
        let c = *byte as char;
        match c {
            'A'..='Z'
            | 'a'..='z'
            | '0'..='9'
            | '-'
            | '_'
            | '.'
            | '!'
            | '~'
            | '*'
            | '\''
            | '('
            | ')' => out.push(c),
            _ => out.push_str(&format!("%{:02X}", *byte)),
        }
    }
    out
}

pub fn rfc1123(ms: f64) -> String {
    // Format an epoch-ms timestamp as an HTTP-date (IMF-fixdate).
    let secs = (ms / 1000.0).floor() as i64;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, m, sec) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // civil-from-days (Howard Hinnant's algorithm)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mth = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mth <= 2 { y + 1 } else { y };
    const WDAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let wday = ((days.rem_euclid(7) + 4) as usize) % 7; // 1970-01-01 was a Thursday
    format!(
        "{}, {:02} {} {:04} {:02}:{:02}:{:02} GMT",
        WDAYS[wday],
        d,
        MONTHS[(mth - 1) as usize],
        y,
        h,
        m,
        sec
    )
}
