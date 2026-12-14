//! lampp-sql — the SQL engine under the XAMPP lab stack.
//!
//! A single-file, dependency-free SQL engine covering the phpMyAdmin-dump
//! subset a pentest lab needs: databases, tables, typed columns with
//! AUTO_INCREMENT / PRIMARY KEY, INSERT / SELECT / UPDATE / DELETE, WHERE
//! expressions (AND/OR/NOT, LIKE, IN, IS NULL), ORDER BY, LIMIT/OFFSET,
//! SHOW DATABASES/TABLES/COLUMNS, DESCRIBE, TRUNCATE, ALTER TABLE
//! ADD PRIMARY KEY / MODIFY, and phpMyAdmin dump scaffolding (SET ...,
//! START TRANSACTION, /*!40101 ... */ conditional comments) parsed and
//! ignored.
//!
//! Storage: one JSON file per table under `<datadir>/<db>/<table>.json`,
//! rewritten atomically on every write. The engine is not a real MariaDB —
//! it is the lab stand-in: same surface, no planner, no MVCC, no joins.
//!
//! Shared by the two servers: `mysqld` (the wire server on 3306) runs it as
//! the data owner; `httpd` talks to it through the wire server's JSON-line
//! console so there is exactly one data owner per lab.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

// ---------------------------------------------------------------- values

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Int(i64),
    Float(f64),
    Str(String),
}

impl Value {
    pub fn as_text(&self) -> Option<String> {
        match self {
            Value::Null => None,
            Value::Int(i) => Some(i.to_string()),
            Value::Float(f) => Some(fmt_float(*f)),
            Value::Str(s) => Some(s.clone()),
        }
    }

    /// Loose SQL/PHP-style comparison: numeric strings compare numerically.
    pub fn loose_eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Null, _) | (_, Value::Null) => false,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Int(a), Value::Float(b)) | (Value::Float(b), Value::Int(a)) => {
                (*a as f64) == *b
            }
            (Value::Str(a), Value::Str(b)) => {
                if let (Some(x), Some(y)) = (to_num(a), to_num(b)) {
                    if looks_numeric(a) && looks_numeric(b) {
                        return x == y;
                    }
                }
                a == b
            }
            (Value::Str(a), other) | (other, Value::Str(a)) => {
                if looks_numeric(a) {
                    if let Some(n) = to_num(a) {
                        return match other {
                            Value::Int(i) => n == *i as f64,
                            Value::Float(f) => n == *f,
                            _ => false,
                        };
                    }
                }
                false
            }
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Int(i) => *i != 0,
            Value::Float(f) => *f != 0.0,
            Value::Str(s) => match to_num(s) {
                Some(n) if looks_numeric(s) => n != 0.0,
                _ => !s.is_empty(),
            },
        }
    }

    pub fn as_f64(&self) -> f64 {
        match self {
            Value::Null => 0.0,
            Value::Int(i) => *i as f64,
            Value::Float(f) => *f,
            Value::Str(s) => to_num(s).unwrap_or(0.0),
        }
    }
}

fn looks_numeric(s: &str) -> bool {
    to_num(s).is_some()
}

fn to_num(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return Some(0.0);
    }
    t.parse::<f64>().ok()
}

pub fn fmt_float(f: f64) -> String {
    if f == f.trunc() && f.abs() < 1e15 {
        format!("{:.1}", f)
    } else {
        format!("{f}")
    }
}

// ---------------------------------------------------------------- schema

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColType {
    Int,
    BigInt,
    Float,
    Decimal,
    Text,
    Varchar,
    Char,
    Date,
    DateTime,
}

impl ColType {
    pub fn parse(name: &str) -> ColType {
        match name {
            "TINYINT" | "SMALLINT" | "INT" | "INTEGER" | "MEDIUMINT" | "YEAR" => ColType::Int,
            "BIGINT" => ColType::BigInt,
            "FLOAT" | "DOUBLE" | "REAL" => ColType::Float,
            "DECIMAL" | "NUMERIC" | "NEWDECIMAL" => ColType::Decimal,
            "TEXT" | "MEDIUMTEXT" | "LONGTEXT" | "TINYTEXT" | "BLOB" | "JSON" => ColType::Text,
            "VARCHAR" | "VARBINARY" => ColType::Varchar,
            "CHAR" | "BINARY" => ColType::Char,
            "DATE" => ColType::Date,
            "DATETIME" | "TIMESTAMP" | "TIME" => ColType::DateTime,
            _ => ColType::Text,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ColType::Int => "int",
            ColType::BigInt => "bigint",
            ColType::Float => "float",
            ColType::Decimal => "decimal",
            ColType::Text => "text",
            ColType::Varchar => "varchar",
            ColType::Char => "char",
            ColType::Date => "date",
            ColType::DateTime => "datetime",
        }
    }

