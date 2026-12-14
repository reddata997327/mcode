//! Executor: script → statements → engine mutations → ResultSets.
//!
//! `Engine::run_script` is the entry the wire server and the JSON console
//! both call. MySQL error codes are preserved (1049/1046/1146/1054/1064/...)
//! because pentest payloads distinguish "unknown column" from "unknown table"
//! when probing injection.

use crate::hash::{md5_hex, sha1_hex, sha256_hex};
use crate::parse::{self, BinOp, Expr, SelectItem, SelectStmt, Stmt};
use crate::sql::{ColType, Column, Db, Engine, Outcome, ResultSet, Table, Value};

pub struct SqlError {
    pub code: u16,
    pub state: String,
    pub msg: String,
}

impl SqlError {
    fn new(code: u16, state: &str, msg: impl Into<String>) -> SqlError {
        SqlError { code, state: state.to_string(), msg: msg.into() }
    }
    pub fn syntax(msg: impl Into<String>) -> SqlError {
        SqlError::new(1064, "42000", msg)
    }
}

const SERVER_VERSION: &str = "8.0.36-lampp";

impl Engine {
    /// Run a whole script (possibly many statements); the last meaningful
    /// result wins, import-style. Any statement error aborts the script.
    pub fn run_script(&mut self, raw: &str) -> Result<Outcome, SqlError> {
        let stmts = parse::split_statements(raw);
        if stmts.is_empty() {
            return Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() });
        }
        let mut last = Outcome::Ok { affected: 0, insert_id: 0, info: String::new() };
        for s in stmts {
            last = self.run_one(&s)?;
        }
        Ok(last)
    }

    pub fn run_one(&mut self, raw: &str) -> Result<Outcome, SqlError> {
        let mut p = parse::Parser::new(raw).map_err(SqlError::syntax)?;
        let stmt = p.parse_stmt().map_err(SqlError::syntax)?;
        self.exec(stmt)
    }

    fn err_no_db(&self) -> SqlError {
        SqlError::new(1046, "3D000", "No database selected")
    }

    fn resolve_db(&self, given: Option<&str>) -> Result<String, SqlError> {
        if let Some(g) = given {
            let g = g.to_lowercase();
            if self.dbs.contains_key(&g) {
                return Ok(g);
            }
            return Err(SqlError::new(1049, "42000", format!("Unknown database '{g}'")));
        }
        match &self.current {
            Some(c) => Ok(c.clone()),
            None => Err(self.err_no_db()),
        }
    }

    fn table_mut(&mut self, name: &str) -> Result<&mut Table, SqlError> {
        let db = self.resolve_db(None)?;
        let key = name.to_lowercase();
        let tbl = self
            .dbs
            .get_mut(&db)
            .and_then(|d| d.tables.get_mut(&key));
        match tbl {
            Some(t) => Ok(t),
            None => Err(SqlError::new(
                1146,
                "42S02",
                format!("Table '{db}.{key}' doesn't exist"),
            )),
        }
    }

    fn table_exists(&self, name: &str) -> bool {
        if let Ok(db) = self.resolve_db(None) {
            return self.dbs.get(&db).map_or(false, |d| d.tables.contains_key(name));
        }
        false
    }

    fn col_index(t: &Table, name: &str) -> Result<usize, SqlError> {
        // strip a possible table qualifier ("t.col" from parsed expressions)
        let bare = name.rsplit('.').next().unwrap_or(name);
        t.cols
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(bare))
            .ok_or_else(|| {
                SqlError::new(
                    1054,
                    "42S22",
                    format!("Unknown column '{}' in 'field list'", bare),
                )
            })
    }

    fn exec(&mut self, stmt: Stmt) -> Result<Outcome, SqlError> {
        match stmt {
            Stmt::NoOp => Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() }),

            Stmt::Use { name } => {
                let key = name.to_lowercase();
                if self.dbs.contains_key(&key) {
                    self.current = Some(key);
                    Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() })
                } else {
                    Err(SqlError::new(1049, "42000", format!("Unknown database '{}'", key)))
                }
            }

            Stmt::CreateDb { name, if_not_exists } => {
                let key = name.to_lowercase();
                if self.dbs.contains_key(&key) {
                    if if_not_exists {
                        return Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() });
                    }
                    return Err(SqlError::new(1007, "HY000", format!("Can't create database '{}'; database exists", key)));
                }
                std::fs::create_dir_all(self.dir.join(&key)).map_err(|e| SqlError::new(1006, "HY000", e.to_string()))?;
                self.dbs.insert(key.clone(), Db::default());
                Ok(Outcome::Ok { affected: 1, insert_id: 0, info: String::new() })
            }

            Stmt::DropDb { name, if_exists } => {
                let key = name.to_lowercase();
                if !self.dbs.contains_key(&key) {
                    if if_exists {
                        return Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() });
                    }
                    return Err(SqlError::new(1008, "HY000", format!("Can't drop database '{}'; database doesn't exist", key)));
                }
                let _ = std::fs::remove_dir_all(self.dir.join(&key));
                self.dbs.remove(&key);
                if self.current.as_deref() == Some(key.as_str()) {
                    self.current = None;
                }
                Ok(Outcome::Ok { affected: 1, insert_id: 0, info: String::new() })
            }

            Stmt::CreateTable { name, cols, if_not_exists } => {
                let db = self.resolve_db(None)?;
                let key = name.to_lowercase();
                let dbh = self.dbs.get_mut(&db).ok_or_else(self_err_db)?;
                if dbh.tables.contains_key(&key) {
                    if if_not_exists {
                        return Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() });
                    }
                    return Err(SqlError::new(1050, "42S01", format!("Table '{db}.{key}' already exists")));
                }
                let t = Table { name: key.clone(), cols, rows: Vec::new(), next_auto: 1 };
                dbh.tables.insert(key.clone(), t);
                self.save_table(&db, &key).map_err(|e| SqlError::new(1006, "HY000", e))?;
                Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() })
            }

            Stmt::DropTable { name, if_exists } => {
                let db = self.resolve_db(None)?;
                let key = name.to_lowercase();
                let dbh = self.dbs.get_mut(&db).ok_or_else(self_err_db)?;
                if !dbh.tables.contains_key(&key) {
                    if if_exists {
                        return Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() });
                    }
                    return Err(SqlError::new(1051, "42S02", format!("Unknown table '{db}.{key}'")));
                }
                dbh.tables.remove(&key);
                let _ = std::fs::remove_file(self.dir.join(&db).join(format!("{key}.json")));
                Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() })
            }

            Stmt::Truncate { table } => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                {
                    let t = self.table_mut(&key)?;
                    t.rows.clear();
                    t.next_auto = 1;
                }
                self.save_table(&db, &key).map_err(|e| SqlError::new(1006, "HY000", e))?;
                Ok(Outcome::Ok { affected: 0, insert_id: 0, info: String::new() })
            }

            Stmt::AlterAddPk { table, cols } => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                {
                    let t = self.table_mut(&key)?;
                    for cn in &cols {
                        let idx = Self::col_index(t, cn)?;
                        t.cols[idx].primary = true;
                        t.cols[idx].not_null = true;
                    }
                }
                self.save_table(&db, &key).map_err(|e| SqlError::new(1006, "HY000", e))?;
                Ok(Outcome::Ok { affected: 0, insert_id: 0, info: "OK".into() })
            }

            Stmt::AlterModify { table, old, col } => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                {
                    let t = self.table_mut(&key)?;
                    // CHANGE old new: look the column up by its old name;
                    // MODIFY keeps the name, so the new name is the key.
                    let lookup = old.clone().unwrap_or_else(|| col.name.clone());
                    let idx = Self::col_index(t, &lookup)?;
                    // real MariaDB keeps keys and auto_increment through
                    // MODIFY unless they are explicitly dropped
                    let mut col = col;
                    col.primary = t.cols[idx].primary || col.primary;
                    col.auto_inc = t.cols[idx].auto_inc || col.auto_inc;
                    col.not_null = t.cols[idx].not_null || col.not_null;
                    t.cols[idx] = col;
                }
                self.save_table(&db, &key).map_err(|e| SqlError::new(1006, "HY000", e))?;
                Ok(Outcome::Ok { affected: 0, insert_id: 0, info: "OK".into() })
            }

            Stmt::ShowDatabases => {
                let mut rows = Vec::new();
                for k in self.dbs.keys() {
                    rows.push(vec![Value::Str(k.clone())]);
                }
                Ok(Outcome::Rows(ResultSet {
                    columns: vec!["Database".into()],
                    col_types: vec![ColType::Varchar],
                    rows,
                }))
            }

            Stmt::ShowTables { db } => {
                let d = self.resolve_db(db.as_deref())?;
                let mut rows = Vec::new();
                for k in self.dbs[&d].tables.keys() {
                    rows.push(vec![Value::Str(k.clone())]);
                }
                Ok(Outcome::Rows(ResultSet {
                    columns: vec![format!("Tables_in_{d}")],
                    col_types: vec![ColType::Varchar],
                    rows,
                }))
            }

            Stmt::ShowColumns { table } | Stmt::Describe { table } => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                let t = self.dbs[&db].tables.get(&key).ok_or_else(|| {
                    SqlError::new(1146, "42S02", format!("Table '{db}.{key}' doesn't exist"))
                })?;
                let mut rows = Vec::new();
                for c in &t.cols {
                    let null = if c.not_null { "NO" } else { "YES" };
                    let key_flag = if c.primary { "PRI" } else { "" };
                    let extra = if c.auto_inc { "auto_increment" } else { "" };
                    rows.push(vec![
                        Value::Str(c.name.clone()),
                        Value::Str(crate::sql::col_type_display(c)),
                        Value::Str(null.into()),
                        Value::Str(key_flag.into()),
                        c.default.clone().unwrap_or(Value::Null),
                        Value::Str(extra.into()),
                    ]);
                }
                Ok(Outcome::Rows(ResultSet {
                    columns: ["Field", "Type", "Null", "Key", "Default", "Extra"]
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                    col_types: vec![ColType::Varchar, ColType::Varchar, ColType::Varchar, ColType::Varchar, ColType::Varchar, ColType::Varchar],
                    rows,
                }))
            }

            Stmt::Insert { table, cols, rows } => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                let mut insert_id = 0u64;
                let mut affected = 0u64;
                {
                    let t = self.table_mut(&key)?;
                    let ncols = t.cols.len();
                    let col_pos: Vec<usize> = match &cols {
                        Some(list) => {
                            let mut v = Vec::new();
                            for c in list {
                                v.push(Self::col_index(t, c)?);
                            }
                            v
                        }
                        None => (0..ncols).collect(),
                    };
                    for raw_row in &rows {
                        if raw_row.len() != col_pos.len() {
                            return Err(SqlError::new(
                                1136,
                                "21S01",
                                format!("Column count doesn't match value count at row {}", affected + 1),
                            ));
                        }
                        let mut row: Vec<Value> = vec![Value::Null; ncols];
                        for (pos, expr) in col_pos.iter().zip(raw_row.iter()) {
                            let v = eval(expr, &[], None)?;
                            row[*pos] = v;
                        }
                        // defaults + auto_increment + not-null checks
                        for (i, c) in t.cols.clone().iter().enumerate() {
                            if row[i] == Value::Null && c.auto_inc {
                                row[i] = Value::Int(t.next_auto);
                                t.next_auto += 1;
                            } else if row[i] == Value::Null && c.default.is_some() {
                                row[i] = c.default.clone().unwrap();
                            } else if row[i] == Value::Null && c.not_null {
                                return Err(SqlError::new(
                                    1048,
                                    "23000",
                                    format!("Column '{}' cannot be null", c.name),
                                ));
                            }
                        }
                        // coerce into column types
                        for (i, c) in t.cols.iter().enumerate() {
                            row[i] = coerce(&row[i], c);
                        }
                        // bump auto counter past explicit values
                        for (i, c) in t.cols.iter().enumerate() {
                            if c.auto_inc {
                                if let Value::Int(v) = row[i] {
                                    if v >= t.next_auto {
                                        t.next_auto = v + 1;
                                    }
                                }
                            }
                        }
                        insert_id = t
                            .cols
                            .iter()
                            .position(|c| c.auto_inc)
                            .and_then(|i| match &row[i] {
                                Value::Int(v) => Some(*v as u64),
                                _ => None,
                            })
                            .unwrap_or(insert_id);
                        t.rows.push(row);
                        affected += 1;
                    }
                }
                self.save_table(&db, &key).map_err(|e| SqlError::new(1006, "HY000", e))?;
                Ok(Outcome::Ok { affected, insert_id, info: format!("Records: {affected}") })
            }

            Stmt::Update { table, sets, where_ } => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                let mut affected = 0u64;
                {
                    let t = self.table_mut(&key)?;
                    let mut set_pos = Vec::new();
                    for (c, _) in &sets {
                        set_pos.push(Self::col_index(t, c)?);
                    }
                    let cols_snap = t.cols.clone();
                    for ri in 0..t.rows.len() {
                        let matched = match &where_ {
                            Some(e) => eval(e, &t.rows[ri], Some(&cols_snap))?.truthy(),
                            None => true,
                        };
                        if !matched {
                            continue;
                        }
                        for (pos, (_, ex)) in set_pos.iter().zip(sets.iter()) {
                            let v = eval(ex, &t.rows[ri], Some(&cols_snap))?;
                            let c = cols_snap[*pos].clone();
                            t.rows[ri][*pos] = coerce(&v, &c);
                        }
                        affected += 1;
                    }
                }
                self.save_table(&db, &key).map_err(|e| SqlError::new(1006, "HY000", e))?;
                Ok(Outcome::Ok { affected, insert_id: 0, info: format!("Rows matched: {affected}  Changed: {affected}  Warnings: 0") })
            }

            Stmt::Delete { table, where_ } => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                let mut affected = 0u64;
                {
                    let t = self.table_mut(&key)?;
                    let cols_snap = t.cols.clone();
                    let mut keep = Vec::new();
                    for r in t.rows.drain(..) {
                        let matched = match &where_ {
                            Some(e) => eval(e, &r, Some(&cols_snap))?.truthy(),
                            None => true,
                        };
                        if matched {
                            affected += 1;
                        } else {
                            keep.push(r);
                        }
                    }
                    t.rows = keep;
                }
                self.save_table(&db, &key).map_err(|e| SqlError::new(1006, "HY000", e))?;
                Ok(Outcome::Ok { affected, insert_id: 0, info: String::new() })
            }

            Stmt::Select(sel) => self.exec_select(&sel),
        }
    }

    fn exec_select(&mut self, sel: &SelectStmt) -> Result<Outcome, SqlError> {
        // resolve the source
        let (src_rows, src_cols): (Vec<Vec<Value>>, Vec<Column>) = match &sel.from {
            Some((table, _alias)) => {
                let db = self.resolve_db(None)?;
                let key = table.to_lowercase();
                let t = self.dbs[&db].tables.get(&key).ok_or_else(|| {
                    SqlError::new(1146, "42S02", format!("Table '{db}.{key}' doesn't exist"))
                })?;
                (t.rows.clone(), t.cols.clone())
            }
            None => (vec![vec![]], Vec::new()),
        };

        // WHERE
        let mut rows = src_rows;
        if let Some(e) = &sel.where_ {
            rows.retain(|r| eval(e, r, Some(&src_cols)).map(|v| v.truthy()).unwrap_or(false));
        }

        // detect a bare aggregate over the whole set (COUNT/SUM/... without GROUP BY)
        let has_agg = sel.items.iter().any(|it| match it {
            SelectItem::Expr(Expr::Func(f, _), _) => {
                matches!(f.as_str(), "COUNT" | "SUM" | "MIN" | "MAX" | "AVG")
            }
            _ => false,
        });

        if has_agg {
            let mut agg_vals: Vec<Value> = Vec::new();
            let mut out_cols = Vec::new();
            let mut out_types = Vec::new();
            for it in &sel.items {
                match it {
                    SelectItem::Star | SelectItem::QualifiedStar(_) => {
                        // aggregates mixed with * are not modelled: NULL columns
                        for c in &src_cols {
                            out_cols.push(c.name.clone());
                            out_types.push(c.ty);
                            agg_vals.push(Value::Null);
                        }
                    }
                    SelectItem::Expr(e, alias) => {
                        let name = match (alias, e) {
                            (Some(a), _) => a.clone(),
                            (None, Expr::Func(f, _)) => f.clone(),
                            (None, Expr::Col(c)) => {
                                c.rsplit('.').next().unwrap_or(c).to_string()
                            }
                            _ => "expr".to_string(),
                        };
                        let (v, ty) = eval_agg(e, &rows, &src_cols)?;
                        out_cols.push(name);
                        out_types.push(ty);
                        agg_vals.push(v);
                    }
                }
            }
            let final_rows = if out_cols.is_empty() {
                Vec::new()
            } else {
                vec![agg_vals]
            };
            return Ok(Outcome::Rows(ResultSet {
                columns: out_cols,
                col_types: out_types,
                rows: final_rows,
            }));
        }

        // ORDER BY resolves against source columns first: MySQL sorts by any
        // table column even when it is not in the select list
        let mut sorted_in_src = false;
        if !sel.order.is_empty() {
            let mut keys = Vec::new();
            let mut all_src = true;
            for (name, desc) in &sel.order {
                match src_cols.iter().position(|c| c.name.eq_ignore_ascii_case(name)) {
                    Some(i) => keys.push((i, *desc)),
                    None => {
                        all_src = false;
                        break;
                    }
                }
            }
            if all_src {
                rows.sort_by(|a, b| {
                    for (idx, desc) in &keys {
                        let ord = cmp_values(&a[*idx], &b[*idx]);
                        let ord = if *desc { ord.reverse() } else { ord };
                        if ord != std::cmp::Ordering::Equal {
                            return ord;
                        }
                    }
                    std::cmp::Ordering::Equal
                });
                sorted_in_src = true;
            }
        }

        // plain projection
        let mut projected: Vec<Vec<Value>> = Vec::new();
        let mut out_cols = Vec::new();
        let mut out_types = Vec::new();
        for it in &sel.items {
            match it {
                SelectItem::Star => {
                    for (ci, c) in src_cols.iter().enumerate() {
                        out_cols.push(c.name.clone());
                        out_types.push(c.ty);
                        for (ri, r) in rows.iter().enumerate() {
                            if projected.len() <= ri {
                                projected.push(Vec::new());
                            }
                            projected[ri].push(r.get(ci).cloned().unwrap_or(Value::Null));
                        }
                    }
                }
                SelectItem::QualifiedStar(t) => {
                    let prefix = format!("{t}.");
                    for (ci, c) in src_cols.iter().enumerate() {
                        out_cols.push(format!("{prefix}{}", c.name));
                        out_types.push(c.ty);
                        for (ri, r) in rows.iter().enumerate() {
                            if projected.len() <= ri {
                                projected.push(Vec::new());
                            }
                            projected[ri].push(r.get(ci).cloned().unwrap_or(Value::Null));
                        }
                    }
                }
                SelectItem::Expr(e, alias) => {
                    let name = match (alias, e) {
                        (Some(a), _) => a.clone(),
                        (None, Expr::Col(c)) => c.split('.').last().unwrap_or(c).to_string(),
                        // MySQL names bare-literal columns by their own text
                        (None, Expr::Lit(v)) => v.as_text().unwrap_or_default(),
                        _ => "expr".to_string(),
                    };
                    let ty = guess_type(e, &src_cols);
                    out_cols.push(name);
                    out_types.push(ty);
                    for (ri, r) in rows.iter().enumerate() {
                        if projected.len() <= ri {
                            projected.push(Vec::new());
                        }
                        projected[ri].push(eval(e, r, Some(&src_cols))?);
                    }
                }
            }
        }
        apply_order_limit(&mut projected, &out_cols, sel, !sorted_in_src)?;
        Ok(Outcome::Rows(ResultSet { columns: out_cols, col_types: out_types, rows: projected }))
    }
}

