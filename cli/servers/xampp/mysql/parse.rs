//! Tokenizer + recursive-descent parser for the lab SQL subset.
//!
//! Splitting the script happens on raw text first (top-level `;` outside
//! strings and comments), so multi-statement phpMyAdmin dumps import one
//! statement at a time; each statement is then tokenized and parsed into the
//! small AST in this file. MySQL error wording is kept (1064 parse errors and
//! friends) so pentest tooling sees familiar messages.

use crate::sql::{ColType, Column, Value};

// ---------------------------------------------------------------- tokens

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Num(String),
    Str(String),
    Punct(String),
}

pub fn split_statements(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let b = raw.as_bytes();
    let mut i = 0usize;
    let mut in_str: Option<u8> = None;
    while i < b.len() {
        let c = b[i];
        if let Some(q) = in_str {
            cur.push(c as char);
            if c == b'\\' && i + 1 < b.len() {
                cur.push(b[i + 1] as char);
                i += 2;
                continue;
            }
            if c == q {
                in_str = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'\'' | b'"' | b'`' => {
                in_str = Some(c);
                cur.push(c as char);
                i += 1;
            }
            b'#' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'-' if i + 2 < b.len() && b[i + 1] == b'-' && (b[i + 2] == b' ' || b[i + 2] == b'\n' || b[i + 2] == b'\t' || b[i + 2] == b'\r') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'*' => {
                // strip block comments, including /*!40101 ... */ conditionals
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(b.len());
            }
            b';' => {
                let t = cur.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
                cur.clear();
                i += 1;
            }
            _ => {
                cur.push(c as char);
                i += 1;
            }
        }
    }
    let t = cur.trim();
    if !t.is_empty() {
        out.push(t.to_string());
    }
    out
}

fn tokenize(stmt: &str) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let b = stmt.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '`' => {
                let start = i + 1;
                let end = stmt[start..].find('`').ok_or("unterminated identifier")? + start;
                out.push(Tok::Ident(stmt[start..end].to_string()));
                i = end + 1;
            }
            '\'' | '"' => {
                let q = c;
                let mut s = String::new();
                i += 1;
                let mut closed = false;
                while i < b.len() {
                    let ch = b[i] as char;
                    if ch == '\\' && i + 1 < b.len() {
                        let n = b[i + 1] as char;
                        s.push(match n {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            '0' => '\0',
                            'b' => '\u{8}',
                            'Z' => '\u{1a}',
                            other => other,
                        });
                        i += 2;
                        continue;
                    }
                    if ch == q {
                        if i + 1 < b.len() && b[i + 1] as char == q {
                            s.push(q);
                            i += 2;
                            continue;
                        }
                        closed = true;
                        i += 1;
                        break;
                    }
                    s.push(ch);
                    i += 1;
                }
                if !closed {
                    return Err("unterminated string literal".into());
                }
                out.push(Tok::Str(s));
            }
            c if c.is_ascii_digit() || (c == '.' && i + 1 < b.len() && (b[i + 1] as char).is_ascii_digit()) => {
                let start = i;
                while i < b.len() {
                    let ch = b[i] as char;
                    if ch.is_ascii_digit() || ch == '.' || ch == 'e' || ch == 'E'
                        || ((ch == '+' || ch == '-')
                            && i > start
                            && (b[i - 1] as char == 'e' || b[i - 1] as char == 'E'))
                    {
                        i += 1;
                    } else {
                        break;
                    }
                }
                out.push(Tok::Num(stmt[start..i].to_string()));
            }
            c if c.is_ascii_alphabetic() || c == '_' || c == '$' || (c as u32) > 127 => {
                let start = i;
                while i < b.len() {
                    let ch = b[i] as char;
                    if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' || (ch as u32) > 127 {
                        i += 1;
                    } else {
                        break;
                    }
                }
                out.push(Tok::Ident(stmt[start..i].to_string()));
            }
            _ => {
                // multi-char puncts first
                let two = if i + 1 < b.len() { &stmt[i..i + 2] } else { "" };
                let matched = match two {
                    "<=" | ">=" | "<>" | "!=" | "<<" | ">>" => {
                        out.push(Tok::Punct(two.to_string()));
                        true
                    }
                    _ => false,
                };
                if matched {
                    i += 2;
                    continue;
                }
                let one = &stmt[i..i + 1];
                if "()<=><>=+-*/%;.,~".contains(one) {
                    out.push(Tok::Punct(one.to_string()));
                    i += 1;
                } else {
                    return Err(format!("unexpected character {one:?}"));
                }
            }
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- AST

