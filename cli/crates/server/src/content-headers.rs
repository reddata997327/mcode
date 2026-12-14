//! Rust counterpart of the TypeScript module `mcode/packages/server/src/content-headers.rs`.
//! Headers for raw file-bytes responses (fs.read, blob.content, media.get):
//! always download, never render.

#![allow(dead_code)]

pub const TEXT_TYPE: &str = "text/plain; charset=utf-8";

/// `^(text/html|text/javascript|application/(x-)?javascript)\b|[/+]xml\b` (i):
/// renderable/active content is downgraded to plain text.
pub fn is_active_mime(mime: &str) -> bool {
    let m = mime.to_ascii_lowercase();
    let head = m.split(';').next().unwrap_or("").trim().to_string();
    for prefix in [
        "text/html",
        "text/javascript",
        "application/javascript",
        "application/x-javascript",
    ] {
        if head == prefix
            || head.starts_with(&format!("{};", prefix))
            || head.starts_with(&format!("{} ", prefix))
        {
            return true;
        }
    }
    head.contains("/xml") || head.ends_with("+xml")
}

pub const CONTENT_SECURITY_POLICY: &str =
    "default-src 'none'; img-src 'self'; media-src 'self'; sandbox";

/// `content_headers.download({path?, mime})`.
pub fn download(path: Option<&str>, mime: Option<&str>) -> Vec<(String, String)> {
    let mime = mime.unwrap_or("application/octet-stream");
    let ct = if is_active_mime(mime) {
        TEXT_TYPE
    } else {
        mime
    };
    let mut out = vec![
        ("content-type".to_string(), ct.to_string()),
        (
            "content-security-policy".to_string(),
            CONTENT_SECURITY_POLICY.to_string(),
        ),
        ("x-content-type-options".to_string(), "nosniff".to_string()),
        (
            "cache-control".to_string(),
            "no-cache, no-transform".to_string(),
        ),
    ];
    if let Some(p) = path {
        let name = std::path::Path::new(p)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        out.push(("content-disposition".to_string(), disposition(&name)));
    }
    out
}

/// `disposition(name)`: empty -> `attachment`; else RFC 6266 with an ASCII
/// fallback (chars outside \x20-\x7e plus " \ % -> _) and an encoded
/// `filename*` (encodeURIComponent with `'()*` upper-hex-escaped).
pub fn disposition(name: &str) -> String {
    if name.is_empty() {
        return "attachment".to_string();
    }
    let fallback: String = name
        .chars()
        .map(|c| {
            let u = c as u32;
            if (0x20..=0x7e).contains(&u) && c != '"' && c != '\\' && c != '%' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!(
        "attachment; filename=\"{}\"; filename*=UTF-8''{}",
        fallback,
        rfc6266_encode(name)
    )
}

/// encodeURIComponent parity: `'()*` are escaped too (upper-hex), matching
/// the original's `filename*=UTF-8''` encoding.
fn rfc6266_encode(s: &str) -> String {
    let mut out = String::new();
    for byte in s.as_bytes() {
        let c = *byte as char;
        match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '!' | '~' => out.push(c),
            _ => out.push_str(&format!("%{:02X}", *byte)),
        }
    }
    out
}

/// Weak ETag `W/"<size-hex>-<mtime-hex>"` (fs.read validator).
pub fn weak_etag(size: u64, mtime_ms: u64) -> String {
    format!("W/\"{:x}-{:x}\"", size, mtime_ms)
}