fn self_err_db() -> SqlError {
    SqlError::new(1049, "42000", "Unknown database")
}

fn apply_order_limit(
    rows: &mut Vec<Vec<Value>>,
    cols: &[String],
    sel: &SelectStmt,
    do_sort: bool,
) -> Result<(), SqlError> {
    if do_sort && !sel.order.is_empty() {
        let mut keys = Vec::new();
        for (name, desc) in &sel.order {
            let idx = cols
                .iter()
                .position(|c| c.eq_ignore_ascii_case(name))
                .or_else(|| {
                    // ORDER BY <ordinal>
                    name.parse::<usize>().ok().map(|n| n.saturating_sub(1)).filter(|&i| i < cols.len())
                })
                .ok_or_else(|| {
                    SqlError::new(1054, "42S22", format!("Unknown column '{name}' in 'order clause'"))
                })?;
            keys.push((idx, *desc));
        }
        rows.sort_by(|a, b| {
            for (idx, desc) in &keys {
                let (x, y) = (&a[*idx], &b[*idx]);
                let ord = cmp_values(x, y);
                let ord = if *desc { ord.reverse() } else { ord };
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
            std::cmp::Ordering::Equal
        });
    }
    if let Some((off, cnt)) = sel.limit {
        let off = (off as usize).min(rows.len());
        let end = (off + cnt as usize).min(rows.len());
        *rows = rows[off..end].to_vec();
    }
    Ok(())
}

fn cmp_values(a: &Value, b: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a, b) {
        (Value::Null, Value::Null) => Ordering::Equal,
        (Value::Null, _) => Ordering::Less,
        (_, Value::Null) => Ordering::Greater,
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        _ => {
            let (fa, fb) = (a.as_f64(), b.as_f64());
            if num_like(a) && num_like(b) {
                fa.partial_cmp(&fb).unwrap_or(Ordering::Equal)
            } else {
                let (sa, sb) = (
                    a.as_text().unwrap_or_default(),
                    b.as_text().unwrap_or_default(),
                );
                sa.cmp(&sb)
            }
        }
    }
}