#[derive(Debug, Clone)]
pub enum Expr {
    Lit(Value),
    Col(String),
    Func(String, Vec<Expr>),
    Star,
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Like(Box<Expr>, Box<Expr>, bool),
    In(Box<Expr>, Vec<Expr>, bool),
    IsNull(Box<Expr>, bool),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    And,
    Or,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Debug, Clone)]
pub enum SelectItem {
    Star,
    QualifiedStar(String),
    Expr(Expr, Option<String>),
}

#[derive(Debug, Clone)]
pub struct SelectStmt {
    pub items: Vec<SelectItem>,
    pub from: Option<(String, Option<String>)>,
    pub where_: Option<Expr>,
    pub order: Vec<(String, bool)>,
    pub limit: Option<(u64, u64)>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Select(SelectStmt),
    Insert { table: String, cols: Option<Vec<String>>, rows: Vec<Vec<Expr>> },
    Update { table: String, sets: Vec<(String, Expr)>, where_: Option<Expr> },
    Delete { table: String, where_: Option<Expr> },
    CreateDb { name: String, if_not_exists: bool },
    DropDb { name: String, if_exists: bool },
    CreateTable { name: String, cols: Vec<Column>, if_not_exists: bool },
    DropTable { name: String, if_exists: bool },
    Truncate { table: String },
    Use { name: String },
    AlterAddPk { table: String, cols: Vec<String> },
    AlterModify { table: String, old: Option<String>, col: Column },
    ShowDatabases,
    ShowTables { db: Option<String> },
    ShowColumns { table: String },
    Describe { table: String },
    NoOp,
}

// ---------------------------------------------------------------- parser

