//! lampp-php — a PHP-subset interpreter for the XAMPP lab stack.
//!
//! Period-appropriate procedural PHP is the point: the lab apps are written
//! the way 2020 XAMPP tutorials wrote them, so the interpreter covers
//! exactly that dialect — template blocks, `<?= ?>`, variables, arrays,
//! `$_GET/$_POST/$_REQUEST/$_SERVER/$_COOKIE/$_SESSION`, `if/elseif/else`,
//! `while/for/foreach/switch`, user functions, `include/require`,
//! `header()/setcookie()/session_start()`, the string/array builtins that
//! appear in such apps, and a `mysqli_*` family that talks to the lab's
//! mysqld through its JSON console.
//!
//! Not covered (by design): classes/objects, closures, references,
//! namespaces, traits, exceptions, generators. The lab apps don't use them;
//! error text says so loudly when someone tries.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

#[path = "../mysql/hash.rs"]
mod hash;

use hash::{md5_hex, sha1_hex, sha256_hex};

// ================================================================ values

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<(Val, Val)>),
    Res(i64),
}

impl Val {
    pub fn truthy(&self) -> bool {
        match self {
            Val::Null => false,
            Val::Bool(b) => *b,
            Val::Int(i) => *i != 0,
            Val::Float(f) => *f != 0.0,
            Val::Str(s) => !s.is_empty() && s != "0",
            Val::Arr(a) => !a.is_empty(),
            Val::Res(_) => true,
        }
    }

    pub fn to_display(&self) -> String {
        match self {
            Val::Null => String::new(),
            Val::Bool(b) => (if *b { "1" } else { "" }).to_string(),
            Val::Int(i) => i.to_string(),
            Val::Float(f) => fmt_php_float(*f),
            Val::Str(s) => s.clone(),
            Val::Arr(_) => "Array".to_string(),
            Val::Res(id) => format!("Resource id #{id}"),
        }
    }

    pub fn as_f64(&self) -> f64 {
        match self {
            Val::Null => 0.0,
            Val::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            Val::Int(i) => *i as f64,
            Val::Float(f) => *f,
            Val::Str(s) => {
                let t = s.trim_start();
                let end = t
                    .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-' && c != '+' && c != 'e' && c != 'E')
                    .unwrap_or(t.len());
                t[..end].parse::<f64>().unwrap_or(0.0)
            }
            Val::Arr(_) => 1.0,
            Val::Res(id) => *id as f64,
        }
    }

    pub fn as_int(&self) -> i64 {
        self.as_f64() as i64
    }

    pub fn key_text(&self) -> String {
        match self {
            Val::Str(s) => s.clone(),
            Val::Int(i) => i.to_string(),
            Val::Bool(b) => (if *b { "1" } else { "0" }).to_string(),
            Val::Float(f) => fmt_php_float(*f),
            Val::Null => String::new(),
            _ => String::new(),
        }
    }
}

pub fn fmt_php_float(f: f64) -> String {
    if f == f.trunc() && f.abs() < 1e15 {
        format!("{}", f as i64)
    } else {
        format!("{f}")
    }
}

/// PHP loose equality (==) — the subset the lab needs.
pub fn loose_eq(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Str(x), Val::Str(y)) => {
            let (nx, ny) = (num_prefix(x), num_prefix(y));
            match (nx, ny) {
                (Some(px), Some(py)) if full_numeric(x) && full_numeric(y) => px == py,
                _ => x == y,
            }
        }
        (Val::Null, Val::Str(s)) => s.is_empty(),
        (Val::Str(s), Val::Null) => s.is_empty(),
        (Val::Null, Val::Bool(b)) => !b,
        (Val::Bool(b), Val::Null) => !b,
        (Val::Bool(b), other) | (other, Val::Bool(b)) => b == &other.truthy(),
        _ => a.as_f64() == b.as_f64(),
    }
}

fn full_numeric(s: &str) -> bool {
    let t = s.trim();
    t.parse::<f64>().is_ok()
}

fn num_prefix(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok()
}

// ================================================================ JSON

pub fn json_parse(text: &str) -> Option<Val> {
    let b: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let v = json_value(&b, &mut pos)?;
    Some(v)
}

fn json_skip_ws(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn json_value(b: &[char], pos: &mut usize) -> Option<Val> {
    json_skip_ws(b, pos);
    match *pos < b.len() {
        false => None,
        true => match b[*pos] {
            '{' => {
                *pos += 1;
                let mut map = Vec::new();
                json_skip_ws(b, pos);
                if *pos < b.len() && b[*pos] == '}' {
                    *pos += 1;
                    return Some(Val::Arr(map));
                }
                loop {
                    json_skip_ws(b, pos);
                    let k = json_value(b, pos)?;
                    json_skip_ws(b, pos);
                    if *pos >= b.len() || b[*pos] != ':' {
                        return None;
                    }
                    *pos += 1;
                    let v = json_value(b, pos)?;
                    map.push((k, v));
                    json_skip_ws(b, pos);
                    match *pos < b.len() {
                        true if b[*pos] == ',' => *pos += 1,
                        true if b[*pos] == '}' => {
                            *pos += 1;
                            return Some(Val::Arr(map));
                        }
                        _ => return None,
                    }
                }
            }
            '[' => {
                *pos += 1;
                let mut arr = Vec::new();
                json_skip_ws(b, pos);
                if *pos < b.len() && b[*pos] == ']' {
                    *pos += 1;
                    return Some(Val::Arr(arr));
                }
                loop {
                    let v = json_value(b, pos)?;
                    arr.push((Val::Int(arr.len() as i64), v));
                    json_skip_ws(b, pos);
                    match *pos < b.len() {
                        true if b[*pos] == ',' => *pos += 1,
                        true if b[*pos] == ']' => {
                            *pos += 1;
                            return Some(Val::Arr(arr));
                        }
                        _ => return None,
                    }
                }
            }
            '"' => {
                *pos += 1;
                let mut s = String::new();
                while *pos < b.len() {
                    match b[*pos] {
                        '\\' => {
                            *pos += 1;
                            if *pos >= b.len() {
                                return None;
                            }
                            match b[*pos] {
                                'n' => s.push('\n'),
                                'r' => s.push('\r'),
                                't' => s.push('\t'),
                                'u' => {
                                    let hex: String =
                                        b[*pos + 1..(*pos + 5).min(b.len())].iter().collect();
                                    if let Ok(cp) = u32::from_str_radix(&hex, 16) {
                                        if let Some(c) = char::from_u32(cp) {
                                            s.push(c);
                                        }
                                    }
                                    *pos += 4;
                                }
                                other => s.push(other),
                            }
                            *pos += 1;
                        }
                        '"' => {
                            *pos += 1;
                            return Some(Val::Str(s));
                        }
                        c => {
                            s.push(c);
                            *pos += 1;
                        }
                    }
                }
                None
            }
            't' => {
                if text_at(b, pos, "true") {
                    Some(Val::Bool(true))
                } else {
                    None
                }
            }
            'f' => {
                if text_at(b, pos, "false") {
                    Some(Val::Bool(false))
                } else {
                    None
                }
            }
            'n' => {
                if text_at(b, pos, "null") {
                    Some(Val::Null)
                } else {
                    None
                }
            }
            _ => {
                let start = *pos;
                while *pos < b.len()
                    && (b[*pos].is_ascii_digit()
                        || b[*pos] == '-'
                        || b[*pos] == '+'
                        || b[*pos] == '.'
                        || b[*pos] == 'e'
                        || b[*pos] == 'E')
                {
                    *pos += 1;
                }
                if start == *pos {
                    return None;
                }
                let text: String = b[start..*pos].iter().collect();
                if text.contains('.') || text.contains('e') || text.contains('E') {
                    text.parse::<f64>().ok().map(Val::Float)
                } else {
                    text.parse::<i64>().ok().map(Val::Int)
                }
            }
        },
    }
}

fn text_at(b: &[char], pos: &mut usize, word: &str) -> bool {
    let w: Vec<char> = word.chars().collect();
    if *pos + w.len() <= b.len() && b[*pos..*pos + w.len()] == w[..] {
        *pos += w.len();
        true
    } else {
        false
    }
}

pub fn json_encode(v: &Val) -> String {
    match v {
        Val::Null => "null".into(),
        Val::Bool(b) => (if *b { "true" } else { "false" }).into(),
        Val::Int(i) => i.to_string(),
        Val::Float(f) => fmt_php_float(*f),
        Val::Str(s) => json_quote(s),
        Val::Res(id) => id.to_string(),
        Val::Arr(items) => {
            // sequential 0..n → JSON array, else object
            let sequential = items.iter().enumerate().all(|(i, (k, _))| {
                matches!(k, Val::Int(j) if *j == i as i64)
            });
            let mut out = String::new();
            if sequential {
                out.push('[');
                for (_, v) in items {
                    if out.len() > 1 {
                        out.push(',');
                    }
                    out.push_str(&json_encode(v));
                }
                out.push(']');
            } else {
                out.push('{');
                for (k, v) in items {
                    if out.len() > 1 {
                        out.push(',');
                    }
                    out.push_str(&json_quote(&k.key_text()));
                    out.push(':');
                    out.push_str(&json_encode(v));
                }
                out.push('}');
            }
            out
        }
    }
}

pub fn json_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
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

// ================================================================ runtime state

/// Session store shared across requests (keyed by PHPSESSID).
pub type Sessions = Arc<Mutex<BTreeMap<String, BTreeMap<String, Val>>>>;

/// mysqli connections and open results, per PHP run.
pub struct DbLinks {
    pub console: String,
    pub conns: BTreeMap<i64, DbConn>,
    pub results: BTreeMap<i64, DbResult>,
    next_id: i64,
    pub connect_error: String,
    pub connect_errno: i64,
}

pub struct DbConn {
    pub db: Option<String>,
}

#[derive(Default, Clone)]
pub struct DbResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
    pub affected: i64,
    pub insert_id: i64,
    pub error: String,
    pub cursor: usize,
}

impl DbLinks {
    pub fn new(console: String) -> DbLinks {
        DbLinks {
            console,
            conns: BTreeMap::new(),
            results: BTreeMap::new(),
            next_id: 1,
            connect_error: String::new(),
            connect_errno: 0,
        }
    }

    fn alloc(&mut self) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn alloc_pub(&mut self) -> i64 {
        self.alloc()
    }