fn num_like(v: &Value) -> bool {
    match v {
        Value::Int(_) | Value::Float(_) => true,
        Value::Str(s) => s.trim().parse::<f64>().is_ok(),
        Value::Null => false,
    }
}

fn coerce(v: &Value, c: &Column) -> Value {
    match v {
        Value::Null => Value::Null,
        Value::Str(s) if c.ty == ColType::Int || c.ty == ColType::BigInt => {
            let t = s.trim();
            match t.parse::<i64>() {
                Ok(i) => Value::Int(i),
                Err(_) => match t.parse::<f64>() {
                    Ok(f) => Value::Int(f as i64),
                    Err(_) => Value::Int(0),
                },
            }
        }
        Value::Str(s) if c.ty == ColType::Float || c.ty == ColType::Decimal => {
            Value::Float(s.trim().parse::<f64>().unwrap_or(0.0))
        }
        _ => match c.ty {
            ColType::Int | ColType::BigInt => match v {
                Value::Float(f) => Value::Int(*f as i64),
                other => other.clone(),
            },
            ColType::Float | ColType::Decimal => match v {
                Value::Int(i) => Value::Float(*i as f64),
                other => other.clone(),
            },
            _ => match v.as_text() {
                Some(s) => Value::Str(s),
                None => Value::Null,
            },
        },
    }
}

