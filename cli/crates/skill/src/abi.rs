//! Small std-only toolbox for `skill.rs` files: arguments, processes, HTTP, sockets, files, and
//! the encodings a security/ops skill needs (hex, base64, sha256, url, JSON string).
//!
//! Nothing here pulls a dependency. Anything that needs TLS (an HTTPS request, a certificate) is
//! delegated to the system tool that already has it (`curl`, `openssl`), and the call is explicit
//! so a missing tool is an error the model can read, not a silent fallback.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The arguments a skill operation was called with, plus the directories it may need.
pub struct Args {
    argv: Vec<String>,
    /// The skill folder, relative to the repo root: `mcode/skills/pentest`.
    dir: &'static str,
    /// The session directory the model is working in.
    cwd: PathBuf,
}

impl Args {
    pub fn new(argv: Vec<String>, dir: &'static str, directory: &str) -> Args {
        Args { argv, dir, cwd: PathBuf::from(if directory.is_empty() { "." } else { directory }) }
    }

    /// Positional argument `index` (0 is the first word after the operation name).
    pub fn pos(&self, index: usize) -> Option<&str> {
        self.argv.get(index).map(String::as_str)
    }

    pub fn require(&self, index: usize, what: &str) -> Result<&str, String> {
        self.pos(index).ok_or_else(|| format!("missing {what}"))
    }

    /// True when `--name` or `--name=…` is present.
    pub fn flag(&self, name: &str) -> bool {
        let long = format!("--{name}");
        self.argv.iter().any(|arg| arg == &long || arg.starts_with(&format!("{long}=")))
    }

    /// The value of `--name value` or `--name=value`, and drops neither: callers use `flag` too.
    pub fn val(&self, name: &str) -> Option<String> {
        let long = format!("--{name}");
        let mut words = self.argv.iter().peekable();
        while let Some(arg) = words.next() {
            if arg == &long {
                return words.peek().filter(|next| !next.starts_with("--")).map(|next| (*next).clone());
            }
            if let Some(rest) = arg.strip_prefix(&format!("{long}=")) {
                return Some(rest.to_string());
            }
        }
        None
    }

    /// The positional words only: flags and their values removed.
    pub fn words(&self) -> Vec<&str> {
        let mut out = Vec::new();
        let mut skip = false;
        for arg in &self.argv {
            if skip {
                skip = false;
                continue;
            }
            if arg.starts_with("--") {
                if !arg.contains('=') {
                    skip = true;
                }
                continue;
            }
            out.push(arg.as_str());
        }
        out
    }

    pub fn dir(&self) -> &'static str {
        self.dir
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    /// Resolve a path written in the skill (a script, a reference) against the repo root.
    pub fn asset(&self, relative: &str) -> PathBuf {
        repo_root().join(self.dir).join(relative)
    }
}

/// The repository root: `crates/skill` is three levels below it.
pub fn repo_root() -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    path.canonicalize().unwrap_or(path)
}

// --------------------------------------------------------------------------------------------- processes

pub struct Out {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl Out {
    /// Stdout when the command succeeded, otherwise an error carrying stderr (and stdout, which is
    /// where half the CLI tools in this tree write their failures).
    pub fn ok(self) -> Result<String, String> {
        if self.code == 0 {
            return Ok(self.out);
        }
        let detail = if self.err.trim().is_empty() { self.out } else { self.err };
        Err(format!("exit {}: {}", self.code, detail.trim()))
    }
}

/// Run a program, no shell. Returns its exit code and captured output.
pub fn sh(program: &str, args: &[&str]) -> Result<Out, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|err| format!("{program}: {err}"))?;
    Ok(Out {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// Run a program and return stdout, or an error with the tool's own message.
pub fn sh_ok(program: &str, args: &[&str]) -> Result<String, String> {
    sh(program, args)?.ok()
}

/// True when `program` is on PATH (or is a path to an executable file).
pub fn have(program: &str) -> bool {
    if program.contains('/') {
        return Path::new(program).is_file();
    }
    std::env::var_os("PATH").is_some_and(|dirs| {
        std::env::split_paths(&dirs).any(|dir| dir.join(program).is_file())
    })
}

/// Spawn a program detached, so a skill can start a server and return.
pub fn spawn(program: &str, args: &[&str]) -> Result<u32, String> {
    let child = Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|err| format!("{program}: {err}"))?;
    Ok(child.id())
}

// --------------------------------------------------------------------------------------------- http

pub struct Response {
    pub status: u16,
    pub headers: String,
    pub body: String,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        let want = name.to_ascii_lowercase();
        self.headers.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            (key.trim().to_ascii_lowercase() == want).then(|| value.trim())
        })
    }
}