    /// One SQL statement (or script) through the JSON console.
    pub fn query(&mut self, conn_id: i64, sql: &str) -> Result<i64, String> {
        let use_db = self
            .conns
            .get(&conn_id)
            .and_then(|c| c.db.clone())
            .unwrap_or_default();
        let mut stream = std::net::TcpStream::connect(&self.console)
            .map_err(|e| format!("mysqli: console connect: {e}"))?;
        use std::io::{BufRead, BufReader, Write};
        let req = match use_db.is_empty() {
            true => format!("{{\"sql\":{}}}\n", json_quote(sql)),
            false => format!(
                "{{\"sql\":{},\"use\":{}}}\n",
                json_quote(sql),
                json_quote(&use_db)
            ),
        };
        stream
            .write_all(req.as_bytes())
            .map_err(|e| format!("mysqli: console write: {e}"))?;
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|e| format!("mysqli: console read: {e}"))?;
        let parsed = json_parse(line.trim())
            .ok_or_else(|| "mysqli: console returned non-JSON".to_string())?;
        let get = |obj: &Val, key: &str| -> Option<Val> {
            match obj {
                Val::Arr(items) => items
                    .iter()
                    .find(|(k, _)| k.key_text() == key)
                    .map(|(_, v)| v.clone()),
                _ => None,
            }
        };
        let ok = get(&parsed, "ok").map(|v| v.truthy()).unwrap_or(false);
        let err = get(&parsed, "error")
            .and_then(|v| match v {
                Val::Str(s) if !s.is_empty() => Some(s),
                _ => None,
            })
            .unwrap_or_default();
        let affected = get(&parsed, "affected").map(|v| v.as_int()).unwrap_or(0);
        let insert_id = get(&parsed, "insert_id").map(|v| v.as_int()).unwrap_or(0);
        let mut result = DbResult {
            affected,
            insert_id,
            error: err,
            ..Default::default()
        };
        if ok {
            if let Some(Val::Arr(cols)) = get(&parsed, "columns") {
                result.columns = cols.iter().map(|(_k, c)| c.to_display()).collect();
            }
            if let Some(Val::Arr(rows)) = get(&parsed, "rows") {
                for (_rk, r) in &rows {
                    if let Val::Arr(cells) = r {
                        result.rows.push(
                            cells
                                .iter()
                                .map(|(_ck, c)| match c {
                                    Val::Null => None,
                                    other => Some(other.to_display()),
                                })
                                .collect(),
                        );
                    }
                }
            }
        }
        let id = self.alloc();
        self.results.insert(id, result);
        Ok(id)
    }
}

// ================================================================ interpreter

pub struct RunCtx<'a> {
    pub docroot: &'a str,
    pub script_path: String,
    pub sessions: &'a Sessions,
    pub session_id: &'a mut Option<String>,
    pub set_cookies: &'a mut Vec<String>,
    pub headers: &'a mut Vec<(String, String)>,
    pub status: &'a mut u16,
    pub db: &'a mut DbLinks,
    pub depth: usize,
}

#[derive(Debug, Clone)]
enum Tok {
    Var(String),
    Ident(String),
    Num(String),
    StrQ(String),            // single-quoted, raw
    StrD(String),            // double-quoted, raw (interpolated at eval)
    Punct(String),
    HtmlSeg(String),         // raw HTML between code blocks
    EchoTag(String),         // <?= expr ?> content
    Eof,
}

#[derive(Debug, Clone)]
enum Expr {
    Lit(Val),
    Var(String),
    Index(Box<Expr>, Box<Expr>),
    Bin(String, Box<Expr>, Box<Expr>),
    Un(String, Box<Expr>),
    Call(String, Vec<Expr>),
    ArrLit(Vec<Option<(Expr, Expr)>>), // None = append
    Isset(Vec<Expr>),
    Empty(Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Interp(String), // double-quoted string, interpolated at eval
}

#[derive(Debug, Clone)]
enum Stmt {
    Echo(Vec<Expr>),
    Expr(Expr),
    If(Vec<(Option<Expr>, Vec<Stmt>)>), // (cond, body) pairs; last cond may be None (else)
    While(Expr, Vec<Stmt>),
    For(Vec<Expr>, Vec<Expr>, Vec<Expr>, Vec<Stmt>),
    Foreach(Expr, Option<String>, Option<String>, Vec<Stmt>),
    Switch(Expr, Vec<(Vec<Expr>, Vec<Stmt>)>, Option<Vec<Stmt>>),
    FuncDef(String, Vec<String>, Vec<Stmt>),
    Return(Option<Expr>),
    Break,
    Continue,
    Include(Expr, bool), // path expression, require?
    Global(Vec<String>),
    Nop,
}

#[derive(Debug, Clone)]
enum Flow {
    Normal,
    Break,
    Continue,
    Return(Val),
    Exit,
}

struct Scope {
    vars: BTreeMap<String, Val>,
}

pub struct Interp {
    pub globals: Vec<(String, Val)>, // exported after run ($_SESSION etc.)
    pub fatal: Option<String>,
    pub output: String, // what echo/HTML produced
}

struct P<'a> {
    toks: &'a [Tok],
    pos: usize,
}

pub fn run_script(
    source: &str,
    superglobals: BTreeMap<String, Val>,
    ctx: &mut RunCtx,
) -> Interp {
    let mut toks = Vec::new();
    lex(source, &mut toks);
    let mut p = P { toks: &toks, pos: 0 };
    let mut program = Vec::new();
    while !matches!(p.peek(), Tok::Eof) {
        match p.stmt() {
            Ok(s) => program.push(s),
            Err(e) => {
                return Interp {
                    globals: Vec::new(),
                    fatal: Some(format!("PHP Parse error: {e}")),
                    output: String::new(),
                };
            }
        }
    }
    let mut scope = Scope { vars: superglobals };
    let mut funcs: BTreeMap<String, (Vec<String>, Vec<Stmt>)> = BTreeMap::new();
    let mut output = String::new();
    let flow = exec_block(&program, &mut scope, &mut funcs, ctx, &mut output);
    if let Flow::Exit = flow {
        // die/exit — output collected so far is what the request returns
    }
    let globals = export_superglobals(&scope);
    Interp { globals, fatal: None, output }
}

fn export_superglobals(scope: &Scope) -> Vec<(String, Val)> {
    scope
        .vars
        .iter()
        .filter(|(k, _)| k.starts_with('_') && k.len() > 1)
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

// ---------------------------------------------------------------- lexer

fn lex(source: &str, out: &mut Vec<Tok>) {
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0usize;
    let mut html = String::new();
    while i < chars.len() {
        // look for <?php / <?= / <?
        if chars[i] == '<'
            && i + 1 < chars.len()
            && chars[i + 1] == '?'
        {
            if !html.is_empty() {
                out.push(Tok::HtmlSeg(std::mem::take(&mut html)));
            }
            if i + 2 < chars.len() && chars[i + 2] == '=' {
                i += 3;
                let seg = read_until_close(&chars, &mut i);
                out.push(Tok::EchoTag(seg));
                continue;
            }
            // skip "php" and following whitespace
            i += 2;
            if i < chars.len() && chars[i..].iter().take(3).collect::<String>().eq_ignore_ascii_case("php") {
                i += 3;
            }
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            let seg = read_until_close(&chars, &mut i);
            lex_code(&seg, out);
            continue;
        }
        html.push(chars[i]);
        i += 1;
    }
    if !html.is_empty() {
        out.push(Tok::HtmlSeg(html));
    }
    out.push(Tok::Eof);
}

fn read_until_close(chars: &[char], i: &mut usize) -> String {
    let mut seg = String::new();
    while *i < chars.len() {
        if chars[*i] == '?' && *i + 1 < chars.len() && chars[*i + 1] == '>' {
            *i += 2;
            return seg;
        }
        seg.push(chars[*i]);
        *i += 1;
    }
    seg
}

fn lex_code(code: &str, out: &mut Vec<Tok>) {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // comments
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '#' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            continue;
        }
        if c == '$' && i + 1 < chars.len() && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_') {
            let start = i + 1;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(Tok::Var(chars[start..i].iter().collect()));
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit()) {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || chars[i] == '.'
                    || ((chars[i] == 'e' || chars[i] == 'E')
                        && i + 1 < chars.len()
                        && (chars[i + 1].is_ascii_digit()
                            || chars[i + 1] == '+'
                            || chars[i + 1] == '-')))
            {
                i += 1;
            }
            out.push(Tok::Num(chars[start..i].iter().collect()));
            continue;
        }
        if c == '\'' {
            let mut s = String::new();
            i += 1;
            while i < chars.len() && chars[i] != '\'' {
                if chars[i] == '\\' && i + 1 < chars.len() && (chars[i + 1] == '\'' || chars[i + 1] == '\\') {
                    s.push(chars[i + 1]);
                    i += 2;
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            i += 1; // closing quote
            out.push(Tok::StrQ(s));
            continue;
        }
        if c == '"' {
            let mut s = String::new();
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    match chars[i + 1] {
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        't' => s.push('\t'),
                        'v' => s.push('\u{b}'),
                        'e' => s.push('\u{1b}'),
                        '0' => s.push('\0'),
                        other => s.push(other),
                    }
                    i += 2;
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            i += 1;
            out.push(Tok::StrD(s));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' || (c as u32) > 127 {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || (chars[i] as u32) > 127) {
                i += 1;
            }
            out.push(Tok::Ident(chars[start..i].iter().collect()));
            continue;
        }
        // puncts, longest first
        let three: String = chars[i..(i + 3).min(chars.len())].iter().collect();
        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        let mut matched = false;
        for candidate in [three.as_str(), two.as_str()] {
            if matches!(
                candidate,
                "===" | "!==" | "<=>" | "**=" | "..." | "<<=" | ">>="
            ) {
                out.push(Tok::Punct(candidate.to_string()));
                i += candidate.len();
                matched = true;
                break;
            }
            if matches!(
                candidate,
                "==" | "!=" | "<=" | ">=" | "&&" | "||" | "++" | "--" | "+=" | "-=" | "*="
                    | "/=" | ".=" | "%=" | "->" | "=>" | "::" | "**"
            ) {
                out.push(Tok::Punct(candidate.to_string()));
                i += 2;
                matched = true;
                break;
            }
        }
        if matched {
            continue;
        }
        out.push(Tok::Punct(c.to_string()));
        i += 1;
    }
}

// ---------------------------------------------------------------- parser

impl<'a> P<'a> {
    fn peek(&self) -> &Tok {
        self.toks.get(self.pos).unwrap_or(&Tok::Eof)
    }

    fn next(&mut self) -> Tok {
        let t = self.toks.get(self.pos).cloned().unwrap_or(Tok::Eof);
        self.pos += 1;
        t
    }

    fn is_punct(&self, p: &str) -> bool {
        matches!(self.peek(), Tok::Punct(x) if x == p)
    }

    fn is_kw(&self, k: &str) -> bool {
        matches!(self.peek(), Tok::Ident(x) if x.eq_ignore_ascii_case(k))
    }