// ---------------------------------------------------------------- expression eval

fn eval(
    e: &Expr,
    row: &[Value],
    cols: Option<&Vec<Column>>,
) -> Result<Value, SqlError> {
    match e {
        Expr::Lit(v) => Ok(v.clone()),
        Expr::Star => Ok(Value::Int(1)),
        Expr::Col(name) => {
            let cols = cols.ok_or_else(|| SqlError::syntax("column outside query"))?;
            let bare = name.rsplit('.').next().unwrap_or(name);
            match cols.iter().position(|c| c.name.eq_ignore_ascii_case(bare)) {
                Some(i) => Ok(row.get(i).cloned().unwrap_or(Value::Null)),
                None => Err(SqlError::new(
                    1054,
                    "42S22",
                    format!("Unknown column '{bare}' in 'where clause'"),
                )),
            }
        }
        Expr::Not(inner) => Ok(Value::Int(!eval(inner, row, cols)?.truthy() as i64)),
        Expr::Neg(inner) => {
            let v = eval(inner, row, cols)?;
            Ok(match v {
                Value::Int(i) => Value::Int(-i),
                Value::Float(f) => Value::Float(-f),
                Value::Null => Value::Null,
                Value::Str(s) => match s.trim().parse::<f64>() {
                    Ok(f) => Value::Float(-f),
                    Err(_) => Value::Int(0),
                },
            })
        }
        Expr::IsNull(inner, neg) => {
            let v = eval(inner, row, cols)?;
            let isnull = v == Value::Null;
            Ok(Value::Int((isnull != *neg) as i64))
        }
        Expr::Like(inner, pat, neg) => {
            let v = eval(inner, row, cols)?;
            let p = eval(pat, row, cols)?;
            if v == Value::Null || p == Value::Null {
                return Ok(Value::Null);
            }
            let text = v.as_text().unwrap_or_default().to_lowercase();
            let pat = p.as_text().unwrap_or_default().to_lowercase();
            let hit = like_match(&text, &pat);
            Ok(Value::Int((hit != *neg) as i64))
        }
        Expr::In(inner, items, neg) => {
            let v = eval(inner, row, cols)?;
            if v == Value::Null {
                return Ok(Value::Null);
            }
            let mut hit = false;
            for it in items {
                let w = eval(it, row, cols)?;
                if v.loose_eq(&w) {
                    hit = true;
                    break;
                }
            }
            Ok(Value::Int((hit != *neg) as i64))
        }
        Expr::Bin(op, l, r) => {
            // short-circuit AND/OR on the *result* side
            match op {
                BinOp::And => {
                    let lv = eval(l, row, cols)?;
                    if !lv.truthy() {
                        return Ok(Value::Int(0));
                    }
                    let rv = eval(r, row, cols)?;
                    Ok(Value::Int(rv.truthy() as i64))
                }
                BinOp::Or => {
                    let lv = eval(l, row, cols)?;
                    if lv.truthy() {
                        return Ok(Value::Int(1));
                    }
                    let rv = eval(r, row, cols)?;
                    Ok(Value::Int(rv.truthy() as i64))
                }
                _ => {
                    let lv = eval(l, row, cols)?;
                    let rv = eval(r, row, cols)?;
                    arith(*op, &lv, &rv)
                }
            }
        }
        Expr::Func(name, args) => eval_func(name, args, row, cols),
    }
}