    /// MySQL protocol type byte (for the wire server's column definitions).
    pub fn wire_type(&self) -> u8 {
        match self {
            ColType::Int => 3,       // MYSQL_TYPE_LONG
            ColType::BigInt => 8,    // MYSQL_TYPE_LONGLONG
            ColType::Float => 4,     // MYSQL_TYPE_FLOAT
            ColType::Decimal => 246, // MYSQL_TYPE_NEWDECIMAL
            ColType::Text => 252,    // MYSQL_TYPE_BLOB
            ColType::Varchar => 253, // MYSQL_TYPE_VAR_STRING
            ColType::Char => 254,    // MYSQL_TYPE_STRING
            ColType::Date => 10,     // MYSQL_TYPE_DATE
            ColType::DateTime => 12, // MYSQL_TYPE_DATETIME
        }
    }
}

#[derive(Debug, Clone)]
pub struct Column {
    pub name: String,
    pub ty: ColType,
    pub not_null: bool,
    pub auto_inc: bool,
    pub primary: bool,
    pub default: Option<Value>,
    /// display length, e.g. the 11 in int(11) or 255 in varchar(255)
    pub len: Option<u32>,
    /// decimal scale, e.g. the 2 in float(10,2)
    pub scale: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub name: String,
    pub cols: Vec<Column>,
    pub rows: Vec<Vec<Value>>,
    pub next_auto: i64,
}

#[derive(Debug, Default)]
pub struct Db {
    pub tables: BTreeMap<String, Table>,
}

pub struct Engine {
    pub dbs: BTreeMap<String, Db>,
    pub current: Option<String>,
    pub dir: PathBuf,
}

// ---------------------------------------------------------------- outcome

pub struct ResultSet {
    pub columns: Vec<String>,
    pub col_types: Vec<ColType>,
    pub rows: Vec<Vec<Value>>,
}

pub enum Outcome {
    Rows(ResultSet),
    Ok { affected: u64, insert_id: u64, info: String },
}

// ---------------------------------------------------------------- storage

impl Engine {
    pub fn open(dir: PathBuf) -> Engine {
        let mut eng = Engine { dbs: BTreeMap::new(), current: None, dir };
        let _ = fs::create_dir_all(&eng.dir);
        if let Ok(entries) = fs::read_dir(&eng.dir) {
            for e in entries.flatten() {
                let db_name = match e.file_name().into_string() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                if !e.path().is_dir() {
                    continue;
                }
                let mut db = Db::default();
                if let Ok(tbls) = fs::read_dir(e.path()) {
                    for t in tbls.flatten() {
                        let tname = match t.file_name().into_string() {
                            Ok(n) => n,
                            Err(_) => continue,
                        };
                        if let Some(stripped) = tname.strip_suffix(".json") {
                            if let Ok(raw) = fs::read_to_string(t.path()) {
                                if let Some(tbl) = parse_table_json(stripped, &raw) {
                                    db.tables.insert(stripped.to_string(), tbl);
                                }
                            }
                        }
                    }
                }
                eng.dbs.insert(db_name, db);
            }
        }
        eng
    }

    pub fn datadir(&self) -> &PathBuf {
        &self.dir
    }

    pub fn save_table(&self, db: &str, table: &str) -> Result<(), String> {
        let t = self
            .dbs
            .get(db)
            .and_then(|d| d.tables.get(table))
            .ok_or_else(|| format!("table {db}.{table} vanished"))?;
        let d = self.dir.join(db);
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let mut cols = Vec::new();
        for c in &t.cols {
            cols.push(col_json(c));
        }
        // hand-rolled JSON (no serde in a zero-dependency build)
        let mut out = String::with_capacity(4096);
        out.push_str("{\"columns\":[");
        out.push_str(&cols.join(","));
        out.push_str("],\"rows\":[");
        for (i, r) in t.rows.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('[');
            for (j, v) in r.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                match v {
                    Value::Null => out.push_str("null"),
                    Value::Int(i) => out.push_str(&i.to_string()),
                    Value::Float(f) => out.push_str(&json_escape(&format!("{f:?}"))),
                    Value::Str(s) => {
                        out.push('"');
                        out.push_str(&json_escape(s));
                        out.push('"');
                    }
                }
            }
            out.push(']');
        }
        out.push_str(&format!("],\"next_auto\":{}}}", t.next_auto));
        let tmp = d.join(format!("{table}.json.tmp"));
        {
            let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
            f.write_all(out.as_bytes()).map_err(|e| e.to_string())?;
        }
        fs::rename(&tmp, d.join(format!("{table}.json"))).map_err(|e| e.to_string())
    }
}

