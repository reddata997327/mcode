//! A tolerant JSON reader/writer, enough for `ex-tools/tool.json` and `brain/state.json`.
//!
//! The server has its own `json` module; this one exists because the agent must stay a tiny,
//! dependency-free binary that runs at boot even when the server crate is not linked.

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let bytes: Vec<char> = text.chars().collect();
        let mut at = 0usize;
        let value = parse_at(&bytes, &mut at)?;
        skip_ws(&bytes, &mut at);
        Ok(value)
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> &[Json] {
        match self {
            Json::Arr(items) => items,
            _ => &[],
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn string(&self, key: &str) -> String {
        self.get(key).and_then(Json::as_str).unwrap_or("").to_string()
    }

    pub fn strings(&self, key: &str) -> Vec<String> {
        self.get(key)
            .map(|v| match v {
                Json::Arr(items) => items.iter().filter_map(|i| i.as_str().map(str::to_string)).collect(),
                Json::Str(s) => vec![s.clone()],
                _ => Vec::new(),
            })
            .unwrap_or_default()
    }

    pub fn pretty(&self) -> String {
        let mut out = String::new();
        write_pretty(self, 0, &mut out);
        out
    }
}

pub fn obj(pairs: Vec<(&str, Json)>) -> Json {
    Json::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub fn s(text: impl Into<String>) -> Json {
    Json::Str(text.into())
}

fn skip_ws(chars: &[char], at: &mut usize) {
    while *at < chars.len() && chars[*at].is_whitespace() {
        *at += 1;
    }
}

fn parse_at(chars: &[char], at: &mut usize) -> Result<Json, String> {
    skip_ws(chars, at);
    let Some(&ch) = chars.get(*at) else {
        return Err("unexpected end of JSON".into());
    };
    match ch {
        '{' => {
            *at += 1;
            let mut pairs = Vec::new();
            loop {
                skip_ws(chars, at);
                match chars.get(*at) {
                    Some('}') => {
                        *at += 1;
                        break;
                    }
                    Some(',') => {
                        *at += 1;
                        continue;
                    }
                    Some('"') => {
                        let key = parse_string(chars, at)?;
                        skip_ws(chars, at);
                        if chars.get(*at) != Some(&':') {
                            return Err(format!("expected ':' after {key:?}"));
                        }
                        *at += 1;
                        let value = parse_at(chars, at)?;
                        pairs.push((key, value));
                    }
                    other => return Err(format!("expected a key, found {other:?}")),
                }
            }
            Ok(Json::Obj(pairs))
        }
        '[' => {
            *at += 1;
            let mut items = Vec::new();
            loop {
                skip_ws(chars, at);
                match chars.get(*at) {
                    Some(']') => {
                        *at += 1;
                        break;
                    }
                    Some(',') => {
                        *at += 1;
                        continue;
                    }
                    Some(_) => items.push(parse_at(chars, at)?),
                    None => return Err("unterminated array".into()),
                }
            }
            Ok(Json::Arr(items))
        }
        '"' => Ok(Json::Str(parse_string(chars, at)?)),
        't' => literal(chars, at, "true", Json::Bool(true)),
        'f' => literal(chars, at, "false", Json::Bool(false)),
        'n' => literal(chars, at, "null", Json::Null),
        _ => {
            let start = *at;
            while *at < chars.len() && matches!(chars[*at], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') {
                *at += 1;
            }
            let raw: String = chars[start..*at].iter().collect();
            raw.parse().map(Json::Num).map_err(|_| format!("bad number {raw:?}"))
        }
    }
}

fn literal(chars: &[char], at: &mut usize, word: &str, value: Json) -> Result<Json, String> {
    for expected in word.chars() {
        if chars.get(*at) != Some(&expected) {
            return Err(format!("expected {word:?}"));
        }
        *at += 1;
    }
    Ok(value)
}

fn parse_string(chars: &[char], at: &mut usize) -> Result<String, String> {
    if chars.get(*at) != Some(&'"') {
        return Err("expected a string".into());
    }
    *at += 1;
    let mut out = String::new();
    while let Some(&ch) = chars.get(*at) {
        *at += 1;
        match ch {
            '"' => return Ok(out),
            '\\' => {
                let Some(&esc) = chars.get(*at) else { break };
                *at += 1;
                match esc {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let hex: String = chars.get(*at..*at + 4).unwrap_or(&[]).iter().collect();
                        *at += 4;
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(c) = char::from_u32(code) {
                                out.push(c);
                            }
                        }
                    }
                    other => out.push(other),
                }
            }
            other => out.push(other),
        }
    }
    Err("unterminated string".into())
}

fn write_pretty(value: &Json, indent: usize, out: &mut String) {
    let pad = "  ".repeat(indent);
    let inner = "  ".repeat(indent + 1);
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                out.push_str(&format!("{}", *n as i64));
            } else {
                out.push_str(&format!("{n}"));
            }
        }
        Json::Str(text) => write_str(text, out),
        Json::Arr(items) if items.is_empty() => out.push_str("[]"),
        Json::Arr(items) => {
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                out.push_str(&inner);
                write_pretty(item, indent + 1, out);
                if index + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&pad);
            out.push(']');
        }
        Json::Obj(pairs) if pairs.is_empty() => out.push_str("{}"),
        Json::Obj(pairs) => {
            out.push_str("{\n");
            for (index, (key, item)) in pairs.iter().enumerate() {
                out.push_str(&inner);
                write_str(key, out);
                out.push_str(": ");
                write_pretty(item, indent + 1, out);
                if index + 1 < pairs.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&pad);
            out.push('}');
        }
    }
}

fn write_str(text: &str, out: &mut String) {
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
}
