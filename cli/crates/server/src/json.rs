// Platform module (infrastructure, not a packages/server counterpart):
// minimal order-preserving JSON — value type, parser, serializer, helpers.
// std-only; same role node's JSON plays for the TypeScript original.
#![allow(dead_code)]

use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            J::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            J::Bool(b) => Some(*b),
            _ => None,
        }
    }
    /// Whole non-negative numbers (the parser stores every number as `f64`).
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            J::Num(x) if *x >= 0.0 && x.fract() == 0.0 && *x < u64::MAX as f64 => Some(*x as u64),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            J::Num(x) if x.fract() == 0.0 && x.abs() < i64::MAX as f64 => Some(*x as i64),
            _ => None,
        }
    }
    /// The array's items (serde_json naming; `as_arr` is the crate's own).
    pub fn as_array(&self) -> Option<&Vec<J>> {
        match self {
            J::Arr(a) => Some(a),
            _ => None,
        }
    }
    /// The object's key/value pairs in document order (serde_json naming).
    pub fn as_object(&self) -> Option<&[(String, J)]> {
        match self {
            J::Obj(pairs) => Some(pairs),
            _ => None,
        }
    }
    pub fn as_object_mut(&mut self) -> Option<&mut Vec<(String, J)>> {
        match self {
            J::Obj(pairs) => Some(pairs),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&[J]> {
        match self {
            J::Arr(a) => Some(a),
            _ => None,
        }
    }
    pub fn as_obj(&self) -> Option<&[(String, J)]> {
        match self {
            J::Obj(pairs) => Some(pairs),
            _ => None,
        }
    }
    pub fn str_or(self_or: &J, key: &str, default: &str) -> String {
        self_or
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or(default)
            .to_string()
    }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut J> {
        match self {
            J::Obj(pairs) => pairs.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    /// Insert or replace a key, preserving document order.
    pub fn set(&mut self, key: &str, val: J) {
        if let J::Obj(pairs) = self {
            for (k, v) in pairs.iter_mut() {
                if k == key {
                    *v = val;
                    return;
                }
            }
            pairs.push((key.to_string(), val));
        }
    }
}

pub fn s<T: AsRef<str>>(v: T) -> J {
    J::Str(v.as_ref().to_string())
}
pub fn n(v: f64) -> J {
    J::Num(v)
}
pub fn b(v: bool) -> J {
    J::Bool(v)
}
pub fn o(pairs: Vec<(&str, J)>) -> J {
    J::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
pub fn a(items: Vec<J>) -> J {
    J::Arr(items)
}
pub fn obj_owned(pairs: Vec<(String, J)>) -> J {
    J::Obj(pairs)
}

pub fn to_string(v: &J) -> String {
    let mut out = String::new();
    write_val(&mut out, v);
    out
}

fn write_val(out: &mut String, v: &J) {
    match v {
        J::Null => out.push_str("null"),
        J::Bool(true) => out.push_str("true"),
        J::Bool(false) => out.push_str("false"),
        J::Num(x) => {
            if x.is_finite() {
                if x.fract() == 0.0 && x.abs() < 9e15 {
                    let _ = write!(out, "{}", *x as i64);
                } else {
                    let _ = write!(out, "{}", x);
                }
            } else {
                out.push_str("null");
            }
        }
        J::Str(sv) => write_str(out, sv),
        J::Arr(items) => {
            out.push('[');
            for (i, it) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_val(out, it);
            }
            out.push(']');
        }
        J::Obj(pairs) => {
            out.push('{');
            for (i, (k, val)) in pairs.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(out, k);
                out.push(':');
                write_val(out, val);
            }
            out.push('}');
        }
    }
}

fn write_str(out: &mut String, sv: &str) {
    out.push('"');
    for c in sv.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---------------- parser ----------------

pub fn parse(txt: &str) -> Result<J, String> {
    let bytes = txt.as_bytes();
    let mut i = 0usize;
    let v = parse_val(bytes, &mut i)?;
    skip_ws(bytes, &mut i);
    if i != bytes.len() {
        return Err(format!("trailing characters at {}", i));
    }
    Ok(v)
}

fn skip_ws(b: &[u8], i: &mut usize) {
    while *i < b.len() && matches!(b[*i], b' ' | b'\t' | b'\n' | b'\r') {
        *i += 1;
    }
}

fn parse_val(b: &[u8], i: &mut usize) -> Result<J, String> {
    skip_ws(b, i);
    if *i >= b.len() {
        return Err("unexpected end of input".into());
    }
    match b[*i] {
        b'{' => parse_obj(b, i),
        b'[' => parse_arr(b, i),
        b'"' => Ok(J::Str(parse_str(b, i)?)),
        b't' => lit(b, i, "true", J::Bool(true)),
        b'f' => lit(b, i, "false", J::Bool(false)),
        b'n' => lit(b, i, "null", J::Null),
        _ => parse_num(b, i),
    }
}

fn lit(b: &[u8], i: &mut usize, word: &str, val: J) -> Result<J, String> {
    if b[*i..].starts_with(word.as_bytes()) {
        *i += word.len();
        Ok(val)
    } else {
        Err(format!("invalid literal at {}", i))
    }
}

fn parse_num(b: &[u8], i: &mut usize) -> Result<J, String> {
    let start = *i;
    if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
        *i += 1;
    }
    while *i < b.len()
        && (b[*i].is_ascii_digit() || matches!(b[*i], b'.' | b'e' | b'E' | b'-' | b'+'))
    {
        *i += 1;
    }
    let txt = std::str::from_utf8(&b[start..*i]).map_err(|_| "bad number".to_string())?;
    txt.parse::<f64>().map(J::Num).map_err(|e| e.to_string())
}

fn parse_str(b: &[u8], i: &mut usize) -> Result<String, String> {
    if b[*i] != b'"' {
        return Err("expected string".into());
    }
    *i += 1;
    let mut out = String::new();
    while *i < b.len() {
        match b[*i] {
            b'"' => {
                *i += 1;
                return Ok(out);
            }
            b'\\' => {
                *i += 1;
                if *i >= b.len() {
                    return Err("bad escape".into());
                }
                match b[*i] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'u' => {
                        if *i + 4 >= b.len() {
                            return Err("bad \\u".into());
                        }
                        let hex = std::str::from_utf8(&b[*i + 1..*i + 5])
                            .map_err(|_| "bad \\u".to_string())?;
                        let mut cp =
                            u32::from_str_radix(hex, 16).map_err(|_| "bad \\u".to_string())?;
                        *i += 4;
                        // surrogate pair
                        if (0xD800..0xDC00).contains(&cp)
                            && *i + 6 < b.len()
                            && b[*i + 1] == b'\\'
                            && b[*i + 2] == b'u'
                        {
                            let hex2 = std::str::from_utf8(&b[*i + 3..*i + 7])
                                .map_err(|_| "bad \\u".to_string())?;
                            if let Ok(lo) = u32::from_str_radix(hex2, 16) {
                                if (0xDC00..0xE000).contains(&lo) {
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                    *i += 6;
                                }
                            }
                        }
                        out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                    }
                    _ => return Err("bad escape char".into()),
                }
                *i += 1;
            }
            _ => {
                // consume one UTF-8 code point. Only the code point's own bytes are validated:
                // `from_utf8(&b[*i..])` would rescan the whole remaining input on every character
                // and make the parse O(n^2) (a 1 MB state.json never finished).
                let (c, len) = utf8_char(b, *i).ok_or("bad utf8")?;
                out.push(c);
                *i += len;
            }
        }
    }
    Err("unterminated string".into())
}

/// Decodes the single UTF-8 code point starting at `i`, validating only that code point's bytes.
fn utf8_char(b: &[u8], i: usize) -> Option<(char, usize)> {
    let first = *b.get(i)?;
    let len = match first {
        0x00..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => return None,
    };
    let slice = b.get(i..i + len)?;
    let text = std::str::from_utf8(slice).ok()?;
    text.chars().next().map(|c| (c, len))
}

fn parse_arr(b: &[u8], i: &mut usize) -> Result<J, String> {
    *i += 1;
    let mut items = Vec::new();
    skip_ws(b, i);
    if *i < b.len() && b[*i] == b']' {
        *i += 1;
        return Ok(J::Arr(items));
    }
    loop {
        items.push(parse_val(b, i)?);
        skip_ws(b, i);
        match b.get(*i) {
            Some(b',') => {
                *i += 1;
            }
            Some(b']') => {
                *i += 1;
                return Ok(J::Arr(items));
            }
            _ => return Err("expected , or ]".into()),
        }
    }
}

fn parse_obj(b: &[u8], i: &mut usize) -> Result<J, String> {
    *i += 1;
    let mut pairs = Vec::new();
    skip_ws(b, i);
    if *i < b.len() && b[*i] == b'}' {
        *i += 1;
        return Ok(J::Obj(pairs));
    }
    loop {
        skip_ws(b, i);
        let k = parse_str(b, i)?;
        skip_ws(b, i);
        if b.get(*i) != Some(&b':') {
            return Err("expected :".into());
        }
        *i += 1;
        let v = parse_val(b, i)?;
        pairs.push((k, v));
        skip_ws(b, i);
        match b.get(*i) {
            Some(b',') => {
                *i += 1;
            }
            Some(b'}') => {
                *i += 1;
                return Ok(J::Obj(pairs));
            }
            _ => return Err("expected , or }".into()),
        }
    }
}

// ---------------- base64url (RFC 4648 §5, no padding) ----------------
// Used by the message cursor codec (`Buffer.from(...).toString("base64url")`).

const B64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn b64url_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64URL[(n >> 18) as usize & 63] as char);
        out.push(B64URL[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(B64URL[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(B64URL[n as usize & 63] as char);
        }
    }
    out
}

pub fn b64url_decode(txt: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'-' => Some(62),
            b'_' => Some(63),
            _ => None,
        }
    }
    let txt = txt.trim_end_matches('=');
    let mut out = Vec::new();
    let bytes = txt.as_bytes();
    let mut buf: u32 = 0;
    let mut bits = 0u32;
    for &c in bytes {
        let v = val(c)? << 2 >> 2; // 0..63
        let _ = v << 2 >> 2;
        buf = (buf << 6) | val(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}

/// Monotonic time-based id helpers (no external crates).
pub fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}