fn arith(op: BinOp, a: &Value, b: &Value) -> Result<Value, SqlError> {
    use BinOp::*;
    if a == &Value::Null || b == &Value::Null {
        return Ok(Value::Null);
    }
    match op {
        Eq | Ne | Lt | Le | Gt | Ge => {
            let ord = cmp_values(a, b);
            let hit = match op {
                Eq => a.loose_eq(b),
                Ne => !a.loose_eq(b),
                Lt => ord == std::cmp::Ordering::Less,
                Le => ord != std::cmp::Ordering::Greater,
                Gt => ord == std::cmp::Ordering::Greater,
                Ge => ord != std::cmp::Ordering::Less,
                _ => false,
            };
            Ok(Value::Int(hit as i64))
        }
        Add => Ok(Value::Float(a.as_f64() + b.as_f64()).simplify()),
        Sub => Ok(Value::Float(a.as_f64() - b.as_f64()).simplify()),
        Mul => Ok(Value::Float(a.as_f64() * b.as_f64()).simplify()),
        Div => {
            let d = b.as_f64();
            if d == 0.0 {
                return Ok(Value::Null);
            }
            Ok(Value::Float(a.as_f64() / d).simplify())
        }
        Mod => {
            let d = b.as_f64();
            if d == 0.0 {
                return Ok(Value::Null);
            }
            Ok(Value::Float(a.as_f64() % d).simplify())
        }
        And | Or => Ok(Value::Int(a.truthy() as i64 & b.truthy() as i64)),
    }
}