fn col_json(c: &Column) -> String {
    let ty = c.ty.name();
    let nn = if c.not_null { "1" } else { "0" };
    let ai = if c.auto_inc { "1" } else { "0" };
    let pk = if c.primary { "1" } else { "0" };
    let len = c.len.unwrap_or(0);
    let scale = c.scale.unwrap_or(0);
    let def = match &c.default {
        Some(v) => match v.as_text() {
            Some(s) => format!("\"{}\"", json_escape(&s)),
            None => "null".to_string(),
        },
        None => "null".to_string(),
    };
    format!(
        "{{\"name\":\"{}\",\"type\":\"{}\",\"not_null\":{},\"auto_inc\":{},\"primary\":{},\"len\":{},\"scale\":{},\"default\":{}}}",
        json_escape(&c.name),
        ty,
        nn,
        ai,
        pk,
        len,
        scale,
        def
    )
}

/// Column type as phpMyAdmin would display it: int(11), varchar(255), float(10,2).
pub fn col_type_display(c: &Column) -> String {
    let base = c.ty.name().to_string();
    match (c.len, c.scale) {
        (Some(l), Some(s)) if l > 0 => format!("{base}({l},{s})"),
        (Some(l), None) if l > 0 => format!("{base}({l})"),
        _ => base,
    }
}

fn parse_table_json(name: &str, raw: &str) -> Option<Table> {
    // minimal JSON reader for the exact shape written by save_table
    let cols_v = find_json_array(raw, "\"columns\"")?;
    let rows_v = find_json_array(raw, "\"rows\"")?;
    let mut cols = Vec::new();
    for obj in split_json_objects(&cols_v) {
        let g = |key: &str| find_string_value(obj, key);
        let nnum = |key: &str| find_num_value(obj, key).unwrap_or(0);
        cols.push(Column {
            name: g("name")?,
            ty: ColType::parse(&g("type").unwrap_or_default()),
            not_null: nnum("not_null") == 1,
            auto_inc: nnum("auto_inc") == 1,
            primary: nnum("primary") == 1,
            default: find_string_value(obj, "default").map(Value::Str),
            len: find_num_value(obj, "len").filter(|v| *v > 0).map(|v| v as u32),
            scale: find_num_value(obj, "scale").filter(|v| *v > 0).map(|v| v as u32),
        });
    }
    let mut rows = Vec::new();
    for arr in split_json_arrays(&rows_v) {
        // row cells are typed: quoted strings, bare numbers, null — a plain
        // string splitter would silently drop the int columns
        rows.push(split_row_cells(&arr));
    }
    let next_auto = find_num_value(raw, "next_auto").unwrap_or(1);
    Some(Table { name: name.to_string(), cols, rows, next_auto })
}

/// Split one stored row (the inside of `[...]`) into typed cells: quoted
/// strings with escapes, bare numbers, and null.
fn split_row_cells(s: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'"' => {
                // decode one JSON string exactly as split_json_strings does
                let mut val = String::new();
                let mut j = i + 1;
                let mut esc = false;
                while j < b.len() {
                    let c = b[j] as char;
                    if esc {
                        match c {
                            'n' => val.push('\n'),
                            'r' => val.push('\r'),
                            't' => val.push('\t'),
                            'u' => {
                                if j + 4 < b.len() {
                                    if let Ok(cp) = u32::from_str_radix(&s[j + 1..j + 5], 16) {
                                        if let Some(ch) = char::from_u32(cp) {
                                            val.push(ch);
                                        }
                                    }
                                    j += 4;
                                }
                            }
                            other => val.push(other),
                        }
                        esc = false;
                    } else if c == '\\' {
                        esc = true;
                    } else if c == '"' {
                        break;
                    } else {
                        val.push(c);
                    }
                    j += 1;
                }
                out.push(Value::Str(val));
                i = j + 1;
            }
            b' ' | b',' | b'\t' | b'\n' | b'\r' => {
                i += 1;
            }
            b'n' if s[i..].starts_with("null") => {
                out.push(Value::Null);
                i += 4;
            }
            _ => {
                // bare number: int or float, until a comma or end
                let start = i;
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.' || b[i] == b'-' || b[i] == b'e' || b[i] == b'E' || b[i] == b'+') {
                    i += 1;
                }
                let text = &s[start..i];
                if text.contains('.') || text.contains('e') || text.contains('E') {
                    out.push(Value::Float(text.parse::<f64>().unwrap_or(0.0)));
                } else {
                    out.push(Value::Int(text.parse::<i64>().unwrap_or(0)));
                }
            }
        }
    }
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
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
    out
}

