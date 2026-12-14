//! Rust counterpart of the TypeScript module `mcode/packages/server/src/range.rs`.
//! Single `bytes=` range parsing (`bytes=start-end`, `bytes=start-`, `bytes=-N`).

#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parsed {
    Range { start: u64, end: u64 },
    Unsatisfiable,
}

/// `parse(header, size)`: regex `/^bytes=\s*(\d*)\s*-\s*(\d*)\s*$/i` on the
/// trimmed header; both blank or no match -> None (serve whole body).
/// Suffix form `-N`: suffix 0 or size 0 -> unsatisfiable; else
/// `{start: max(size-N,0), end: size-1}`. Normal `N-M`: end defaults
/// size-1; `start>end || start>=size` -> unsatisfiable; else
/// `{start, end: min(end,size-1)}`. Inclusive range.
pub fn parse(header: Option<&str>, size: u64) -> Option<Parsed> {
    let header = header?.trim();
    let rest = match header
        .strip_prefix("bytes=")
        .or_else(|| header.strip_prefix("BYTES="))
    {
        Some(r) => r.trim(),
        None => return None,
    };
    let (start_s, end_s) = match rest.split_once('-') {
        Some((s, e)) => (s.trim(), e.trim()),
        None => return None,
    };
    if start_s.is_empty() && end_s.is_empty() {
        return None;
    }
    if start_s.is_empty() {
        // suffix form: bytes=-N
        let n: u64 = end_s.parse().ok()?;
        if n == 0 || size == 0 {
            return Some(Parsed::Unsatisfiable);
        }
        let start = size.saturating_sub(n);
        return Some(Parsed::Range {
            start,
            end: size - 1,
        });
    }
    let start: u64 = start_s.parse().ok()?;
    let end: u64 = if end_s.is_empty() {
        size.saturating_sub(1)
    } else {
        end_s.parse().ok()?
    };
    if start > end || start >= size {
        return Some(Parsed::Unsatisfiable);
    }
    Some(Parsed::Range {
        start,
        end: end.min(size.saturating_sub(1)),
    })
}

/// Strong-etag / exact-date If-Range gate (blob.content, fs.read).
pub fn if_range_allows(header: Option<&str>, etag: &str, last_modified: &str) -> bool {
    match header {
        None => true,
        Some(h) => {
            let h = h.trim();
            // strong validator only: a weak etag fails the gate
            if h.starts_with("W/") {
                false
            } else if h == etag {
                true
            } else {
                h == last_modified
            }
        }
    }
}