trait Simplify {
    fn simplify(self) -> Value;
}
impl Simplify for Value {
    fn simplify(self) -> Value {
        match self {
            Value::Float(f) if f.fract() == 0.0 && f.abs() < 9e15 => Value::Int(f as i64),
            other => other,
        }
    }
}

fn like_match(text: &str, pat: &str) -> bool {
    // recursive glob with % (any run) and _ (any one char)
    fn go(t: &[char], p: &[char]) -> bool {
        if p.is_empty() {
            return t.is_empty();
        }
        match p[0] {
            '%' => {
                if go(t, &p[1..]) {
                    return true;
                }
                if !t.is_empty() {
                    return go(&t[1..], p);
                }
                false
            }
            '_' => !t.is_empty() && go(&t[1..], &p[1..]),
            c => !t.is_empty() && t[0] == c && go(&t[1..], &p[1..]),
        }
    }
    let tc: Vec<char> = text.chars().collect();
    let pc: Vec<char> = pat.chars().collect();
    go(&tc, &pc)
}

fn eval_func(
    name: &str,
    args: &[Expr],
    row: &[Value],
    cols: Option<&Vec<Column>>,
) -> Result<Value, SqlError> {
    let arg = |i: usize| -> Result<Value, SqlError> {
        match args.get(i) {
            Some(a) => eval(a, row, cols),
            None => Err(SqlError::syntax(format!("missing argument {i} for {name}"))),
        }
    };
    match name {
        "CONCAT" => {
            let mut out = String::new();
            for a in args {
                let v = eval(a, row, cols)?;
                match v {
                    Value::Null => return Ok(Value::Null),
                    other => out.push_str(&other.as_text().unwrap_or_default()),
                }
            }
            Ok(Value::Str(out))
        }
        "CONCAT_WS" => {
            let sep = arg(0)?;
            let sep = sep.as_text().unwrap_or_default();
            let mut parts = Vec::new();
            for a in args.iter().skip(1) {
                let v = eval(a, row, cols)?;
                if v != Value::Null {
                    parts.push(v.as_text().unwrap_or_default());
                }
            }
            Ok(Value::Str(parts.join(&sep)))
        }
        "UPPER" | "UCASE" => Ok(Value::Str(arg(0)?.as_text().unwrap_or_default().to_uppercase())),
        "LOWER" | "LCASE" => Ok(Value::Str(arg(0)?.as_text().unwrap_or_default().to_lowercase())),
        "LENGTH" | "CHAR_LENGTH" | "CHARACTER_LENGTH" => {
            Ok(Value::Int(arg(0)?.as_text().unwrap_or_default().chars().count() as i64))
        }
        "TRIM" => Ok(Value::Str(arg(0)?.as_text().unwrap_or_default().trim().to_string())),
        "SUBSTRING" | "SUBSTR" | "MID" => {
            let s = arg(0)?.as_text().unwrap_or_default();
            let start = arg(1)?.as_f64() as i64;
            let chars: Vec<char> = s.chars().collect();
            let begin = if start > 0 { (start - 1).max(0) as usize } else if start < 0 {
                let back = (-start) as usize;
                if back > chars.len() { 0 } else { chars.len() - back }
            } else {
                0
            };
            let out: String = match args.len() >= 3 {
                true => {
                    let n = arg(2)?.as_f64() as usize;
                    chars[begin.min(chars.len())..].iter().take(n).collect()
                }
                false => chars[begin.min(chars.len())..].iter().collect(),
            };
            Ok(Value::Str(out))
        }
        "REPLACE" => {
            let s = arg(0)?.as_text().unwrap_or_default();
            let from = arg(1)?.as_text().unwrap_or_default();
            let to = arg(2)?.as_text().unwrap_or_default();
            Ok(Value::Str(if from.is_empty() { s } else { s.replace(&from, &to) }))
        }
        "MD5" => Ok(Value::Str(md5_hex(&arg(0)?.as_text().unwrap_or_default().into_bytes()))),
        "SHA1" => Ok(Value::Str(sha1_hex(&arg(0)?.as_text().unwrap_or_default().into_bytes()))),
        "SHA" => Ok(Value::Str(sha1_hex(&arg(0)?.as_text().unwrap_or_default().into_bytes()))),
        "SHA2" => {
            let data = arg(0)?.as_text().unwrap_or_default().into_bytes();
            let bits = args.get(1).map(|a| eval(a, row, cols).ok()).unwrap_or(None);
            let b = match bits {
                Some(Value::Int(224)) => sha256_hex(&data)[..56].to_string(),
                _ => sha256_hex(&data),
            };
            Ok(Value::Str(b))
        }
        "NOW" | "CURRENT_TIMESTAMP" | "SYSDATE" => Ok(Value::Str(parse::now_string())),
        "CURDATE" | "CURRENT_DATE" => Ok(Value::Str(parse::today_string())),
        "UNIX_TIMESTAMP" => Ok(Value::Int(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64)),
        "VERSION" => Ok(Value::Str(SERVER_VERSION.to_string())),
        "DATABASE" | "SCHEMA" => {
            // resolved by caller context — engine passes db via fake column? keep simple:
            Ok(Value::Str(String::new()))
        }
        "IFNULL" => {
            let v = arg(0)?;
            if v == Value::Null {
                arg(1)
            } else {
                Ok(v)
            }
        }
        "COALESCE" => {
            for a in args {
                let v = eval(a, row, cols)?;
                if v != Value::Null {
                    return Ok(v);
                }
            }
            Ok(Value::Null)
        }
        "ABS" => {
            let v = arg(0)?;
            Ok(Value::Float(v.as_f64().abs()).simplify())
        }
        "ROUND" => {
            let v = arg(0)?;
            let digits = if args.len() > 1 { arg(1)?.as_f64() as i32 } else { 0 };
            let f = v.as_f64();
            let m = 10f64.powi(digits);
            Ok(Value::Float((f * m).round() / m).simplify())
        }
        "FLOOR" => Ok(Value::Int(arg(0)?.as_f64().floor() as i64)),
        "CEIL" | "CEILING" => Ok(Value::Int(arg(0)?.as_f64().ceil() as i64)),
        "RAND" => Ok(Value::Float(pseudo_rand())),
        "LEFT" => {
            let s = arg(0)?.as_text().unwrap_or_default();
            let n = arg(1)?.as_f64() as usize;
            Ok(Value::Str(s.chars().take(n).collect()))
        }
        "RIGHT" => {
            let s = arg(0)?.as_text().unwrap_or_default();
            let n = arg(1)?.as_f64() as usize;
            let chars: Vec<char> = s.chars().collect();
            let start = chars.len().saturating_sub(n);
            Ok(Value::Str(chars[start..].iter().collect()))
        }
        "REVERSE" => Ok(Value::Str(arg(0)?.as_text().unwrap_or_default().chars().rev().collect())),
        _ => Err(SqlError::new(1305, "42000", format!("FUNCTION lab.{name} does not exist"))),
    }
}