/// One HTTP request. Uses `curl` because it carries TLS, proxies and redirect policy; falls back to
/// a plain socket for `http://` when curl is missing.
pub fn http(method: &str, url: &str, body: Option<&str>, headers: &[(&str, &str)]) -> Result<Response, String> {
    if have("curl") {
        let mut args: Vec<String> = vec![
            "-sS".into(), "--max-time".into(), "30".into(),
            "-X".into(), method.to_uppercase(),
            "-D".into(), "-".into(),
        ];
        for (key, value) in headers {
            args.push("-H".into());
            args.push(format!("{key}: {value}"));
        }
        if let Some(body) = body {
            args.push("--data-binary".into());
            args.push(body.to_string());
        }
        args.push(url.to_string());
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        let raw = sh("curl", &borrowed)?.ok()?;
        let (headers, body) = split_http(&raw);
        let status = headers
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|code| code.parse().ok())
            .unwrap_or(0);
        // A second `-D -` block appears after a redirect; keep the last status line.
        let status = headers
            .lines()
            .filter(|line| line.starts_with("HTTP/"))
            .last()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|code| code.parse().ok())
            .unwrap_or(status);
        return Ok(Response { status, headers, body });
    }
    let rest = url.strip_prefix("http://").ok_or("curl is missing and the URL is not plain http")?;
    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, "/"),
    };
    let mut stream = TcpStream::connect(authority).map_err(|err| format!("{authority}: {err}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(30))).ok();
    let mut request = format!("{method} {path} HTTP/1.0\r\nHost: {authority}\r\n");
    for (key, value) in headers {
        request.push_str(&format!("{key}: {value}\r\n"));
    }
    if let Some(body) = body {
        request.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    request.push_str("\r\n");
    if let Some(body) = body {
        request.push_str(body);
    }
    stream.write_all(request.as_bytes()).map_err(|err| err.to_string())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).ok();
    let raw = String::from_utf8_lossy(&raw).into_owned();
    let (headers, body) = split_http(&raw);
    let status = headers
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    Ok(Response { status, headers, body })
}

fn split_http(raw: &str) -> (String, String) {
    match raw.find("\r\n\r\n") {
        Some(index) => (raw[..index].to_string(), raw[index + 4..].to_string()),
        None => match raw.find("\n\n") {
            Some(index) => (raw[..index].to_string(), raw[index + 2..].to_string()),
            None => (raw.to_string(), String::new()),
        },
    }
}

// --------------------------------------------------------------------------------------------- network

/// True when a TCP connection completes within `millis`.
pub fn tcp_open(host: &str, port: u16, millis: u64) -> bool {
    let target = format!("{host}:{port}");
    let Ok(mut addrs) = target.to_socket_addrs() else {
        return false;
    };
    addrs.any(|addr| TcpStream::connect_timeout(&addr, Duration::from_millis(millis)).is_ok())
}

/// Resolve a host to its addresses (the system resolver: A and AAAA).
pub fn resolve(host: &str, port: u16) -> Vec<String> {
    format!("{host}:{port}")
        .to_socket_addrs()
        .map(|addrs| addrs.map(|addr| addr.ip().to_string()).collect())
        .unwrap_or_default()
}

// --------------------------------------------------------------------------------------------- files

pub fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))
}

pub fn write(path: &Path, text: &str) -> Result<String, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(format!("wrote {} ({} bytes)", path.display(), text.len()))
}

pub fn append(path: &Path, text: &str) -> Result<String, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|err| format!("{}: {err}", path.display()))?;
    file.write_all(text.as_bytes()).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(format!("appended {} bytes to {}", text.len(), path.display()))
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into()))
}

/// `~/.local/share/mcode` — where loot, ranges and reports belong.
pub fn state_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("MCODE_SERVER_HOME") {
        return PathBuf::from(dir);
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("mcode");
    }
    home().join(".local").join("share").join("mcode")
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// --------------------------------------------------------------------------------------------- encodings

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0;
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' | b'\t' => continue,
            other => return Err(format!("invalid base64 byte {other:?}")),
        } as u32;
        buffer = buffer << 6 | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    Ok(out)
}

/// percent-encoding for a URL component.
pub fn urlencode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// SHA-256 (FIPS 180-4), hex.
pub fn sha256(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut message = bytes.to_vec();
    let bit_len = (bytes.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (index, word) in block.chunks(4).enumerate() {
            w[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7) ^ w[index - 15].rotate_right(18) ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17) ^ w[index - 2].rotate_right(19) ^ (w[index - 2] >> 10);
            w[index] = w[index - 16].wrapping_add(s0).wrapping_add(w[index - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for index in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[index]).wrapping_add(w[index]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v[7] = v[6];
            v[6] = v[5];
            v[5] = v[4];
            v[4] = v[3].wrapping_add(t1);
            v[3] = v[2];
            v[2] = v[1];
            v[1] = v[0];
            v[0] = t1.wrapping_add(t2);
        }
        for index in 0..8 {
            h[index] = h[index].wrapping_add(v[index]);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

/// A JSON string literal, escaped.
pub fn jstr(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The `"key": value` pairs of a JSON object literal, in order.
pub fn jobj(pairs: Vec<(&str, String)>) -> String {
    let body: Vec<String> = pairs.into_iter().map(|(key, value)| format!("{}:{}", jstr(key), value)).collect();
    format!("{{{}}}", body.join(","))
}

/// Strip tags from HTML and collapse whitespace: the readable text of a page.
pub fn html_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut in_script = false;
    let lower = html.to_ascii_lowercase();
    let mut index = 0;
    let bytes = lower.as_bytes();
    while index < html.len() {
        if lower[index..].starts_with("<script") || lower[index..].starts_with("<style") {
            in_script = true;
        }
        if in_script && (lower[index..].starts_with("</script") || lower[index..].starts_with("</style")) {
            in_script = false;
        }
        let ch = html[index..].chars().next().unwrap_or(' ');
        let advance = ch.len_utf8();
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
            out.push(' ');
        } else if !in_tag && !in_script {
            out.push(ch);
        }
        index += advance;
        let _ = bytes;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
