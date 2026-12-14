//! objstore — a small S3-compatible origin for the pkr-stack replica.
//!
//! The live site serves its bundles and icons from an object bucket behind the
//! CDN (`/lobby_asset/...`, `siteadmin/pay-icon/...`). This binary is the lab
//! equivalent: path-style S3 on a local directory, so the clone resolves those
//! URLs without reaching anyone's bucket.
//!
//!   GET  /bucket/key            object bytes (Content-Type, ETag, Cache-Control)
//!   HEAD /bucket/key            same headers, no body
//!   PUT  /bucket/key            store object (requires --write-token)
//!   GET  /bucket?list-type=2    ListBucketResult XML
//!
//! Pure Rust, no dependencies. Writes are off unless --write-token is given.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::Arc;
use std::thread;

const MAX_BODY: usize = 64 * 1024 * 1024;
const MAX_HEAD: usize = 64 * 1024;

struct Store {
    root: PathBuf,
    write_token: Option<String>,
}

fn main() {
    let mut listen = "127.0.0.1:18092".to_string();
    let mut root = "/tmp/pkr-stack/objects".to_string();
    let mut write_token = None;

    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--listen" => {
                i += 1;
                listen = args.get(i).cloned().unwrap_or(listen);
            }
            "--root" => {
                i += 1;
                root = args.get(i).cloned().unwrap_or(root);
            }
            "--write-token" => {
                i += 1;
                write_token = args.get(i).cloned();
            }
            "-h" | "--help" => {
                println!(
                    "objstore — S3-compatible object origin\n\
                     --listen ADDR       default 127.0.0.1:18092\n\
                     --root DIR          default /tmp/pkr-stack/objects\n\
                     --write-token TOK   enable PUT with 'Authorization: Bearer TOK'\n\
                     \n\
                     GET/HEAD /bucket/key · PUT /bucket/key · GET /bucket?list-type=2"
                );
                return;
            }
            other => {
                eprintln!("objstore: unknown argument {other:?}");
                process::exit(2);
            }
        }
        i += 1;
    }

    let store = Arc::new(Store {
        root: PathBuf::from(root),
        write_token,
    });
    if let Err(e) = fs::create_dir_all(&store.root) {
        eprintln!("objstore: create root: {e}");
        process::exit(1);
    }
    let listener = match TcpListener::bind(&listen) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("objstore: bind {listen}: {e}");
            process::exit(1);
        }
    };
    eprintln!(
        "objstore listening on {listen} — root {} — writes {}",
        store.root.display(),
        if store.write_token.is_some() { "enabled" } else { "disabled" }
    );

    for incoming in listener.incoming() {
        let mut s = match incoming {
            Ok(s) => s,
            Err(_) => continue,
        };
        let store = Arc::clone(&store);
        thread::spawn(move || {
            let _ = handle(&mut s, &store);
        });
    }
}

fn handle(s: &mut TcpStream, store: &Store) -> io::Result<()> {
    s.set_read_timeout(Some(std::time::Duration::from_secs(30)))?;
    let (method, target, headers, leftover) = match read_request(s)? {
        Some(v) => v,
        None => return Ok(()),
    };

    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (target.as_str(), ""),
    };
    let mut segs = path.split('/').filter(|x| !x.is_empty());
    let bucket = segs.next().unwrap_or("");
    let key: String = segs.collect::<Vec<_>>().join("/");

    if bucket.is_empty() {
        return respond(s, 400, "Bad Request", "text/plain", b"bucket required");
    }
    if is_traversal(bucket) || is_traversal(&key) {
        return respond(s, 400, "Bad Request", "text/plain", b"invalid object path");
    }
    let bucket_dir = store.root.join(bucket);
    let _ = fs::create_dir_all(&bucket_dir);

    match method.as_str() {
        "GET" | "HEAD" if key.is_empty() => list(s, &bucket, &bucket_dir, query, method == "HEAD"),
        "GET" | "HEAD" => get(s, &bucket_dir, &key, method == "HEAD"),
        "PUT" => put(s, store, &headers, &bucket_dir, &key, leftover),
        _ => respond(s, 405, "Method Not Allowed", "text/plain", b"method not allowed"),
    }
}

fn get(s: &mut TcpStream, bucket_dir: &Path, key: &str, head_only: bool) -> io::Result<()> {
    let path = bucket_dir.join(key);
    match fs::read(&path) {
        Ok(body) => {
            let etag = etag_of(&body);
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nETag: \"{etag}\"\r\nCache-Control: public, max-age=86400\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                content_type(&path),
                body.len()
            );
            s.write_all(hdr.as_bytes())?;
            if !head_only {
                s.write_all(&body)?;
            }
            let _ = s.shutdown(Shutdown::Write);
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            respond(s, 404, "Not Found", "application/xml", not_found_xml(key).as_bytes())
        }
        Err(_) => respond(s, 500, "Internal Server Error", "text/plain", b"read failed"),
    }
}