pub struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    pub fn new(stmt: &str) -> Result<Parser, String> {
        let toks = tokenize(stmt)?;
        Ok(Parser { toks, pos: 0 })
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn is_kw(&self, kw: &str) -> bool {
        matches!(self.peek(), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case(kw))
    }

    fn eat_kw(&mut self, kw: &str) -> bool {
        if self.is_kw(kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn eat_punct(&mut self, p: &str) -> bool {
        if matches!(self.peek(), Some(Tok::Punct(s)) if s == p) {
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
            Err(format!("expected {p:?} near {:?}", self.peek()))
        }
    }

    fn ident(&mut self) -> Result<String, String> {
        match self.next() {
            Some(Tok::Ident(s)) => Ok(s),
            other => Err(format!("expected identifier, got {other:?}")),
        }
    }

    fn ident_or_kw(&mut self) -> Result<String, String> {
        match self.next() {
            Some(Tok::Ident(s)) => Ok(s),
            other => Err(format!("expected identifier, got {other:?}")),
        }
    }

    fn opt_ident(&mut self) -> Option<String> {
        if matches!(self.peek(), Some(Tok::Ident(_))) {
            self.next().map(|t| match t {
                Tok::Ident(s) => s,
                _ => String::new(),
            })
        } else {
            None
        }
    }

    fn number(&mut self) -> Result<u64, String> {
        match self.next() {
            Some(Tok::Num(n)) => n
                .parse::<f64>()
                .map(|f| f as u64)
                .map_err(|_| format!("bad number {n:?}")),
            other => Err(format!("expected number, got {other:?}")),
        }
    }

    fn lit_value(&mut self) -> Result<Value, String> {
        match self.next() {
            Some(Tok::Str(s)) => Ok(Value::Str(s)),
            Some(Tok::Num(n)) => {
                if n.contains('.') || n.contains('e') || n.contains('E') {
                    n.parse::<f64>().map(Value::Float).map_err(|e| e.to_string())
                } else {
                    n.parse::<i64>().map(Value::Int).map_err(|e| e.to_string())
                }
            }
            Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("NULL") => Ok(Value::Null),
            Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("TRUE") => Ok(Value::Int(1)),
            Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("FALSE") => Ok(Value::Int(0)),
            other => Err(format!("expected literal, got {other:?}")),
        }
    }

    fn at_end(&self) -> bool {
        self.pos >= self.toks.len()
    }

    // ---- statement dispatch ----

    pub fn parse_stmt(&mut self) -> Result<Stmt, String> {
        // consume leading noise keywords that we always ignore
        if self.eat_kw("SET") {
            while !self.at_end() {
                self.next();
            }
            return Ok(Stmt::NoOp);
        }
        for start in [
            "START", "COMMIT", "ROLLBACK", "BEGIN", "LOCK", "UNLOCK", "FLUSH", "ANALYZE",
            "OPTIMIZE", "CHECK", "REPAIR",
        ] {
            if self.is_kw(start) {
                while !self.at_end() {
                    self.next();
                }
                return Ok(Stmt::NoOp);
            }
        }
        match self.next() {
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("SELECT") => self.parse_select(),
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("SHOW") => self.parse_show(),
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("DESCRIBE") || k.eq_ignore_ascii_case("DESC") => {
                let t = self.ident()?;
                Ok(Stmt::Describe { table: t })
            }
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("USE") => {
                Ok(Stmt::Use { name: self.ident()? })
            }
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("INSERT") => self.parse_insert(),
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("UPDATE") => self.parse_update(),
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("DELETE") => self.parse_delete(),
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("CREATE") => self.parse_create(),
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("DROP") => self.parse_drop(),
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("TRUNCATE") => {
                self.eat_kw("TABLE");
                Ok(Stmt::Truncate { table: self.ident()? })
            }
            Some(Tok::Ident(k)) if k.eq_ignore_ascii_case("ALTER") => self.parse_alter(),
            _ => Err("you have an error in your SQL syntax (1064)".to_string()),
        }
    }

    // ---- SELECT ----

    fn parse_select(&mut self) -> Result<Stmt, String> {
        // SELECT [DISTINCT] items — DISTINCT parsed but not applied (lab subset)
        self.eat_kw("DISTINCT");
        self.eat_kw("ALL");
        let mut items = Vec::new();
        loop {
            if self.eat_punct("*") {
                items.push(SelectItem::Star);
            } else if matches!(self.peek(), Some(Tok::Ident(_))) {
                // ident (. ident | . * | '(' args ')' | plain)
                let first = self.ident_or_kw()?;
                if self.eat_punct(".") {
                    if self.eat_punct("*") {
                        items.push(SelectItem::QualifiedStar(first));
                    } else {
                        let col = self.ident()?;
                        let alias = self.parse_alias()?;
                        items.push(SelectItem::Expr(Expr::Col(format!("{first}.{col}")), alias));
                    }
                } else if self.eat_punct("(") {
                    let mut args = Vec::new();
                    if !self.eat_punct(")") {
                        loop {
                            if self.eat_punct("*") {
                                args.push(Expr::Star);
                            } else {
                                args.push(self.parse_expr()?);
                            }
                            if self.eat_punct(",") {
                                continue;
                            }
                            self.expect_punct(")")?;
                            break;
                        }
                    }
                    let alias = self.parse_alias()?;
                    items.push(SelectItem::Expr(Expr::Func(first.to_uppercase(), args), alias));
                } else {
                    let alias = self.parse_alias()?;
                    items.push(SelectItem::Expr(Expr::Col(first), alias));
                }
            } else {
                // bare literal / expression select item: SELECT 1, SELECT 'a'+1, ...
                let e = self.parse_expr()?;
                let alias = self.parse_alias()?;
                items.push(SelectItem::Expr(e, alias));
            }
            if self.eat_punct(",") {
                continue;
            }
            break;
        }
        let from = if self.eat_kw("FROM") {
            let t = self.ident()?;
            let alias = self.parse_alias()?;
            Some((t, alias))
        } else {
            None
        };
        let where_ = if self.eat_kw("WHERE") {
            Some(self.parse_expr()?)
        } else {
            None
        };
        let mut order = Vec::new();
        if self.eat_kw("ORDER") {
            self.expect_kw("BY")?;
            loop {
                let col = self.ident_or_kw()?;
                let desc = if self.eat_kw("DESC") {
                    true
                } else {
                    self.eat_kw("ASC");
                    false
                };
                order.push((col, desc));
                if self.eat_punct(",") {
                    continue;
                }
                break;
            }
        }
        let mut limit = None;
        if self.eat_kw("LIMIT") {
            let a = self.number()?;
            if self.eat_punct(",") {
                let b = self.number()?;
                limit = Some((a, b)); // offset, count
            } else if self.eat_kw("OFFSET") {
                let off = self.number()?;
                limit = Some((off, a));
            } else {
                limit = Some((0, a));
            }
        }
        Ok(Stmt::Select(SelectStmt { items, from, where_, order, limit }))
    }

    fn expect_kw(&mut self, kw: &str) -> Result<(), String> {
        if self.eat_kw(kw) {
            Ok(())
        } else {
            Err(format!("expected {kw}, got {:?}", self.peek()))
        }
    }

    fn parse_alias(&mut self) -> Result<Option<String>, String> {
        if self.eat_kw("AS") {
            return Ok(Some(self.ident_or_kw()?));
        }
        // a bare identifier that is not a clause keyword starts an alias
        let candidate = match self.peek() {
            Some(Tok::Ident(s)) => {
                let k = s.to_uppercase();
                if matches!(
                    k.as_str(),
                    "WHERE" | "ORDER" | "LIMIT" | "GROUP" | "HAVING" | "UNION" | "FROM"
                        | "JOIN" | "LEFT" | "RIGHT" | "INNER" | "ON" | "AND" | "OR" | "NOT"
                        | "IN" | "IS" | "LIKE" | "ASC" | "DESC" | "AS" | "SET" | "VALUES"
                        | "INTO" | "OFFSET"
                ) {
                    None
                } else {
                    Some(s.clone())
                }
            }
            _ => None,
        };
        if let Some(name) = candidate {
            self.pos += 1;
            return Ok(Some(name));
        }
        Ok(None)
    }

    // ---- expressions ----

    pub fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        loop {
            if self.eat_kw("OR") || self.eat_punct("||") {
                let right = self.parse_and()?;
                left = Expr::Bin(BinOp::Or, Box::new(left), Box::new(right));
            } else if self.is_kw("XOR") {
                self.pos += 1;
                let right = self.parse_and()?;
                left = Expr::Bin(BinOp::Or, Box::new(left), Box::new(right));
            } else {
                return Ok(left);
            }
        }
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_not()?;
        loop {
            if self.eat_kw("AND") || self.eat_punct("&&") {
                let right = self.parse_not()?;
                left = Expr::Bin(BinOp::And, Box::new(left), Box::new(right));
            } else {
                return Ok(left);
            }
        }
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        if self.is_kw("NOT") {
            self.pos += 1;
            let inner = self.parse_not()?;
            return Ok(Expr::Not(Box::new(inner)));
        }
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> Result<Expr, String> {
        let left = self.parse_add()?;
        let neg = {
            if self.is_kw("NOT") {
                // expr NOT LIKE / NOT IN
                let save = self.pos;
                self.pos += 1;
                if self.is_kw("LIKE") || self.is_kw("IN") {
                    true
                } else {
                    self.pos = save;
                    false
                }
            } else {
                false
            }
        };
        if self.eat_kw("LIKE") {
            let pat = self.parse_add()?;
            return Ok(Expr::Like(Box::new(left), Box::new(pat), neg));
        }
        if self.eat_kw("IN") {
            self.expect_punct("(")?;
            let mut items = Vec::new();
            loop {
                items.push(self.parse_expr()?);
                if self.eat_punct(",") {
                    continue;
                }
                self.expect_punct(")")?;
                break;
            }
            return Ok(Expr::In(Box::new(left), items, neg));
        }
        if self.eat_kw("IS") {
            let neg2 = self.eat_kw("NOT");
            self.expect_kw("NULL")?;
            return Ok(Expr::IsNull(Box::new(left), neg2));
        }
        let op = if self.eat_punct("=") {
            Some(BinOp::Eq)
        } else if self.eat_punct("<>") || self.eat_punct("!=") {
            Some(BinOp::Ne)
        } else if self.eat_punct("<=") {
            Some(BinOp::Le)
        } else if self.eat_punct(">=") {
            Some(BinOp::Ge)
        } else if self.eat_punct("<") {
            Some(BinOp::Lt)
        } else if self.eat_punct(">") {
            Some(BinOp::Gt)
        } else {
            None
        };
        if let Some(op) = op {
            let right = self.parse_add()?;
            return Ok(Expr::Bin(op, Box::new(left), Box::new(right)));
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_mul()?;
        loop {
            let op = if self.eat_punct("+") {
                BinOp::Add
            } else if self.eat_punct("-") {
                BinOp::Sub
            } else {
                break;
            };
            let right = self.parse_mul()?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = if self.eat_punct("*") {
                BinOp::Mul
            } else if self.eat_punct("/") {
                BinOp::Div
            } else if self.eat_punct("%") {
                BinOp::Mod
            } else {
                break;
            };
            let right = self.parse_unary()?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        if self.eat_punct("-") {
            let inner = self.parse_unary()?;
            return Ok(Expr::Neg(Box::new(inner)));
        }
        if self.eat_punct("+") {
            return self.parse_unary();
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Tok::Str(s)) => Ok(Expr::Lit(Value::Str(s))),
            Some(Tok::Num(n)) => {
                if n.contains('.') || n.contains('e') || n.contains('E') {
                    Ok(Expr::Lit(Value::Float(n.parse::<f64>().map_err(|e| e.to_string())?)))
                } else {
                    Ok(Expr::Lit(Value::Int(n.parse::<i64>().map_err(|e| e.to_string())?)))
                }
            }
            Some(Tok::Punct(p)) if p == "(" => {
                let e = self.parse_expr()?;
                self.expect_punct(")")?;
                Ok(e)
            }
            Some(Tok::Punct(p)) if p == "*" => Ok(Expr::Star),
            Some(Tok::Ident(s)) => {
                let up = s.to_uppercase();
                match up.as_str() {
                    "NULL" => return Ok(Expr::Lit(Value::Null)),
                    "TRUE" => return Ok(Expr::Lit(Value::Int(1))),
                    "FALSE" => return Ok(Expr::Lit(Value::Int(0))),
                    "NOT" => {
                        let inner = self.parse_not()?;
                        return Ok(Expr::Not(Box::new(inner)));
                    }
                    _ => {}
                }
                if self.eat_punct(".") {
                    if self.eat_punct("*") {
                        return Ok(Expr::Col(format!("{s}.*")));
                    }
                    let col = self.ident()?;
                    return Ok(Expr::Col(format!("{s}.{col}")));
                }
                if self.eat_punct("(") {
                    let mut args = Vec::new();
                    if !self.eat_punct(")") {
                        loop {
                            if self.eat_punct("*") {
                                args.push(Expr::Star);
                            } else {
                                args.push(self.parse_expr()?);
                            }
                            if self.eat_punct(",") {
                                continue;
                            }
                            self.expect_punct(")")?;
                            break;
                        }
                    }
                    return Ok(Expr::Func(up, args));
                }
                Ok(Expr::Col(s))
            }
            other => Err(format!("unexpected token {other:?} in expression (1064)")),
        }
    }

    // ---- INSERT / UPDATE / DELETE ----

    fn table_name(&mut self) -> Result<String, String> {
        let t = self.ident()?;
        // allow db.table
        if self.eat_punct(".") {
            let c = self.ident()?;
            return Ok(format!("{t}.{c}"));
        }
        Ok(t)
    }

    fn parse_insert(&mut self) -> Result<Stmt, String> {
        self.expect_kw("INTO")?;
        let table = self.table_name()?;
        let mut cols = None;
        if self.eat_punct("(") {
            let mut list = Vec::new();
            loop {
                list.push(self.ident()?);
                if self.eat_punct(",") {
                    continue;
                }
                self.expect_punct(")")?;
                break;
            }
            cols = Some(list);
        }
        self.expect_kw("VALUES")?;
        let mut rows = Vec::new();
        loop {
            self.expect_punct("(")?;
            let mut vals = Vec::new();
            loop {
                if matches!(self.peek(), Some(Tok::Punct(p)) if p == ")") {
                    vals.push(Expr::Lit(Value::Null));
                } else {
                    vals.push(self.parse_expr()?);
                }
                if self.eat_punct(",") {
                    continue;
                }
                self.expect_punct(")")?;
                break;
            }
            rows.push(vals);
            if self.eat_punct(",") {
                continue;
            }
            break;
        }
        Ok(Stmt::Insert { table, cols, rows })
    }

    fn parse_update(&mut self) -> Result<Stmt, String> {
        let table = self.table_name()?;
        self.expect_kw("SET")?;
        let mut sets = Vec::new();
        loop {
            let col = self.ident()?;
            self.expect_punct("=")?;
            let val = self.parse_expr()?;
            sets.push((col, val));
            if self.eat_punct(",") {
                continue;
            }
            break;
        }
        let where_ = if self.eat_kw("WHERE") {
            Some(self.parse_expr()?)
        } else {
            None
        };
        Ok(Stmt::Update { table, sets, where_ })
    }

    fn parse_delete(&mut self) -> Result<Stmt, String> {
        self.expect_kw("FROM")?;
        let table = self.table_name()?;
        let where_ = if self.eat_kw("WHERE") {
            Some(self.parse_expr()?)
        } else {
            None
        };
        Ok(Stmt::Delete { table, where_ })
    }

    // ---- CREATE / DROP / ALTER ----

    fn parse_create(&mut self) -> Result<Stmt, String> {
        if self.eat_kw("DATABASE") || self.eat_kw("SCHEMA") {
            let if_not_exists = if self.eat_kw("IF") {
                self.expect_kw("NOT")?;
                self.expect_kw("EXISTS")?;
                true
            } else {
                false
            };
            return Ok(Stmt::CreateDb { name: self.ident()?, if_not_exists });
        }
        self.expect_kw("TABLE")?;
        let if_not_exists = if self.eat_kw("IF") {
            self.expect_kw("NOT")?;
            self.expect_kw("EXISTS")?;
            true
        } else {
            false
        };
        let name = self.table_name()?;
        self.expect_punct("(")?;
        let mut cols = Vec::new();
        loop {
            // table-level constraints
            let save = self.pos;
            if let Some(Tok::Ident(k)) = self.peek() {
                let kup = k.to_uppercase();
                if matches!(kup.as_str(), "PRIMARY" | "KEY" | "INDEX" | "UNIQUE" | "CONSTRAINT" | "FULLTEXT" | "FOREIGN") {
                    self.skip_constraint()?;
                    if self.eat_punct(",") {
                        continue;
                    }
                    self.expect_punct(")")?;
                    break;
                }
                let _ = save;
            }
            let col = self.parse_column_def()?;
            cols.push(col);
            if self.eat_punct(",") {
                continue;
            }
            self.expect_punct(")")?;
            break;
        }
        self.skip_table_options();
        Ok(Stmt::CreateTable { name, cols, if_not_exists })
    }

    fn skip_constraint(&mut self) -> Result<(), String> {
        // consume tokens up to the closing ')' of the column list —
        // the lab does not model keys beyond PRIMARY KEY in ALTER TABLE
        let mut depth = 0usize;
        while let Some(t) = self.next() {
            match t {
                Tok::Punct(p) if p == "(" => depth += 1,
                Tok::Punct(p) if p == ")" => {
                    if depth == 0 {
                        // this ')' ends the column list; caller re-checks for ','
                        self.pos -= 1;
                        return Ok(());
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
        Err("unterminated table definition (1064)".into())
    }

    fn parse_column_def(&mut self) -> Result<Column, String> {
        let name = self.ident()?;
        self.parse_column_def_body(name)
    }

    /// The type + modifier tail, for callers that already consumed the column
    /// name (ALTER ... MODIFY / CHANGE).
    fn parse_column_def_body(&mut self, name: String) -> Result<Column, String> {
        let type_word = self.ident_or_kw()?.to_uppercase();
        // two-word types: e.g. "DOUBLE PRECISION"
        if type_word == "DOUBLE" && self.is_kw("PRECISION") {
            self.pos += 1;
        }
        let mut ty = ColType::parse(&type_word);
        if ty == ColType::Text && type_word == "ENUM" || type_word == "SET" {
            ty = ColType::Varchar;
        }
        let mut len = None;
        let mut scale = None;
        if self.eat_punct("(") {
            let a = match self.next() {
                Some(Tok::Num(n)) => n.parse::<f64>().unwrap_or(0.0) as u32,
                _ => 0,
            };
            if self.eat_punct(",") {
                let b = match self.next() {
                    Some(Tok::Num(n)) => n.parse::<f64>().unwrap_or(0.0) as u32,
                    _ => 0,
                };
                len = Some(a);
                scale = Some(b);
            } else if self.eat_punct(")") {
                len = Some(a);
            } else {
                // ENUM('a','b') — string list
                while !self.at_end() && !self.eat_punct(")") {
                    self.next();
                }
                len = Some(255);
            }
            if scale.is_some() && !self.eat_punct(")") {
                self.expect_punct(")")?;
            }
        }
        let mut col = Column {
            name,
            ty,
            not_null: false,
            auto_inc: false,
            primary: false,
            default: None,
            len,
            scale,
        };
        loop {
            if self.eat_kw("NOT") {
                self.expect_kw("NULL")?;
                col.not_null = true;
            } else if self.eat_kw("NULL") {
                // explicit nullable
            } else if self.eat_kw("AUTO_INCREMENT") {
                col.auto_inc = true;
            } else if self.eat_kw("PRIMARY") {
                self.expect_kw("KEY")?;
                col.primary = true;
                col.not_null = true;
            } else if self.eat_kw("UNIQUE") {
                self.eat_kw("KEY");
            } else if self.eat_kw("DEFAULT") {
                if self.is_kw("CURRENT_TIMESTAMP") || self.is_kw("NOW") {
                    self.pos += 1;
                    self.eat_punct("(");
                    self.eat_punct(")");
                    col.default = Some(Value::Str(now_string()));
                } else {
                    col.default = Some(self.lit_value()?);
                }
            } else if self.eat_kw("UNSIGNED") || self.eat_kw("ZEROFILL") || self.eat_kw("BINARY")
                || self.eat_kw("CHARACTER") || self.eat_kw("COLLATE") || self.eat_kw("COMMENT")
                || self.eat_kw("ON") || self.eat_kw("REFERENCES") || self.eat_kw("CHECK")
            {
                // swallow the modifier's own argument: a charset word, a quoted
                // comment, or a parenthesised group — but never a clause keyword
                match self.peek() {
                    Some(Tok::Str(_)) => {
                        self.next();
                    }
                    Some(Tok::Ident(s)) => {
                        let up = s.to_uppercase();
                        let clause = matches!(
                            up.as_str(),
                            "NOT" | "NULL" | "DEFAULT" | "AUTO_INCREMENT" | "PRIMARY"
                                | "UNIQUE" | "KEY" | "COMMENT" | "COLLATE" | "CHARACTER"
                                | "UNSIGNED" | "ZEROFILL" | "BINARY" | "REFERENCES" | "CHECK"
                        );
                        if !clause {
                            self.next();
                        }
                    }
                    Some(Tok::Punct(p)) if p == "(" => {
                        let mut depth = 0usize;
                        while let Some(t) = self.next() {
                            match t {
                                Tok::Punct(p) if p == "(" => depth += 1,
                                Tok::Punct(p) if p == ")" => {
                                    depth -= 1;
                                    if depth == 0 {
                                        break;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            } else {
                break;
            }
        }
        Ok(col)
    }

    fn skip_table_options(&mut self) {
        // ENGINE=InnoDB DEFAULT CHARSET=latin1 ... — swallow the tail
        while !self.at_end() {
            self.next();
        }
    }

    fn parse_drop(&mut self) -> Result<Stmt, String> {
        if self.eat_kw("DATABASE") || self.eat_kw("SCHEMA") {
            let if_exists = if self.eat_kw("IF") {
                self.expect_kw("EXISTS")?;
                true
            } else {
                false
            };
            return Ok(Stmt::DropDb { name: self.ident()?, if_exists });
        }
        self.expect_kw("TABLE")?;
        let if_exists = if self.eat_kw("IF") {
            self.expect_kw("EXISTS")?;
            true
        } else {
            false
        };
        Ok(Stmt::DropTable { name: self.table_name()?, if_exists })
    }

    fn parse_alter(&mut self) -> Result<Stmt, String> {
        self.expect_kw("TABLE")?;
        let table = self.table_name()?;
        if self.eat_kw("ADD") {
            self.eat_kw("CONSTRAINT");
            if self.eat_kw("PRIMARY") {
                self.expect_kw("KEY")?;
                self.expect_punct("(")?;
                let mut cols = Vec::new();
                loop {
                    cols.push(self.ident()?);
                    if self.eat_punct(",") {
                        continue;
                    }
                    self.expect_punct(")")?;
                    break;
                }
                return Ok(Stmt::AlterAddPk { table, cols });
            }
            // other ADD forms (COLUMN x TYPE, KEY/INDEX/UNIQUE ...) are swallowed
            let mut depth = 0usize;
            while !self.at_end() {
                match self.next() {
                    Some(Tok::Punct(p)) if p == "(" => depth += 1,
                    Some(Tok::Punct(p)) if p == ")" => {
                        depth -= 1;
                        if depth < 0 {
                            self.pos -= 1;
                            break;
                        }
                    }
                    Some(Tok::Punct(p)) if p == "," && depth == 0 => {
                        self.pos -= 1;
                        break;
                    }
                    _ => {}
                }
            }
            return Ok(Stmt::NoOp);
        }
        if self.eat_kw("MODIFY") {
            self.eat_kw("COLUMN");
            let col_name = self.ident()?;
            let col = self.parse_column_def_body(col_name.clone())?;
            return Ok(Stmt::AlterModify { table, old: None, col });
        }
        if self.eat_kw("CHANGE") {
            self.eat_kw("COLUMN");
            let old = self.ident()?;
            let new_name = self.ident()?;
            let col = self.parse_column_def_body(new_name.clone())?;
            return Ok(Stmt::AlterModify { table, old: Some(old), col });
        }
        // any other ALTER form is swallowed
        while !self.at_end() {
            self.next();
        }
        Ok(Stmt::NoOp)
    }

    // ---- SHOW ----

    fn parse_show(&mut self) -> Result<Stmt, String> {
        if self.eat_kw("DATABASES") || self.eat_kw("SCHEMAS") {
            return Ok(Stmt::ShowDatabases);
        }
        if self.eat_kw("TABLES") {
            let db = if self.eat_kw("FROM") || self.eat_kw("IN") {
                Some(self.ident()?)
            } else {
                None
            };
            return Ok(Stmt::ShowTables { db });
        }
        if self.eat_kw("COLUMNS") || self.eat_kw("FIELDS") {
            if self.eat_kw("FROM") || self.eat_kw("IN") {
                let t = self.ident()?;
                self.eat_kw("FROM");
                self.eat_kw("IN");
                let _ = self.opt_ident();
                return Ok(Stmt::ShowColumns { table: t });
            }
        }
        if self.eat_kw("CREATE") {
            self.expect_kw("TABLE")?;
            let t = self.ident()?;
            return Ok(Stmt::ShowColumns { table: t });
        }
        if self.eat_kw("VARIABLES") || self.eat_kw("STATUS") || self.eat_kw("PROCESSLIST")
            || self.eat_kw("ENGINES") || self.eat_kw("CHARSET") || self.eat_kw("COLLATION")
            || self.eat_kw("GRANTS") || self.eat_kw("WARNINGS") || self.eat_kw("ERRORS")
            || self.eat_kw("TABLE_STATUS") || self.eat_kw("INDEX") || self.eat_kw("KEYS")
        {
            while !self.at_end() {
                self.next();
            }
            return Ok(Stmt::NoOp);
        }
        Err("unknown SHOW form (1064)".into())
    }
}

pub fn now_string() -> String {
    // local-time "YYYY-MM-DD HH:MM:SS" without std::time formatting helpers
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let (y, mo, d) = civil_from_days(days as i64);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}:{s:02}")
}

pub fn today_string() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let (y, mo, d) = civil_from_days((secs / 86400) as i64);
    format!("{y:04}-{mo:02}-{d:02}")
}

/// Howard Hinnant's civil-from-days algorithm (UTC; close enough for a lab).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