// --- tiny JSON helpers (scoped to the storage format we write ourselves) ---

fn find_json_array<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let start = raw.find(key)? + key.len();
    let rest = &raw[start..];
    let open = rest.find('[')? + 1;
    let mut depth = 1usize;
    let mut in_str = false;
    let mut esc = false;
    let bytes = rest[open..].as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if in_str {
            if esc {
                esc = false;
            } else if *b == b'\\' {
                esc = true;
            } else if *b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&rest[open..open + i]);
                }
            }
            _ => {}
        }
    }
    None
}

fn split_json_objects(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let mut depth = 1usize;
            let mut in_str = false;
            let mut esc = false;
            let mut j = i + 1;
            while j < bytes.len() {
                if in_str {
                    if esc {
                        esc = false;
                    } else if bytes[j] == b'\\' {
                        esc = true;
                    } else if bytes[j] == b'"' {
                        in_str = false;
                    }
                } else {
                    match bytes[j] {
                        b'"' => in_str = true,
                        b'{' => depth += 1,
                        b'}' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                j += 1;
            }
            out.push(&s[i + 1..j]);
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn split_json_arrays(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'[' {
            let mut depth = 1usize;
            let mut in_str = false;
            let mut esc = false;
            let mut j = i + 1;
            while j < bytes.len() {
                if in_str {
                    if esc {
                        esc = false;
                    } else if bytes[j] == b'\\' {
                        esc = true;
                    } else if bytes[j] == b'"' {
                        in_str = false;
                    }
                } else {
                    match bytes[j] {
                        b'"' => in_str = true,
                        b'[' => depth += 1,
                        b']' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                j += 1;
            }
            out.push(&s[i + 1..j]);
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn split_json_strings(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut val = String::new();
            let mut j = i + 1;
            let mut esc = false;
            while j < bytes.len() {
                let c = bytes[j] as char;
                if esc {
                    match c {
                        'n' => val.push('\n'),
                        'r' => val.push('\r'),
                        't' => val.push('\t'),
                        'u' => {
                            if j + 4 < bytes.len() {
                                if let Ok(cp) = u32::from_str_radix(&s[j + 1..j + 5], 16) {
                                    if let Some(ch) = char::from_u32(cp) {
                                        val.push(ch);
                                    }
                                }
                                j += 4;
                            }
                        }
                        other => val.push(other),
                    }
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    break;
                } else {
                    val.push(c);
                }
                j += 1;
            }
            out.push(val);
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn find_string_value(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let start = obj.find(&pat)? + pat.len();
    let rest = &obj[start..];
    let colon = rest.find(':')? + 1;
    let rest = rest[colon..].trim_start();
    if !rest.starts_with('"') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut val = String::new();
    let mut i = 1usize;
    let mut esc = false;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if esc {
            match c {
                'n' => val.push('\n'),
                'r' => val.push('\r'),
                't' => val.push('\t'),
                'u' => {
                    if i + 4 < bytes.len() {
                        if let Ok(cp) = u32::from_str_radix(&rest[i + 1..i + 5], 16) {
                            if let Some(ch) = char::from_u32(cp) {
                                val.push(ch);
                            }
                        }
                        i += 4;
                    }
                }
                other => val.push(other),
            }
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == '"' {
            return Some(val);
        } else {
            val.push(c);
        }
        i += 1;
    }
    None
}

fn find_num_value(obj: &str, key: &str) -> Option<i64> {
    let pat = format!("\"{key}\"");
    let start = obj.find(&pat)? + pat.len();
    let rest = &obj[start..];
    let colon = rest.find(':')? + 1;
    let rest = rest[colon..].trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .unwrap_or(rest.len());
    rest[..end].parse::<i64>().ok().or_else(|| {
        rest[..end].parse::<f64>().ok().map(|f| f as i64)
    })
}