fn put(
    s: &mut TcpStream,
    store: &Store,
    headers: &BTreeMap<String, String>,
    bucket_dir: &Path,
    key: &str,
    mut body: Vec<u8>,
) -> io::Result<()> {
    let token = store.write_token.as_deref();
    if token.is_none() {
        return respond(s, 403, "Forbidden", "application/xml", access_denied(key).as_bytes());
    }
    let auth_ok = headers
        .get("authorization")
        .map(|v| v.trim() == format!("Bearer {}", token.unwrap()))
        .unwrap_or(false);
    if !auth_ok {
        return respond(s, 403, "Forbidden", "application/xml", access_denied(key).as_bytes());
    }
    let len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if len > MAX_BODY {
        return respond(s, 413, "Payload Too Large", "text/plain", b"body too large");
    }
    // Bytes that arrived together with the head belong to the body.
    if body.len() > len {
        body.truncate(len);
    }
    if body.len() < len {
        let have = body.len();
        body.resize(len, 0);
        s.read_exact(&mut body[have..])?;
    }
    if key.is_empty() {
        return respond(s, 400, "Bad Request", "text/plain", b"key required");
    }
    let path = bucket_dir.join(key);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&path, &body)?;
    let etag = etag_of(&body);
    let hdr = format!(
        "HTTP/1.1 200 OK\r\nETag: \"{etag}\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    s.write_all(hdr.as_bytes())?;
    let _ = s.shutdown(Shutdown::Write);
    Ok(())
}

fn list(
    s: &mut TcpStream,
    bucket: &str,
    dir: &Path,
    query: &str,
    head_only: bool,
) -> io::Result<()> {
    if !query.contains("list-type=2") && !query.contains("list-type") {
        return respond(s, 400, "Bad Request", "text/plain", b"list-type=2 required");
    }
    let mut keys = Vec::new();
    walk(dir, "", &mut keys);
    keys.sort();
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">",
    );
    xml.push_str(&format!(
        "<Name>{}</Name><Prefix></Prefix><KeyCount>{}</KeyCount><MaxKeys>1000</MaxKeys><IsTruncated>false</IsTruncated>",
        xml_escape(bucket),
        keys.len()
    ));
    for (key, size) in &keys {
        let etag = etag_of(format!("{key}{size}").as_bytes());
        xml.push_str(&format!(
            "<Contents><Key>{}</Key><Size>{}</Size><LastModified>1970-01-01T00:00:00.000Z</LastModified><ETag>&quot;{}&quot;</ETag><StorageClass>STANDARD</StorageClass></Contents>",
            xml_escape(key),
            size,
            etag
        ));
    }
    xml.push_str("</ListBucketResult>");
    let body = xml.into_bytes();
    let hdr = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    s.write_all(hdr.as_bytes())?;
    if !head_only {
        s.write_all(&body)?;
    }
    let _ = s.shutdown(Shutdown::Write);
    Ok(())
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, u64)>) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let key = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if let Ok(meta) = entry.metadata() {
            if meta.is_dir() {
                walk(&entry.path(), &key, out);
            } else {
                out.push((key, meta.len()));
            }
        }
    }
}

fn read_request(
    s: &mut TcpStream,
) -> io::Result<Option<(String, String, BTreeMap<String, String>, Vec<u8>)>> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let head_end;
    loop {
        if let Some(pos) = find(&buf, b"\r\n\r\n") {
            head_end = pos + 4;
            break;
        }
        if buf.len() > MAX_HEAD {
            return Ok(None);
        }
        let n = s.read(&mut tmp)?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    let text = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = text.split("\r\n");
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let method = first.next().unwrap_or("").to_string();
    let target = first.next().unwrap_or("/").to_string();
    let mut headers = BTreeMap::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    Ok(Some((method, target, headers, buf[head_end..].to_vec())))
}

fn respond(
    s: &mut TcpStream,
    code: u16,
    reason: &str,
    ctype: &str,
    body: &[u8],
) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes())?;
    s.write_all(body)?;
    let _ = s.shutdown(Shutdown::Write);
    Ok(())
}

fn is_traversal(p: &str) -> bool {
    p.split('/').any(|seg| seg == ".." || seg == ".") || p.contains('\\')
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("js") | Some("mjs") => "application/javascript",
        Some("css") => "text/css",
        Some("html") | Some("htm") => "text/html",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("wasm") => "application/wasm",
        Some("txt") => "text/plain",
        _ => "application/octet-stream",
    }
}

fn etag_of(body: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in body {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn not_found_xml(key: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Error><Code>NoSuchKey</Code><Message>The specified key does not exist.</Message><Key>{}</Key></Error>",
        xml_escape(key)
    )
}

fn access_denied(key: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Error><Code>AccessDenied</Code><Message>Access Denied</Message><Key>{}</Key></Error>",
        xml_escape(key)
    )
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}