pub fn id(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let c = COUNTER.fetch_add(1, Ordering::Relaxed);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    format!("{}_{}{:04}", prefix, t, c % 10000)
}

// ---------------- typed construction (the ported native tools' `json!` stand-in) ----------------

/// Converts the Rust values a tool's JSON documents are built from into `J`.
pub trait IntoJ {
    fn into_j(self) -> J;
}

impl IntoJ for J {
    fn into_j(self) -> J {
        self
    }
}
impl IntoJ for &J {
    fn into_j(self) -> J {
        self.clone()
    }
}
impl IntoJ for &str {
    fn into_j(self) -> J {
        J::Str(self.to_string())
    }
}
impl IntoJ for String {
    fn into_j(self) -> J {
        J::Str(self)
    }
}
impl IntoJ for &String {
    fn into_j(self) -> J {
        J::Str(self.clone())
    }
}
impl IntoJ for bool {
    fn into_j(self) -> J {
        J::Bool(self)
    }
}
impl IntoJ for f64 {
    fn into_j(self) -> J {
        J::Num(self)
    }
}
impl IntoJ for f32 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for u64 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for u32 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for usize {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for i64 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for i32 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for isize {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for Vec<J> {
    fn into_j(self) -> J {
        J::Arr(self)
    }
}
impl IntoJ for Vec<String> {
    fn into_j(self) -> J {
        J::Arr(self.into_iter().map(J::Str).collect())
    }
}
impl<T: IntoJ> IntoJ for Option<T> {
    fn into_j(self) -> J {
        match self {
            Some(v) => v.into_j(),
            None => J::Null,
        }
    }
}

impl std::fmt::Display for J {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&to_string(self))
    }
}