    fn eat_punct(&mut self, p: &str) -> bool {
        if self.is_punct(p) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn eat_kw(&mut self, k: &str) -> bool {
        if self.is_kw(k) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_punct(&mut self, p: &str) -> Result<(), String> {
        if self.eat_punct(p) {
            Ok(())
        } else {
            Err(format!("expected {p:?}, got {:?}", self.peek()))
        }
    }

    /// statement list until a closing `}` (or EOF at top level)
    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        let mut out = Vec::new();
        loop {
            match self.peek() {
                Tok::Eof => return Ok(out),
                Tok::Punct(p) if p == "}" => {
                    self.pos += 1;
                    return Ok(out);
                }
                Tok::HtmlSeg(h) => {
                    let h = h.clone();
                    self.pos += 1;
                    if !h.trim().is_empty() {
                        out.push(Stmt::Echo(vec![Expr::Lit(Val::Str(h))]));
                    }
                }
                Tok::EchoTag(code) => {
                    let code = code.clone();
                    self.pos += 1;
                    // parse the inner expression
                    let inner_toks = lex_snippet(&code);
                    let mut ip = P { toks: &inner_toks, pos: 0 };
                    let e = ip.expr()?;
                    out.push(Stmt::Echo(vec![e]));
                }
                _ => {
                    let s = self.stmt()?;
                    out.push(s);
                }
            }
        }
    }

    fn stmt(&mut self) -> Result<Stmt, String> {
        // stray HTML inside code (rare) → echo
        if let Tok::HtmlSeg(h) = self.peek() {
            let h = h.clone();
            self.pos += 1;
            return Ok(Stmt::Echo(vec![Expr::Lit(Val::Str(h))]));
        }
        if self.eat_punct(";") {
            return Ok(Stmt::Nop);
        }
        if self.is_kw("ECHO") || self.is_kw("PRINT") {
            let _ = self.next();
            let mut items = Vec::new();
            loop {
                items.push(self.expr()?);
                if self.eat_punct(",") {
                    continue;
                }
                break;
            }
            self.eat_punct(";");
            return Ok(Stmt::Echo(items));
        }
        if self.is_kw("IF") {
            return self.if_stmt();
        }
        if self.is_kw("WHILE") {
            self.pos += 1;
            self.expect_punct("(")?;
            let cond = self.expr()?;
            self.expect_punct(")")?;
            let body = self.loop_body()?;
            return Ok(Stmt::While(cond, body));
        }
        if self.is_kw("FOR") {
            self.pos += 1;
            self.expect_punct("(")?;
            let mut init = Vec::new();
            while !self.is_punct(";") && !matches!(self.peek(), Tok::Eof) {
                init.push(self.expr()?);
                if !self.eat_punct(",") {
                    break;
                }
            }
            self.expect_punct(";")?;
            let mut cond = Vec::new();
            while !self.is_punct(";") && !matches!(self.peek(), Tok::Eof) {
                cond.push(self.expr()?);
                if !self.eat_punct(",") {
                    break;
                }
            }
            self.expect_punct(";")?;
            let mut step = Vec::new();
            while !self.is_punct(")") && !matches!(self.peek(), Tok::Eof) {
                step.push(self.expr()?);
                if !self.eat_punct(",") {
                    break;
                }
            }
            self.expect_punct(")")?;
            let body = self.loop_body()?;
            return Ok(Stmt::For(init, cond, step, body));
        }
        if self.is_kw("FOREACH") {
            self.pos += 1;
            self.expect_punct("(")?;
            let subject = self.expr()?;
            self.expect_kw2("AS")?;
            let first = match self.next() {
                Tok::Var(v) => v,
                other => return Err(format!("foreach: expected variable, got {other:?}")),
            };
            let mut second: Option<String> = None;
            if self.eat_punct("=>") {
                second = Some(match self.next() {
                    Tok::Var(v) => v,
                    other => return Err(format!("foreach: expected variable, got {other:?}")),
                });
            }
            self.expect_punct(")")?;
            let body = self.loop_body()?;
            return Ok(match second {
                Some(k) => Stmt::Foreach(subject, Some(first), Some(k), body),
                None => Stmt::Foreach(subject, None, Some(first), body),
            });
        }
        if self.is_kw("SWITCH") {
            self.pos += 1;
            self.expect_punct("(")?;
            let subject = self.expr()?;
            self.expect_punct(")")?;
            self.expect_punct("{")?;
            let mut arms: Vec<(Vec<Expr>, Vec<Stmt>)> = Vec::new();
            let mut default: Option<Vec<Stmt>> = None;
            loop {
                if self.is_punct("}") {
                    self.pos += 1;
                    break;
                }
                if matches!(self.peek(), Tok::Eof) {
                    break;
                }
                if self.is_kw("CASE") {
                    self.pos += 1;
                    let mut conds = vec![self.expr()?];
                    while self.eat_punct(",") {
                        conds.push(self.expr()?);
                    }
                    // case cond: ':' or ';'
                    let _ = self.eat_punct(":") || self.eat_punct(";");
                    let mut body = Vec::new();
                    while !(self.is_kw("CASE") || self.is_kw("DEFAULT") || self.is_punct("}")) {
                        if matches!(self.peek(), Tok::Eof) {
                            break;
                        }
                        let s = self.stmt()?;
                        body.push(s);
                    }
                    arms.push((conds, body));
                    continue;
                }
                if self.is_kw("DEFAULT") {
                    self.pos += 1;
                    let _ = self.eat_punct(":") || self.eat_punct(";");
                    let mut body = Vec::new();
                    while !(self.is_kw("CASE") || self.is_kw("DEFAULT") || self.is_punct("}")) {
                        if matches!(self.peek(), Tok::Eof) {
                            break;
                        }
                        let s = self.stmt()?;
                        body.push(s);
                    }
                    default = Some(body);
                    continue;
                }
                let s = self.stmt()?;
                if let Stmt::Nop = s {
                    continue;
                }
                // stray statement before first case — treat as its own arm executed always
                arms.push((vec![], vec![s]));
            }
            return Ok(Stmt::Switch(subject, arms, default));
        }
        if self.is_kw("FUNCTION") {
            self.pos += 1;
            let name = match self.next() {
                Tok::Ident(n) => n,
                other => return Err(format!("function: expected name, got {other:?}")),
            };
            self.expect_punct("(")?;
            let mut params = Vec::new();
            while !self.is_punct(")") {
                match self.next() {
                    Tok::Var(v) => params.push(v),
                    Tok::Punct(p) if p == "," => continue,
                    Tok::Ident(k) if k.eq_ignore_ascii_case("DEFAULT") => {
                        // foo($a = 1) — swallow default literal
                        self.eat_punct("=");
                        let _ = self.expr()?;
                    }
                    other => return Err(format!("function {name}: bad param {other:?}")),
                }
            }
            self.expect_punct(")")?;
            self.expect_punct("{")?;
            let body = self.block()?;
            return Ok(Stmt::FuncDef(name, params, body));
        }
        if self.is_kw("RETURN") {
            self.pos += 1;
            let v = if self.is_punct(";") {
                None
            } else {
                Some(self.expr()?)
            };
            self.eat_punct(";");
            return Ok(Stmt::Return(v));
        }
        if self.is_kw("BREAK") {
            self.pos += 1;
            self.eat_punct(";");
            return Ok(Stmt::Break);
        }
        if self.is_kw("CONTINUE") {
            self.pos += 1;
            self.eat_punct(";");
            return Ok(Stmt::Continue);
        }
        if self.is_kw("DIE") || self.is_kw("EXIT") {
            self.pos += 1;
            if !self.is_punct(";") && !matches!(self.peek(), Tok::Eof) {
                let _ = self.expr()?;
            }
            self.eat_punct(";");
            return Ok(Stmt::Return(Some(Expr::Call("__exit".into(), vec![]))));
        }
        if self.is_kw("GLOBAL") {
            self.pos += 1;
            let mut names = Vec::new();
            while let Tok::Var(v) = self.next() {
                names.push(v);
                if !self.eat_punct(",") {
                    break;
                }
            }
            self.eat_punct(";");
            return Ok(Stmt::Global(names));
        }
        if self.is_kw("INCLUDE") || self.is_kw("REQUIRE") || self.is_kw("INCLUDE_ONCE") || self.is_kw("REQUIRE_ONCE") {
            let kw = match self.peek() {
                Tok::Ident(k) => k.to_uppercase(),
                _ => String::new(),
            };
            self.pos += 1;
            let require = kw.starts_with("REQUIRE");
            let path = self.expr()?; // INCLUDE 'f.php' and INCLUDE('f.php') both
            self.eat_punct(";");
            return Ok(Stmt::Include(path, require));
        }
        // expression statement (assignments, calls, increments)
        let e = self.expr()?;
        self.eat_punct(";");
        return Ok(Stmt::Expr(e));
    }

    fn expect_kw2(&mut self, k: &str) -> Result<(), String> {
        if self.eat_kw(k) {
            Ok(())
        } else {
            Err(format!("expected {k}"))
        }
    }

    fn if_stmt(&mut self) -> Result<Stmt, String> {
        self.pos += 1; // IF
        self.expect_punct("(")?;
        let cond = self.expr()?;
        self.expect_punct(")")?;
        let body = self.stmt_or_block()?;
        let mut arms = vec![(Some(cond), body)];
        loop {
            if self.is_kw("ELSEIF") {
                self.pos += 1;
                self.expect_punct("(")?;
                let c = self.expr()?;
                self.expect_punct(")")?;
                let b = self.stmt_or_block()?;
                arms.push((Some(c), b));
                continue;
            }
            if self.is_kw("ELSE") {
                self.pos += 1;
                if self.is_kw("IF") {
                    self.pos += 1;
                    self.expect_punct("(")?;
                    let c = self.expr()?;
                    self.expect_punct(")")?;
                    let b = self.stmt_or_block()?;
                    arms.push((Some(c), b));
                    continue;
                }
                let b = self.stmt_or_block()?;
                arms.push((None, b));
            }
            break;
        }
        Ok(Stmt::If(arms))
    }

    fn stmt_or_block(&mut self) -> Result<Vec<Stmt>, String> {
        if self.is_punct("{") {
            self.pos += 1;
            self.block()
        } else if let Tok::HtmlSeg(_) = self.peek() {
            // HTML between braces-free if body
            let mut out = Vec::new();
            while let Tok::HtmlSeg(h) = self.peek() {
                let h = h.clone();
                self.pos += 1;
                if !h.trim().is_empty() {
                    out.push(Stmt::Echo(vec![Expr::Lit(Val::Str(h))]));
                }
            }
            Ok(out)
        } else {
            let s = self.stmt()?;
            Ok(vec![s])
        }
    }

    fn loop_body(&mut self) -> Result<Vec<Stmt>, String> {
        if self.is_punct("{") {
            self.pos += 1;
            self.block()
        } else if self.is_punct(";") {
            self.pos += 1;
            Ok(vec![])
        } else {
            let s = self.stmt()?;
            Ok(vec![s])
        }
    }

    // ---- expressions ----

    pub fn expr(&mut self) -> Result<Expr, String> {
        self.assign()
    }

    fn assign(&mut self) -> Result<Expr, String> {
        let lhs = self.ternary()?;
        // compound or plain assignment: target must be var/index
        let op = if self.is_punct("=") {
            "="
        } else if self.is_punct("+=") {
            "+="
        } else if self.is_punct("-=") {
            "-="
        } else if self.is_punct("*=") {
            "*="
        } else if self.is_punct("/=") {
            "/="
        } else if self.is_punct(".=") {
            ".="
        } else if self.is_punct("%=") {
            "%="
        } else {
            ""
        };
        if !op.is_empty() {
            self.pos += 1;
            let rhs = self.assign()?;
            return Ok(Expr::Bin(op.to_string(), Box::new(lhs), Box::new(rhs)));
        }
        Ok(lhs)
    }

    fn ternary(&mut self) -> Result<Expr, String> {
        let cond = self.binary_or(0)?;
        if self.is_punct("?") {
            self.pos += 1;
            let then = self.assign()?;
            self.expect_punct(":")?;
            let els = self.assign()?;
            return Ok(Expr::Ternary(Box::new(cond), Box::new(then), Box::new(els)));
        }
        Ok(cond)
    }

    fn binary_or(&mut self, min_prec: u8) -> Result<Expr, String> {
        let mut left = self.unary()?;
        loop {
            let (op, prec) = match self.peek() {
                Tok::Punct(p) => match p.as_str() {
                    "||" => ("||", 1),
                    "&&" => ("&&", 2),
                    "==" => ("==", 3),
                    "===" => ("===", 3),
                    "!=" => ("!=", 3),
                    "!==" => ("!==", 3),
                    "<" => ("<", 4),
                    ">" => (">", 4),
                    "<=" => ("<=", 4),
                    ">=" => (">=", 4),
                    "<=>" => ("<=>", 4),
                    "." => (".", 5),
                    "+" => ("+", 6),
                    "-" => ("-", 6),
                    "*" => ("*", 7),
                    "/" => ("/", 7),
                    "%" => ("%", 7),
                    "**" => ("**", 8),
                    _ => break,
                },
                Tok::Ident(k) if k.eq_ignore_ascii_case("AND") => ("&&", 1),
                Tok::Ident(k) if k.eq_ignore_ascii_case("OR") => ("||", 1),
                Tok::Ident(k) if k.eq_ignore_ascii_case("XOR") => ("||", 1),
                _ => break,
            };
            if prec < min_prec {
                break;
            }
            self.pos += 1;
            let right = self.binary_or(prec + 1)?;
            left = Expr::Bin(op.to_string(), Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.is_punct("!") {
            self.pos += 1;
            return Ok(Expr::Un("!".into(), Box::new(self.unary()?)));
        }
        if self.is_punct("-") {
            self.pos += 1;
            return Ok(Expr::Un("neg".into(), Box::new(self.unary()?)));
        }
        if self.is_punct("+") {
            self.pos += 1;
            return self.unary();
        }
        if self.is_punct("++") {
            self.pos += 1;
            let target = self.unary()?;
            return Ok(Expr::Bin("++pre".into(), Box::new(target), Box::new(Expr::Lit(Val::Int(1)))));
        }
        if self.is_punct("--") {
            self.pos += 1;
            let target = self.unary()?;
            return Ok(Expr::Bin("--pre".into(), Box::new(target), Box::new(Expr::Lit(Val::Int(1)))));
        }
        if self.is_kw("ISSET") {
            self.pos += 1;
            self.expect_punct("(")?;
            let mut args = Vec::new();
            while !self.is_punct(")") {
                args.push(self.expr()?);
                if !self.eat_punct(",") {
                    break;
                }
            }
            self.expect_punct(")")?;
            return Ok(Expr::Isset(args));
        }
        if self.is_kw("EMPTY") {
            self.pos += 1;
            self.expect_punct("(")?;
            let e = self.expr()?;
            self.expect_punct(")")?;
            return Ok(Expr::Empty(Box::new(e)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, String> {
        let mut e = self.primary()?;
        loop {
            if self.is_punct("[") {
                self.pos += 1;
                let idx = if self.is_punct("]") {
                    Expr::Lit(Val::Null) // $a[] = x handled in Bin
                } else {
                    self.expr()?
                };
                self.expect_punct("]")?;
                e = Expr::Index(Box::new(e), Box::new(idx));
                continue;
            }
            if self.is_punct("++") {
                self.pos += 1;
                e = Expr::Bin("++post".into(), Box::new(e), Box::new(Expr::Lit(Val::Int(1))));
                continue;
            }
            if self.is_punct("--") {
                self.pos += 1;
                e = Expr::Bin("--post".into(), Box::new(e), Box::new(Expr::Lit(Val::Int(1))));
                continue;
            }
            break;
        }
        Ok(e)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Tok::Var(v) => Ok(Expr::Var(v)),
            Tok::Num(n) => {
                if n.contains('.') || n.contains('e') || n.contains('E') {
                    Ok(Expr::Lit(Val::Float(n.parse::<f64>().map_err(|e| e.to_string())?)))
                } else {
                    Ok(Expr::Lit(Val::Int(n.parse::<i64>().map_err(|e| e.to_string())?)))
                }
            }
            Tok::StrQ(s) => Ok(Expr::Lit(Val::Str(s))),
            Tok::StrD(s) => Ok(Expr::Interp(s)),
            Tok::Punct(p) if p == "(" => {
                let e = self.expr()?;
                self.expect_punct(")")?;
                Ok(e)
            }
            Tok::Punct(p) if p == "[" => {
                let mut items: Vec<Option<(Expr, Expr)>> = Vec::new();
                while !self.is_punct("]") && !matches!(self.peek(), Tok::Eof) {
                    if self.eat_punct(",") {
                        continue;
                    }
                    let first = self.expr()?;
                    if self.eat_punct("=>") {
                        let v = self.expr()?;
                        items.push(Some((first, v)));
                    } else {
                        // append entry: NULL key marks auto-index
                        items.push(Some((Expr::Lit(Val::Null), first)));
                    }
                }
                self.expect_punct("]")?;
                Ok(Expr::ArrLit(items))
            }
            Tok::Ident(k) => {
                let up = k.to_uppercase();
                match up.as_str() {
                    "TRUE" => return Ok(Expr::Lit(Val::Bool(true))),
                    "FALSE" => return Ok(Expr::Lit(Val::Bool(false))),
                    "NULL" => return Ok(Expr::Lit(Val::Null)),
                    "ISSET" => {
                        self.expect_punct("(")?;
                        let mut args = Vec::new();
                        while !self.is_punct(")") {
                            args.push(self.expr()?);
                            if !self.eat_punct(",") {
                                break;
                            }
                        }
                        self.expect_punct(")")?;
                        return Ok(Expr::Isset(args));
                    }
                    "EMPTY" => {
                        self.expect_punct("(")?;
                        let e = self.expr()?;
                        self.expect_punct(")")?;
                        return Ok(Expr::Empty(Box::new(e)));
                    }
                    _ => {}
                }
                if up == "ARRAY" && self.is_punct("(") {
                    // array("k" => v, "k2" => v2) / array(v1, v2) — array literal
                    self.pos += 1;
                    let mut items: Vec<Option<(Expr, Expr)>> = Vec::new();
                    while !self.is_punct(")") && !matches!(self.peek(), Tok::Eof) {
                        if self.eat_punct(",") {
                            continue;
                        }
                        let first = self.expr()?;
                        if self.eat_punct("=>") {
                            let v = self.expr()?;
                            items.push(Some((first, v)));
                        } else {
                            items.push(Some((Expr::Lit(Val::Null), first)));
                        }
                    }
                    self.expect_punct(")")?;
                    return Ok(Expr::ArrLit(items));
                }
                if self.is_punct("(") {
                    self.pos += 1;
                    let mut args = Vec::new();
                    while !self.is_punct(")") {
                        args.push(self.expr()?);
                        if !self.eat_punct(",") {
                            break;
                        }
                    }
                    self.expect_punct(")")?;
                    return Ok(Expr::Call(k, args));
                }
                // constants like PHP_EOL
                Ok(Expr::Call(k, vec![]))
            }
            other => Err(format!("unexpected token {other:?} in expression")),
        }
    }
}

/// lex a `<?= ?>` fragment (no HTML inside)
fn lex_snippet(code: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    lex_code(code, &mut out);
    out.push(Tok::Eof);
    out
}

// ---------------------------------------------------------------- exec

type Funcs = BTreeMap<String, (Vec<String>, Vec<Stmt>)>;

fn exec_block(
    block: &[Stmt],
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Flow {
    for s in block {
        let flow = exec_stmt(s, scope, funcs, ctx, out);
        if !matches!(flow, Flow::Normal) {
            return flow;
        }
    }
    Flow::Normal
}

fn exec_stmt(
    stmt: &Stmt,
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Flow {
    match stmt {
        Stmt::Nop => Flow::Normal,
        Stmt::Echo(items) => {
            for e in items {
                match eval(e, scope, funcs, ctx, out) {
                    Ok(v) => out.push_str(&v.to_display()),
                    Err(e) => return fatal(e, out),
                }
            }
            Flow::Normal
        }
        Stmt::Expr(e) => match eval(e, scope, funcs, ctx, out) {
            Ok(_) => Flow::Normal,
            Err(e) => fatal(e, out),
        },
        Stmt::If(arms) => {
            for (cond, body) in arms {
                let hit = match cond {
                    Some(c) => match eval(c, scope, funcs, ctx, out) {
                        Ok(v) => v.truthy(),
                        Err(e) => return fatal(e, out),
                    },
                    None => true,
                };
                if hit {
                    return exec_block(body, scope, funcs, ctx, out);
                }
            }
            Flow::Normal
        }
        Stmt::While(cond, body) => {
            loop {
                match eval(cond, scope, funcs, ctx, out) {
                    Ok(v) => {
                        if !v.truthy() {
                            break;
                        }
                    }
                    Err(e) => return fatal(e, out),
                }
                match exec_block(body, scope, funcs, ctx, out) {
                    Flow::Break => break,
                    Flow::Return(v) => return Flow::Return(v),
                    Flow::Exit => return Flow::Exit,
                    _ => {}
                }
            }
            Flow::Normal
        }
        Stmt::For(init, cond, step, body) => {
            for e in init {
                if let Err(e) = eval(e, scope, funcs, ctx, out) {
                    return fatal(e, out);
                }
            }
            loop {
                if !cond.is_empty() {
                    let mut alive = false;
                    for c in cond {
                        match eval(c, scope, funcs, ctx, out) {
                            Ok(v) => {
                                alive = v.truthy();
                            }
                            Err(e) => return fatal(e, out),
                        }
                        if !alive {
                            break;
                        }
                    }
                    if cond.len() > 0 && !alive {
                        break;
                    }
                }
                match exec_block(body, scope, funcs, ctx, out) {
                    Flow::Break => break,
                    Flow::Return(v) => return Flow::Return(v),
                    Flow::Exit => return Flow::Exit,
                    _ => {}
                }
                for e in step {
                    if let Err(e) = eval(e, scope, funcs, ctx, out) {
                        return fatal(e, out);
                    }
                }
            }
            Flow::Normal
        }
        Stmt::Foreach(subject, key_var, val_var, body) => {
            let subj = match eval(subject, scope, funcs, ctx, out) {
                Ok(v) => v,
                Err(e) => return fatal(e, out),
            };
            let items = match subj {
                Val::Arr(a) => a,
                Val::Null => Vec::new(),
                other => {
                    let _ = other;
                    return fatal("foreach: subject is not an array".into(), out);
                }
            };
            for (k, v) in items {
                if let Some(kv) = key_var {
                    scope.vars.insert(kv.clone(), k.clone());
                }
                scope.vars.insert(val_var.clone().unwrap(), v.clone());
                match exec_block(body, scope, funcs, ctx, out) {
                    Flow::Break => break,
                    Flow::Return(vv) => return Flow::Return(vv),
                    Flow::Exit => return Flow::Exit,
                    _ => {}
                }
            }
            Flow::Normal
        }
        Stmt::Switch(subject, arms, default) => {
            let subj = match eval(subject, scope, funcs, ctx, out) {
                Ok(v) => v,
                Err(e) => return fatal(e, out),
            };
            let mut chosen: Option<&Vec<Stmt>> = None;
            'outer: for (conds, body) in arms {
                for c in conds {
                    match eval(c, scope, funcs, ctx, out) {
                        Ok(v) => {
                            if loose_eq(&subj, &v) {
                                chosen = Some(body);
                                break 'outer;
                            }
                        }
                        Err(e) => return fatal(e, out),
                    }
                }
            }
            let body = match chosen {
                Some(b) => b,
                None => match default {
                    Some(d) => d,
                    None => return Flow::Normal,
                },
            };
            match exec_block(body, scope, funcs, ctx, out) {
                Flow::Return(v) => Flow::Return(v),
                Flow::Exit => Flow::Exit,
                _ => Flow::Normal,
            }
        }
        Stmt::FuncDef(name, params, body) => {
            funcs.insert(name.to_lowercase(), (params.clone(), body.clone()));
            Flow::Normal
        }
        Stmt::Return(e) => {
            // die/exit were parsed as Return(Call("__exit"))
            if let Some(Expr::Call(n, _)) = e {
                if n == "__exit" {
                    return Flow::Exit;
                }
            }
            let v = match e {
                Some(x) => match eval(x, scope, funcs, ctx, out) {
                    Ok(v) => v,
                    Err(e) => return fatal(e, out),
                },
                None => Val::Null,
            };
            Flow::Return(v)
        }
        Stmt::Break => Flow::Break,
        Stmt::Continue => Flow::Continue,
        Stmt::Global(names) => {
            // globals() semantics: mark names so writes land in the global map —
            // lab simplification: they are already the single scope
            let _ = names;
            Flow::Normal
        }
        Stmt::Include(path_expr, require) => {
            let path_v = match eval(path_expr, scope, funcs, ctx, out) {
                Ok(v) => v.to_display(),
                Err(e) => return fatal(e, out),
            };
            let base = std::path::Path::new(&ctx.script_path)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_default();
            let direct = base.join(&path_v);
            let in_docroot = std::path::Path::new(ctx.docroot).join(&path_v);
            let path = if direct.is_file() {
                direct
            } else if in_docroot.is_file() {
                in_docroot
            } else {
                let msg = format!("include({path_v}): failed opening");
                if *require {
                    return fatal(format!("PHP Fatal error: {msg}"), out);
                }
                out.push_str(&format!("PHP Warning: {msg}\n"));
                return Flow::Normal;
            };
            let src = match std::fs::read_to_string(&path) {
                Ok(s) => s,
                Err(e) => {
                    let msg = format!("include({}): {e}", path.display());
                    if *require {
                        return fatal(format!("PHP Fatal error: {msg}"), out);
                    }
                    out.push_str(&format!("PHP Warning: {msg}\n"));
                    return Flow::Normal;
                }
            };
            let saved_script = ctx.script_path.clone();
            ctx.script_path = path.display().to_string();
            let mut toks = Vec::new();
            lex(&src, &mut toks);
            let mut p = P { toks: &toks, pos: 0 };
            let mut sub = Vec::new();
            let mut parse_err = None;
            while !matches!(p.peek(), Tok::Eof) {
                match p.stmt() {
                    Ok(s) => sub.push(s),
                    Err(e) => {
                        parse_err = Some(e);
                        break;
                    }
                }
            }
            ctx.script_path = saved_script;
            if let Some(e) = parse_err {
                return fatal(format!("PHP Parse error in include: {e}"), out);
            }
            exec_block(&sub, scope, funcs, ctx, out)
        }
    }
}

fn fatal(msg: String, out: &mut String) -> Flow {
    out.push_str(&format!("PHP Fatal error: {msg}\n"));
    Flow::Exit
}

// ---------------------------------------------------------------- eval

fn eval(
    e: &Expr,
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Result<Val, String> {
    match e {
        Expr::Lit(v) => Ok(v.clone()),
        Expr::Var(name) => Ok(scope.vars.get(name).cloned().unwrap_or(Val::Null)),
        Expr::Interp(raw) => interpolate(raw, scope, funcs, ctx, out),
        Expr::Index(subject, idx) => {
            let s = eval(subject, scope, funcs, ctx, out)?;
            let i = eval(idx, scope, funcs, ctx, out)?;
            index_read(&s, &i)
        }
        Expr::Ternary(c, t, f) => {
            let cv = eval(c, scope, funcs, ctx, out)?;
            if cv.truthy() {
                eval(t, scope, funcs, ctx, out)
            } else {
                eval(f, scope, funcs, ctx, out)
            }
        }
        Expr::Isset(args) => {
            for a in args {
                let ok = match a {
                    Expr::Var(name) => matches!(scope.vars.get(name), Some(v) if *v != Val::Null),
                    Expr::Index(sub, idx) => {
                        let s = eval(sub, scope, funcs, ctx, out)?;
                        let i = eval(idx, scope, funcs, ctx, out)?;
                        match s {
                            Val::Arr(items) => items
                                .iter()
                                .any(|(k, v)| k.key_text() == i.key_text() && *v != Val::Null),
                            _ => false,
                        }
                    }
                    _ => false,
                };
                if !ok {
                    return Ok(Val::Bool(false));
                }
            }
            Ok(Val::Bool(true))
        }
        Expr::Empty(inner) => {
            let v = match inner.as_ref() {
                Expr::Var(name) => scope.vars.get(name).cloned().unwrap_or(Val::Null),
                Expr::Index(sub, idx) => {
                    let s = eval(sub, scope, funcs, ctx, out)?;
                    let i = eval(idx, scope, funcs, ctx, out)?;
                    index_read(&s, &i).unwrap_or(Val::Null)
                }
                other => eval(other, scope, funcs, ctx, out)?,
            };
            Ok(Val::Bool(!v.truthy()))
        }
        Expr::ArrLit(items) => {
            let mut arr = Vec::new();
            for it in items {
                let (k, v) = match it {
                    Some((k, v)) => (k, v),
                    None => continue,
                };
                let kv = eval(k, scope, funcs, ctx, out)?;
                let vv = eval(v, scope, funcs, ctx, out)?;
                if kv == Val::Null {
                    // auto-index append
                    arr.push((Val::Int(arr.len() as i64), vv));
                } else {
                    arr.push((kv, vv));
                }
            }
            Ok(Val::Arr(arr))
        }
        Expr::Un(op, inner) => {
            let v = eval(inner, scope, funcs, ctx, out)?;
            match op.as_str() {
                "!" => Ok(Val::Bool(!v.truthy())),
                "neg" => Ok(match v {
                    Val::Int(i) => Val::Int(-i),
                    Val::Float(f) => Val::Float(-f),
                    other => Val::Int(-other.as_int()),
                }),
                _ => Ok(Val::Null),
            }
        }
        Expr::Bin(op, l, r) => binop(op, l, r, scope, funcs, ctx, out),
        Expr::Call(name, args) => call(name, args, scope, funcs, ctx, out),
    }
}

fn interpolate(
    raw: &str,
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Result<Val, String> {
    let chars: Vec<char> = raw.chars().collect();
    let mut res = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '$' && i + 1 < chars.len() && (chars[i + 1].is_ascii_alphabetic() || chars[i + 1] == '_') {
            let start = i + 1;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            // optional ['key'] inside interpolation
            let mut key: Option<String> = None;
            if i + 1 < chars.len() && chars[i] == '[' && chars[i + 1] == '\'' {
                i += 2;
                let ks = i;
                while i < chars.len() && chars[i] != '\'' {
                    i += 1;
                }
                key = Some(chars[ks..i].iter().collect());
                if i < chars.len() {
                    i += 1; // closing '
                }
                if i < chars.len() && chars[i] == ']' {
                    i += 1;
                }
            }
            let v = scope.vars.get(&name).cloned().unwrap_or(Val::Null);
            match key {
                Some(k) => {
                    if let Val::Arr(items) = &v {
                        let found = items
                            .iter()
                            .find(|(ik, _)| ik.key_text() == k)
                            .map(|(_, iv)| iv.clone())
                            .unwrap_or(Val::Null);
                        res.push_str(&found.to_display());
                    }
                }
                None => res.push_str(&v.to_display()),
            }
            continue;
        }
        if c == '{' && i + 1 < chars.len() && chars[i + 1] == '$' {
            // {$expr} — find matching brace, lex + eval
            let mut depth = 0usize;
            let start = i + 1;
            let mut j = i;
            while j < chars.len() {
                if chars[j] == '{' {
                    depth += 1;
                } else if chars[j] == '}' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            let snippet: String = chars[start..j.min(chars.len())].iter().collect();
            i = j + 1;
            let toks = lex_snippet(&snippet);
            let mut p = P { toks: &toks, pos: 0 };
            match p.expr() {
                Ok(e) => {
                    let v = eval(&e, scope, funcs, ctx, out)?;
                    res.push_str(&v.to_display());
                }
                Err(_) => {}
            }
            continue;
        }
        res.push(c);
        i += 1;
    }
    Ok(Val::Str(res))
}

fn index_read(s: &Val, i: &Val) -> Result<Val, String> {
    match s {
        Val::Arr(items) => {
            let key = i.key_text();
            for (k, v) in items {
                if k.key_text() == key {
                    return Ok(v.clone());
                }
            }
            Ok(Val::Null)
        }
        Val::Str(text) => {
            let n = i.as_int();
            let chars: Vec<char> = text.chars().collect();
            Ok(match chars.get(n.max(0) as usize) {
                Some(c) => Val::Str(c.to_string()),
                None => Val::Null,
            })
        }
        Val::Null => Ok(Val::Null),
        _ => Err("cannot use a scalar value as an array".into()),
    }
}

fn index_write(
    _scope: &mut Scope,
    _target: &Expr,
    _val: Val,
) -> Result<(), String> {
    // superseded by index_write_target (which can evaluate index expressions);
    // kept private-unused to document the assignment path
    Err("index_write is superseded".into())
}

fn binop(
    op: &str,
    l: &Expr,
    r: &Expr,
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Result<Val, String> {
    match op {
        "=" => {
            let val = eval(r, scope, funcs, ctx, out)?;
            index_write_target(l, scope, val.clone(), funcs, ctx, out)?;
            Ok(val)
        }
        ".=" | "+=" | "-=" | "*=" | "/=" | "%=" => {
            let cur = eval(l, scope, funcs, ctx, out)?;
            let rhs = eval(r, scope, funcs, ctx, out)?;
            let val = match op {
                ".=" => Val::Str(format!("{}{}", cur.to_display(), rhs.to_display())),
                "+=" => Val::Int(cur.as_int() + rhs.as_int()),
                "-=" => Val::Int(cur.as_int() - rhs.as_int()),
                "*=" => Val::Float(cur.as_f64() * rhs.as_f64()),
                "/=" => Val::Float(cur.as_f64() / rhs.as_f64()),
                _ => Val::Int(cur.as_int() % rhs.as_int()),
            };
            index_write_target(l, scope, val.clone(), funcs, ctx, out)?;
            Ok(val)
        }
        "++pre" => {
            let cur = eval(l, scope, funcs, ctx, out)?;
            let v = Val::Int(cur.as_int() + 1);
            index_write_target(l, scope, v.clone(), funcs, ctx, out)?;
            Ok(v)
        }
        "--pre" => {
            let cur = eval(l, scope, funcs, ctx, out)?;
            let v = Val::Int(cur.as_int() - 1);
            index_write_target(l, scope, v.clone(), funcs, ctx, out)?;
            Ok(v)
        }
        "++post" => {
            let cur = eval(l, scope, funcs, ctx, out)?;
            index_write_target(l, scope, Val::Int(cur.as_int() + 1), funcs, ctx, out)?;
            Ok(cur)
        }
        "--post" => {
            let cur = eval(l, scope, funcs, ctx, out)?;
            index_write_target(l, scope, Val::Int(cur.as_int() - 1), funcs, ctx, out)?;
            Ok(cur)
        }
        "&&" => {
            let lv = eval(l, scope, funcs, ctx, out)?;
            Ok(Val::Bool(lv.truthy() && {
                let rv = eval(r, scope, funcs, ctx, out)?;
                rv.truthy()
            }))
        }
        "||" => {
            let lv = eval(l, scope, funcs, ctx, out)?;
            if lv.truthy() {
                return Ok(Val::Bool(true));
            }
            let rv = eval(r, scope, funcs, ctx, out)?;
            Ok(Val::Bool(rv.truthy()))
        }
        "===" => {
            let lv = eval(l, scope, funcs, ctx, out)?;
            let rv = eval(r, scope, funcs, ctx, out)?;
            Ok(Val::Bool(strict_eq(&lv, &rv)))
        }
        "!==" => {
            let lv = eval(l, scope, funcs, ctx, out)?;
            let rv = eval(r, scope, funcs, ctx, out)?;
            Ok(Val::Bool(!strict_eq(&lv, &rv)))
        }
        _ => {
            let lv = eval(l, scope, funcs, ctx, out)?;
            let rv = eval(r, scope, funcs, ctx, out)?;
            Ok(match op {
                "." => Val::Str(format!("{}{}", lv.to_display(), rv.to_display())),
                "+" => Val::Int(lv.as_int() + rv.as_int()),
                "-" => Val::Int(lv.as_int() - rv.as_int()),
                "*" => Val::Float(lv.as_f64() * rv.as_f64()),
                "/" => Val::Float(lv.as_f64() / rv.as_f64()),
                "%" => Val::Int(lv.as_int() % rv.as_int()),
                "**" => Val::Float(lv.as_f64().powf(rv.as_f64())),
                "==" => Val::Bool(loose_eq(&lv, &rv)),
                "!=" => Val::Bool(!loose_eq(&lv, &rv)),
                "<" | ">" | "<=" | ">=" | "<=>" => {
                    let ord = compare(&lv, &rv);
                    Val::Int(match op {
                        "<" => (ord == std::cmp::Ordering::Less) as i64,
                        ">" => (ord == std::cmp::Ordering::Greater) as i64,
                        "<=" => (ord != std::cmp::Ordering::Greater) as i64,
                        ">=" => (ord != std::cmp::Ordering::Less) as i64,
                        _ => match ord {
                            std::cmp::Ordering::Less => -1,
                            std::cmp::Ordering::Greater => 1,
                            _ => 0,
                        },
                    })
                }
                _ => Val::Null,
            })
        }
    }
}

fn index_write_target(
    target: &Expr,
    scope: &mut Scope,
    val: Val,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Result<(), String> {
    match target {
        Expr::Var(name) => {
            scope.vars.insert(name.clone(), val);
            Ok(())
        }
        Expr::Index(sub, idx) => {
            let key_i = eval(idx, scope, funcs, ctx, out)?;
            let key = key_i.key_text();
            match sub.as_ref() {
                Expr::Var(name) => {
                    let append = key.is_empty();
                    let entry = scope.vars.entry(name.clone()).or_insert(Val::Arr(Vec::new()));
                    if !matches!(entry, Val::Arr(_)) {
                        *entry = Val::Arr(Vec::new());
                    }
                    if let Val::Arr(items) = entry {
                        if append {
                            items.push((Val::Int(items.len() as i64), val));
                        } else if let Some(slot) =
                            items.iter_mut().find(|(k, _)| k.key_text() == key)
                        {
                            slot.1 = val;
                        } else {
                            items.push((key_i, val));
                        }
                    }
                    Ok(())
                }
                _ => Err("cannot write into a nested expression target".into()),
            }
        }
        _ => Err("invalid assignment target".into()),
    }
}

fn strict_eq(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Null, Val::Null) => true,
        (Val::Bool(x), Val::Bool(y)) => x == y,
        (Val::Int(x), Val::Int(y)) => x == y,
        (Val::Float(x), Val::Float(y)) => x == y,
        (Val::Str(x), Val::Str(y)) => x == y,
        (Val::Arr(x), Val::Arr(y)) => x.len() == y.len(),
        (Val::Res(x), Val::Res(y)) => x == y,
        _ => false,
    }
}

fn compare(a: &Val, b: &Val) -> std::cmp::Ordering {
    match (a, b) {
        (Val::Str(x), Val::Str(y)) => {
            if full_numeric(x) && full_numeric(y) {
                let (nx, ny) = (x.trim().parse::<f64>(), y.trim().parse::<f64>());
                if let (Ok(px), Ok(py)) = (nx, ny) {
                    return px.partial_cmp(&py).unwrap_or(std::cmp::Ordering::Equal);
                }
            }
            x.cmp(y)
        }
        _ => a.as_f64().partial_cmp(&b.as_f64()).unwrap_or(std::cmp::Ordering::Equal),
    }
}

// ---------------------------------------------------------------- calls

fn call(
    name: &str,
    args: &[Expr],
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Result<Val, String> {
    // user-defined functions win
    let key = name.to_lowercase();
    if let Some((params, body)) = funcs.get(&key).cloned() {
        let mut argvals = Vec::new();
        for a in args {
            argvals.push(eval(a, scope, funcs, ctx, out)?);
        }
        let mut locals = Scope { vars: BTreeMap::new() };
        for (i, p) in params.iter().enumerate() {
            locals.vars.insert(p.clone(), argvals.get(i).cloned().unwrap_or(Val::Null));
        }
        let mut sub_out = String::new();
        let flow = exec_block(&body, &mut locals, funcs, ctx, &mut sub_out);
        out.push_str(&sub_out);
        return Ok(match flow {
            Flow::Return(v) => v,
            _ => Val::Null,
        });
    }

    // evaluate arguments lazily only where needed; most builtins want values
    let mut argval = |i: usize| -> Result<Val, String> {
        match args.get(i) {
            Some(a) => eval(a, scope, funcs, ctx, out),
            None => Ok(Val::Null),
        }
    };

    match name.to_uppercase().as_str() {
        "__EXIT" => Ok(Val::Null).map(|v| {
            // exit/die: stop execution — Flow::Exit is produced by Stmt::Return hack
            v
        }),
        "HTMLSPECIALCHARS" | "HTMLSPECIALCHARS_ENCODE" => {
            let s = argval(0)?.to_display();
            Ok(Val::Str(html_escape(&s, args.len() > 1 && argval(1)?.truthy())))
        }
        "HTMLENTITIES" => {
            let s = argval(0)?.to_display();
            Ok(Val::Str(html_escape(&s, true)))
        }
        "STRLEN" => Ok(Val::Int(argval(0)?.to_display().chars().count() as i64)),
        "SUBSTR" => {
            let s: Vec<char> = argval(0)?.to_display().chars().collect();
            let start = argval(1)?.as_int();
            let len = if args.len() > 2 { Some(argval(2)?.as_int()) } else { None };
            let begin = if start < 0 {
                (s.len() as i64 + start).max(0) as usize
            } else {
                (start as usize).min(s.len())
            };
            let slice = match len {
                Some(n) if n < 0 => {
                    let end = (s.len() as i64 + n).max(begin as i64) as usize;
                    &s[begin..end.max(begin)]
                }
                Some(n) => &s[begin..(begin + n as usize).min(s.len())],
                None => &s[begin..],
            };
            Ok(Val::Str(slice.iter().collect()))
        }
        "STRPOS" => {
            let hay = argval(0)?.to_display();
            let needle = argval(1)?.to_display();
            Ok(match hay.find(&needle) {
                Some(byte_idx) => {
                    let chars_before = hay[..byte_idx].chars().count();
                    Val::Int(chars_before as i64)
                }
                None => Val::Bool(false),
            })
        }
        "STRREPLACE" => {
            let subject = argval(0)?;
            let search = argval(1)?.to_display();
            let replace = argval(2)?.to_display();
            match subject {
                Val::Arr(items) => Ok(Val::Arr(
                    items
                        .into_iter()
                        .map(|(k, v)| {
                            let nv = Val::Str(v.to_display().replace(&search, &replace));
                            (k, nv)
                        })
                        .collect(),
                )),
                other => Ok(Val::Str(other.to_display().replace(&search, &replace))),
            }
        }
        "STRTOLOWER" => Ok(Val::Str(argval(0)?.to_display().to_lowercase())),
        "STRTOUPPER" => Ok(Val::Str(argval(0)?.to_display().to_uppercase())),
        "TRIM" => Ok(Val::Str(argval(0)?.to_display().trim().to_string())),
        "LTRIM" => Ok(Val::Str(argval(0)?.to_display().trim_start().to_string())),
        "RTRIM" => Ok(Val::Str(argval(0)?.to_display().trim_end().to_string())),
        "EXPLODE" => {
            let sep = argval(0)?.to_display();
            let s = argval(1)?.to_display();
            let parts: Vec<Val> = if sep.is_empty() {
                vec![Val::Str(s)]
            } else {
                s.split(&sep).map(|x| Val::Str(x.to_string())).collect()
            };
            Ok(Val::Arr(parts.into_iter().enumerate().map(|(i, v)| (Val::Int(i as i64), v)).collect()))
        }
        "IMPLODE" | "JOIN" => {
            let glue = argval(0)?.to_display();
            let arr = argval(1)?;
            match arr {
                Val::Arr(items) => Ok(Val::Str(
                    items
                        .iter()
                        .map(|(_, v)| v.to_display())
                        .collect::<Vec<_>>()
                        .join(&glue),
                )),
                other => Ok(Val::Str(other.to_display())),
            }
        }
        "COUNT" | "SIZEOF" => match argval(0)? {
            Val::Arr(items) => Ok(Val::Int(items.len() as i64)),
            Val::Null => Ok(Val::Int(0)),
            _ => Ok(Val::Int(1)),
        },
        "IN_ARRAY" => {
            let needle = argval(0)?;
            let hay = argval(1)?;
            let strict = args.len() > 2 && argval(2)?.truthy();
            match hay {
                Val::Arr(items) => Ok(Val::Bool(items.iter().any(|(_, v)| {
                    if strict {
                        strict_eq(v, &needle)
                    } else {
                        loose_eq(v, &needle)
                    }
                }))),
                _ => Ok(Val::Bool(false)),
            }
        }
        "ARRAY_KEYS" => match argval(0)? {
            Val::Arr(items) => Ok(Val::Arr(
                items.into_iter().map(|(k, _)| (Val::Int(0), k)).collect(),
            )),
            _ => Ok(Val::Arr(vec![])),
        },
        "ARRAY_VALUES" => match argval(0)? {
            Val::Arr(items) => Ok(Val::Arr(
                items.into_iter().enumerate().map(|(i, (_, v))| (Val::Int(i as i64), v)).collect(),
            )),
            _ => Ok(Val::Arr(vec![])),
        },
        "ARRAY_PUSH" => {
            let arr_key = match args.first() {
                Some(Expr::Var(n)) => n.clone(),
                _ => return Err("array_push: needs an array variable".into()),
            };
            let arr = scope.vars.get(&arr_key).cloned().unwrap_or(Val::Arr(vec![]));
            let mut items = match arr {
                Val::Arr(items) => items,
                _ => Vec::new(),
            };
            for a in args.iter().skip(1) {
                let v = eval(a, scope, funcs, ctx, out)?;
                items.push((Val::Int(items.len() as i64), v));
            }
            let n = items.len() as i64;
            scope.vars.insert(arr_key, Val::Arr(items));
            Ok(Val::Int(n))
        }
        "MD5" => Ok(Val::Str(lampp_md5(&argval(0)?.to_display().into_bytes()))),
        "SHA1" => Ok(Val::Str(lampp_sha1(&argval(0)?.to_display().into_bytes()))),
        "HASH" => {
            let algo = argval(0)?.to_display().to_lowercase();
            let data = argval(1)?.to_display().into_bytes();
            Ok(Val::Str(match algo.as_str() {
                "md5" => lampp_md5(&data),
                "sha1" => lampp_sha1(&data),
                "sha256" | "sha2-256" => lampp_sha256(&data),
                other => return Err(format!("hash(): unknown algorithm {other:?}")),
            }))
        }
        "JSON_ENCODE" => {
            let v = argval(0)?;
            Ok(Val::Str(json_encode(&v)))
        }
        "JSON_DECODE" => {
            let s = argval(0)?.to_display();
            match json_parse(&s) {
                Some(v) => Ok(v),
                None => Ok(Val::Null),
            }
        }
        "NUMBER_FORMAT" => {
            let n = argval(0)?.as_f64();
            let dec = if args.len() > 1 { argval(1)?.as_int() } else { 0 };
            Ok(Val::Str(format!("{:.*}", dec.max(0) as usize, n)))
        }
        "DATE" => {
            let _fmt = argval(0)?.to_display();
            // lab: 'Y-m-d H:i:s' shaped output regardless of format letters
            Ok(Val::Str(now_php_string()))
        }
        "TIME" => Ok(Val::Int(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64,
        )),
        "RAND" | "MT_RAND" => {
            let lo = if args.len() > 0 { argval(0)?.as_int() } else { 0 };
            let hi = if args.len() > 1 { argval(1)?.as_int() } else { 32767 };
            let (a, b) = if lo <= hi { (lo, hi) } else { (hi, lo) };
            Ok(Val::Int(a + pseudo_rand_i(b - a + 1)))
        }
        "UNIQID" => Ok(Val::Str(format!(
            "{}{:05x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_micros(),
            pseudo_rand_i(0xfffff)
        ))),
        "PHP_SAPI_NAME" => Ok(Val::Str("lampp-php".into())),
        "PHPVERSION" => Ok(Val::Str("7.2.12-lampp".into())),
        "PHPINFO" => {
            out.push_str(&phpinfo_html(ctx));
            Ok(Val::Bool(true))
        }
        "STR_REPEAT" => {
            let s = argval(0)?.to_display();
            let n = argval(1)?.as_int().max(0) as usize;
            Ok(Val::Str(s.repeat(n.min(1000))))
        }
        "UCFIRST" => {
            let s = argval(0)?.to_display();
            Ok(Val::Str(
                s.chars().take(1).collect::<String>().to_uppercase() + &s.chars().skip(1).collect::<String>(),
            ))
        }
        "ARRAY_SUM" => match argval(0)? {
            Val::Arr(items) => Ok(Val::Float(
                items.iter().map(|(_, v)| v.as_f64()).sum(),
            )),
            _ => Ok(Val::Int(0)),
        },
        "STR_PAD" => {
            let s = argval(0)?.to_display();
            let n = argval(1)?.as_int() as usize;
            let pad = if args.len() > 2 { argval(2)?.to_display() } else { " ".into() };
            if s.len() >= n || pad.is_empty() {
                return Ok(Val::Str(s));
            }
            let mut out_s = s.clone();
            while out_s.len() < n {
                out_s.push_str(&pad);
            }
            out_s.truncate(n);
            Ok(Val::Str(out_s))
        }
        "RAWURLENCODE" | "URLENCODE" => {
            let s = argval(0)?.to_display();
            let mut res = String::new();
            for b in s.bytes() {
                match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                        res.push(b as char)
                    }
                    _ => res.push_str(&format!("%{b:02X}")),
                }
            }
            Ok(Val::Str(res))
        }
        "URLDECODE" | "RAWURLDECODE" => {
            let s = argval(0)?.to_display();
            Ok(Val::Str(urldecode(&s)))
        }
        "BASE64_ENCODE" => {
            let s = argval(0)?.to_display();
            Ok(Val::Str(b64_encode(s.as_bytes())))
        }
        "BASE64_DECODE" => {
            let s = argval(0)?.to_display();
            Ok(Val::Str(b64_decode(&s)))
        }

        // ---------------- HTTP / session / headers ----------------
        "HEADER" => {
            let h = argval(0)?.to_display();
            if let Some(rest) = h.strip_prefix("Location:") {
                *ctx.status = 302;
                ctx.headers.push(("Location".into(), rest.trim().to_string()));
            } else if let Some(rest) = h.strip_prefix("Content-Type:") {
                ctx.headers.retain(|(k, _)| k != "Content-Type");
                ctx.headers.push(("Content-Type".into(), rest.trim().to_string()));
            } else if h.to_uppercase().starts_with("HTTP/") {
                if let Ok(code) = h.split_whitespace().nth(1).unwrap_or("").parse::<u16>() {
                    *ctx.status = code;
                }
            } else if let Some((k, v)) = h.split_once(':') {
                ctx.headers.push((k.trim().to_string(), v.trim().to_string()));
            }
            Ok(Val::Null)
        }
        "HTTP_RESPONSE_CODE" => {
            if args.len() > 0 {
                *ctx.status = argval(0)?.as_int() as u16;
                Ok(Val::Bool(true))
            } else {
                Ok(Val::Int(*ctx.status as i64))
            }
        }
        "SETCOOKIE" => {
            let name = argval(0)?.to_display();
            let value = argval(1)?.to_display();
            ctx.set_cookies.push(format!("{name}={value}; Path=/"));
            Ok(Val::Bool(true))
        }
        "SESSION_START" => {
            // session id resolved by the HTTP layer into ctx.session_id
            if ctx.session_id.is_none() {
                let id = format!("{:032x}", pseudo_rand_i64());
                ctx.set_cookies.push(format!("PHPSESSID={id}; Path=/; HttpOnly"));
                *ctx.session_id = Some(id);
            }
            let sid = ctx.session_id.clone().unwrap();
            let mut store = ctx.sessions.lock().unwrap();
            let entry = store.entry(sid).or_default();
            let mut arr = Vec::new();
            for (k, v) in entry.iter() {
                arr.push((Val::Str(k.clone()), v.clone()));
            }
            scope.vars.insert("_SESSION".into(), Val::Arr(arr));
            Ok(Val::Bool(true))
        }
        "SESSION_DESTROY" => {
            if let Some(sid) = ctx.session_id.clone() {
                ctx.sessions.lock().unwrap().remove(&sid);
            }
            scope.vars.insert("_SESSION".into(), Val::Arr(vec![]));
            Ok(Val::Bool(true))
        }
        "SESSION_ID" => Ok(match &ctx.session_id {
            Some(id) => Val::Str(id.clone()),
            None => Val::Str(String::new()),
        }),
        "FILE_GET_CONTENTS" => {
            let path = argval(0)?.to_display();
            if path == "php://input" {
                if let Some(v) = scope.vars.get("__raw_body") {
                    return Ok(v.clone());
                }
                return Ok(Val::Str(String::new()));
            }
            let base = std::path::Path::new(ctx.docroot);
            let p = base.join(path.trim_start_matches('/'));
            Ok(match std::fs::read_to_string(p) {
                Ok(s) => Val::Str(s),
                Err(e) => {
                    out.push_str(&format!(
                        "PHP Warning: file_get_contents({path}): {e}\n"
                    ));
                    Val::Bool(false)
                }
            })
        }

        // ---------------- mysqli family ----------------
        "MYSQLI_CONNECT" => {
            let _host = argval(0)?.to_display();
            let _user = argval(1)?.to_display();
            let _pass = argval(2)?.to_display();
            let db = if args.len() > 3 {
                argval(3)?.to_display()
            } else {
                String::new()
            };
            // reachability check against the console
            match std::net::TcpStream::connect(&ctx.db.console) {
                Ok(_) => {}
                Err(e) => {
                    ctx.db.connect_error = e.to_string();
                    ctx.db.connect_errno = 2002;
                    return Ok(Val::Bool(false));
                }
            }
            let id = ctx.db.alloc_pub();
            ctx.db.conns.insert(id, DbConn {
                db: if db.is_empty() { None } else { Some(db) },
            });
            Ok(Val::Res(id))
        }
        "MYSQLI_SELECT_DB" => {
            let link = argval(0)?.as_int();
            let db = argval(1)?.to_display();
            if let Some(c) = ctx.db.conns.get_mut(&link) {
                c.db = Some(db);
                Ok(Val::Bool(true))
            } else {
                Ok(Val::Bool(false))
            }
        }
        "MYSQLI_QUERY" => {
            let link = argval(0)?.as_int();
            let sql = argval(1)?.to_display();
            match ctx.db.query(link, &sql) {
                Ok(id) => Ok(Val::Res(id)),
                Err(e) => {
                    let id = ctx.db.alloc_pub();
                    ctx.db.results.insert(
                        id,
                        DbResult { error: e, ..Default::default() },
                    );
                    Ok(Val::Bool(false))
                }
            }
        }
        "MYSQLI_FETCH_ASSOC" => fetch_row(args, scope, funcs, ctx, out, FetchMode::Assoc),
        "MYSQLI_FETCH_ARRAY" => fetch_row(args, scope, funcs, ctx, out, FetchMode::Both),
        "MYSQLI_FETCH_ROW" => fetch_row(args, scope, funcs, ctx, out, FetchMode::Numeric),
        "MYSQLI_NUM_ROWS" => {
            let rid = argval(0)?.as_int();
            Ok(Val::Int(
                ctx.db.results.get(&rid).map(|r| r.rows.len() as i64).unwrap_or(0),
            ))
        }
        "MYSQLI_INSERT_ID" => Ok(Val::Int(
            ctx.db.results.values().map(|r| r.insert_id).next_back().unwrap_or(0),
        )),
        "MYSQLI_ERROR" => {
            let _link = argval(0)?;
            Ok(Val::Str(
                ctx.db
                    .results
                    .values()
                    .next_back()
                    .map(|r| r.error.clone())
                    .unwrap_or_default(),
            ))
        }
        "MYSQLI_REAL_ESCAPE_STRING" | "MYSQLI_ESCAPE_STRING" => {
            let s = argval(args.len() - 1)?.to_display();
            let mut res = String::with_capacity(s.len());
            for c in s.chars() {
                match c {
                    '\'' => res.push_str("\\'"),
                    '"' => res.push_str("\\\""),
                    '\\' => res.push_str("\\\\"),
                    '\n' => res.push_str("\\n"),
                    '\r' => res.push_str("\\r"),
                    '\0' => res.push_str("\\0"),
                    other => res.push(other),
                }
            }
            Ok(Val::Str(res))
        }
        "MYSQLI_CLOSE" => {
            let link = argval(0)?.as_int();
            ctx.db.conns.remove(&link);
            Ok(Val::Bool(true))
        }
        "MYSQLI_CONNECT_ERRNO" => Ok(Val::Int(ctx.db.connect_errno)),
        "MYSQLI_CONNECT_ERROR" => Ok(Val::Str(ctx.db.connect_error.clone())),
        "MYSQLI_ERRNO" => Ok(Val::Int(if ctx.db.results.values().next_back().map(|r| !r.error.is_empty()).unwrap_or(false) { 1064 } else { 0 })),
        "SPRINTF" => php_sprintf(args, scope, funcs, ctx, out),

        other => Err(format!(
            "Call to undefined function {other}() (the lab interpreter covers the tutorial PHP subset)"
        )),
    }
}

enum FetchMode {
    Assoc,
    Numeric,
    Both,
}

fn fetch_row(
    args: &[Expr],
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
    mode: FetchMode,
) -> Result<Val, String> {
    let rid = match args.first() {
        Some(a) => eval(a, scope, funcs, ctx, out)?.as_int(),
        None => return Err("mysqli_fetch: missing result".into()),
    };
    let result = match ctx.db.results.get_mut(&rid) {
        Some(r) => r,
        None => return Ok(Val::Null),
    };
    if result.cursor >= result.rows.len() {
        return Ok(Val::Bool(false));
    }
    let row = result.rows[result.cursor].clone();
    result.cursor += 1;
    let mut arr = Vec::new();
    for (i, cell) in row.iter().enumerate() {
        let v = match cell {
            None => Val::Null,
            Some(s) => Val::Str(s.clone()),
        };
        match mode {
            FetchMode::Numeric => arr.push((Val::Int(i as i64), v)),
            FetchMode::Assoc => {
                if let Some(name) = result.columns.get(i) {
                    arr.push((Val::Str(name.clone()), v));
                }
            }
            FetchMode::Both => {
                arr.push((Val::Int(i as i64), v.clone()));
                if let Some(name) = result.columns.get(i) {
                    arr.push((Val::Str(name.clone()), v));
                }
            }
        }
    }
    Ok(Val::Arr(arr))
}

fn php_sprintf(
    args: &[Expr],
    scope: &mut Scope,
    funcs: &mut Funcs,
    ctx: &mut RunCtx,
    out: &mut String,
) -> Result<Val, String> {
    let fmt = match args.first() {
        Some(a) => eval(a, scope, funcs, ctx, out)?.to_display(),
        None => return Ok(Val::Str(String::new())),
    };
    let mut vals = Vec::new();
    for a in args.iter().skip(1) {
        vals.push(eval(a, scope, funcs, ctx, out)?.to_display());
    }
    let mut res = String::new();
    let mut vi = 0usize;
    let chars: Vec<char> = fmt.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '%' && i + 1 < chars.len() {
            if chars[i + 1] == '%' {
                res.push('%');
                i += 2;
                continue;
            }
            // %s %d %f with optional width/precision digits
            let mut j = i + 1;
            while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '.') {
                j += 1;
            }
            if j < chars.len() {
                let conv = chars[j];
                let spec: String = chars[i + 1..j].iter().collect();
                let v = vals.get(vi).cloned().unwrap_or_default();
                vi += 1;
                match conv {
                    's' => {
                        if spec.is_empty() {
                            res.push_str(&v);
                        } else if spec.starts_with('-') {
                            let w: usize = spec[1..].parse().unwrap_or(0);
                            let mut s = v.clone();
                            while s.chars().count() < w {
                                s.push(' ');
                            }
                            res.push_str(&s);
                        } else {
                            let w: usize = spec.parse().unwrap_or(0);
                            let mut s = v.clone();
                            while s.chars().count() < w {
                                s.insert(0, ' ');
                            }
                            res.push_str(&s);
                        }
                    }
                    'd' => {
                        let n = v.trim().parse::<f64>().unwrap_or(0.0) as i64;
                        let text = n.to_string();
                        if spec.is_empty() {
                            res.push_str(&text);
                        } else if spec.starts_with('-') {
                            let w: usize = spec[1..].parse().unwrap_or(0);
                            let mut s = text;
                            while s.chars().count() < w {
                                s.push(' ');
                            }
                            res.push_str(&s);
                        } else {
                            let w: usize = spec.parse().unwrap_or(0);
                            let mut s = text;
                            while s.chars().count() < w {
                                s.insert(0, '0');
                            }
                            res.push_str(&s);
                        }
                    }
                    'f' => {
                        let n = v.trim().parse::<f64>().unwrap_or(0.0);
                        let prec = spec
                            .split('.')
                            .nth(1)
                            .and_then(|p| p.parse::<usize>().ok())
                            .unwrap_or(6);
                        res.push_str(&format!("{:.*}", prec, n));
                    }
                    'x' => {
                        let n = v.trim().parse::<f64>().unwrap_or(0.0) as i64;
                        res.push_str(&format!("{n:x}"));
                    }
                    _ => res.push(conv),
                }
                i = j + 1;
                continue;
            }
        }
        res.push(chars[i]);
        i += 1;
    }
    Ok(Val::Str(res))
}

fn html_escape(s: &str, quotes: bool) -> String {
    let mut res = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => res.push_str("&amp;"),
            '<' => res.push_str("&lt;"),
            '>' => res.push_str("&gt;"),
            '"' if quotes => res.push_str("&quot;"),
            '\'' if quotes => res.push_str("&#039;"),
            c => res.push(c),
        }
    }
    res
}

pub fn urldecode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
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
    String::from_utf8_lossy(&out).to_string()
}

pub fn parse_urlencoded(body: &str) -> Val {
    let mut items = Vec::new();
    for pair in body.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => (pair, ""),
        };
        let key = urldecode(k);
        let val = urldecode(v);
        // support a[b]=c nested keys one level deep
        if let Some(base) = key.strip_suffix("[]") {
            items.push((Val::Str(format!("{base}[]")), Val::Str(val)));
        } else {
            items.push((Val::Str(key), Val::Str(val)));
        }
    }
    Val::Arr(items)
}

fn now_php_string() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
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
    format!("{year:04}-{mth:02}-{d:02} {h:02}:{m:02}:{s:02}")
}