fn pseudo_rand() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos();
    (n % 1_000_000) as f64 / 1_000_000.0
}

fn eval_agg(
    e: &Expr,
    rows: &[Vec<Value>],
    cols: &Vec<Column>,
) -> Result<(Value, ColType), SqlError> {
    match e {
        Expr::Func(f, fargs) => match f.as_str() {
            "COUNT" => {
                if matches!(fargs.first(), Some(Expr::Star)) {
                    return Ok((Value::Int(rows.len() as i64), ColType::BigInt));
                }
                // COUNT(col) counts non-null
                let mut n = 0i64;
                for r in rows {
                    if eval(&fargs[0], r, Some(cols))? != Value::Null {
                        n += 1;
                    }
                }
                Ok((Value::Int(n), ColType::BigInt))
            }
            "SUM" | "AVG" | "MIN" | "MAX" => {
                if fargs.is_empty() {
                    return Err(SqlError::syntax(format!("{f} needs an argument")));
                }
                let mut vals = Vec::new();
                for r in rows {
                    vals.push(eval(&fargs[0], r, Some(cols))?);
                }
                let vals: Vec<Value> = vals.into_iter().filter(|v| v != &Value::Null).collect();
                if vals.is_empty() {
                    return Ok((Value::Null, ColType::Float));
                }
                match f.as_str() {
                    "SUM" => {
                        let s: f64 = vals.iter().map(|v| v.as_f64()).sum();
                        Ok((Value::Float(s).simplify(), ColType::Float))
                    }
                    "AVG" => {
                        let s: f64 = vals.iter().map(|v| v.as_f64()).sum();
                        Ok((Value::Float(s / vals.len() as f64), ColType::Float))
                    }
                    "MIN" => {
                        let m = vals.iter().min_by(|a, b| cmp_values(a, b)).unwrap().clone();
                        Ok((m, guess_type(&fargs[0], cols)))
                    }
                    _ => {
                        let m = vals.iter().max_by(|a, b| cmp_values(a, b)).unwrap().clone();
                        Ok((m, guess_type(&fargs[0], cols)))
                    }
                }
            }
            // non-aggregate function inside an aggregate select: evaluate on first row
            _ => {
                let r = rows.first().cloned().unwrap_or_default();
                let v = eval(e, &r, Some(cols))?;
                Ok((v, guess_type(e, cols)))
            }
        },
        other => {
            let r = rows.first().cloned().unwrap_or_default();
            let v = eval(other, &r, Some(cols))?;
            Ok((v, guess_type(other, cols)))
        }
    }
}

fn guess_type(e: &Expr, cols: &Vec<Column>) -> ColType {
    match e {
        Expr::Col(c) => {
            let bare = c.rsplit('.').next().unwrap_or(c);
            cols.iter()
                .find(|x| x.name.eq_ignore_ascii_case(bare))
                .map(|x| x.ty)
                .unwrap_or(ColType::Varchar)
        }
        Expr::Lit(Value::Int(_)) => ColType::BigInt,
        Expr::Lit(Value::Float(_)) => ColType::Float,
        _ => ColType::Varchar,
    }
}

// (hash implementations live in hash.rs, shared with the httpd's PHP layer)