/// `json!`-shaped constructor for flat documents: `jv!({"a": 1, "b": x})`,
/// `jv!([x, y])`, or a bare expression. Nested documents are written with
/// explicit `json::o` / `json::parse`.
#[macro_export]
macro_rules! jv {
    ({}) => { $crate::json::o(vec![]) };
    ({ $($k:literal : $v:expr),* $(,)? }) => {
        $crate::json::o(vec![ $( ($k, $crate::json::IntoJ::into_j($v)) ),* ])
    };
    ([ $($v:expr),* $(,)? ]) => {
        $crate::json::a(vec![ $( $crate::json::IntoJ::into_j($v) ),* ])
    };
    ($v:expr) => { $crate::json::IntoJ::into_j($v) };
}

impl IntoJ for u16 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for u8 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for i16 {
    fn into_j(self) -> J {
        J::Num(self as f64)
    }
}
impl IntoJ for &[J] {
    fn into_j(self) -> J {
        J::Arr(self.to_vec())
    }
}
impl IntoJ for &Vec<J> {
    fn into_j(self) -> J {
        J::Arr(self.clone())
    }
}
impl IntoJ for &[String] {
    fn into_j(self) -> J {
        J::Arr(self.iter().map(|s| J::Str(s.clone())).collect())
    }
}
impl IntoJ for &Vec<String> {
    fn into_j(self) -> J {
        J::Arr(self.iter().map(|s| J::Str(s.clone())).collect())
    }
}
impl IntoJ for &[&str] {
    fn into_j(self) -> J {
        J::Arr(self.iter().map(|s| J::Str((*s).to_string())).collect())
    }
}
impl IntoJ for &u16 {
    fn into_j(self) -> J {
        J::Num(*self as f64)
    }
}
impl IntoJ for &u32 {
    fn into_j(self) -> J {
        J::Num(*self as f64)
    }
}
impl IntoJ for &u64 {
    fn into_j(self) -> J {
        J::Num(*self as f64)
    }
}
impl IntoJ for &usize {
    fn into_j(self) -> J {
        J::Num(*self as f64)
    }
}
impl IntoJ for &i32 {
    fn into_j(self) -> J {
        J::Num(*self as f64)
    }
}
impl IntoJ for &i64 {
    fn into_j(self) -> J {
        J::Num(*self as f64)
    }
}
impl IntoJ for &f64 {
    fn into_j(self) -> J {
        J::Num(*self)
    }
}
impl IntoJ for &bool {
    fn into_j(self) -> J {
        J::Bool(*self)
    }
}

#[cfg(test)]
mod perf_tests {
    #[test]
    fn parses_the_real_state_file() {
        let path = "/home/roxy/.local/share/mcode/server/state.json";
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        let start = std::time::Instant::now();
        let doc = super::parse(&text).expect("parse");
        let elapsed = start.elapsed();
        eprintln!("parsed {} bytes in {:?}", text.len(), elapsed);
        assert!(doc.get("sessions").is_some());
        assert!(elapsed.as_secs_f64() < 5.0, "parse took {:?}", elapsed);
    }
}