fn pseudo_rand_i(range: i64) -> i64 {
    if range <= 0 {
        return 0;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as u64;
    ((nanos % 7919) as i64) % range
}

fn pseudo_rand_i64() -> u64 {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let pid = std::process::id() as u64;
    let mut s = n ^ (pid << 32) ^ 0x9E3779B97F4A7C15;
    s ^= s << 13;
    s ^= s >> 7;
    s ^= s << 17;
    s
}

// ---------------- base64 (RFC 4648, padded) ----------------

const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            B64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

pub fn b64_decode(s: &str) -> String {
    let mut vals = Vec::new();
    for c in s.chars() {
        if c == '=' || c.is_whitespace() {
            continue;
        }
        if let Some(pos) = B64.iter().position(|&b| b as char == c) {
            vals.push(pos as u32);
        }
    }
    let mut out = Vec::new();
    for chunk in vals.chunks(4) {
        let mut n = 0u32;
        for (i, v) in chunk.iter().enumerate() {
            n |= v << (18 - 6 * i);
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        let take = match chunk.len() {
            4 => 3,
            3 => 2,
            2 => 1,
            _ => 0,
        };
        out.extend_from_slice(&bytes[..take]);
    }
    String::from_utf8_lossy(&out).to_string()
}

fn phpinfo_html(ctx: &RunCtx) -> String {
    let mut h = String::from(
        "<html><head><title>phpinfo()</title></head><body style=\"font-family:monospace\">",
    );
    h.push_str("<h1>PHP Version 7.2.12-lampp</h1>");
    h.push_str(&format!("<p>DOCUMENT_ROOT {}</p>", ctx.docroot));
    h.push_str(&format!("<p>SCRIPT_NAME {}</p>", ctx.script_path));
    h.push_str("<p>Server API lampp-php (XAMPP lab stack)</p>");
    h.push_str("</body></html>");
    h
}

// ---------------- hashes for the PHP layer (mirror of the SQL engine's) —

// The engine (mysqld) owns the canonical implementations; the PHP layer needs
// md5/sha1/sha256 for password_hash-style checks without a round trip, so the
// same algorithms are compiled in here.

fn lampp_md5(data: &[u8]) -> String {
    md5_hex(data)
}

fn lampp_sha1(data: &[u8]) -> String {
    sha1_hex(data)
}

fn lampp_sha256(data: &[u8]) -> String {
    sha256_hex(data)
}
