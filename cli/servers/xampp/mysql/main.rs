//! mysqld — the MariaDB-style server of the XAMPP lab stack, pure Rust.
//!
//! Two listeners, one data owner (the engine in `sql.rs` + `exec.rs`):
//!
//!   127.0.0.1:3306   real MySQL client/server protocol, handshake v10,
//!                    mysql_native_password, COM_QUERY text resultsets —
//!                    so the agent's existing `sec_db` (pymysql) tool and
//!                    any mysql CLI connect with zero changes.
//!   127.0.0.1:33061  JSON-line SQL console: one JSON object in, one JSON
//!                    object out. Used by the PHP engine, the `lampp`
//!                    controller and the `sec_xampp` MCP tool.
//!
//! The protocol is deliberately the *real* wire format (not a lookalike):
//! pentest tooling (pymysql, sqlmap-style probes) sniffs the handshake and
//! behaves exactly as it would against MariaDB.
//!
//! Lab conventions: binds loopback only, accepts any credentials (root with
//! any password), imports the seed SQL on first boot.

mod exec;
mod hash;
mod parse;
mod sql;

use exec::SqlError;
use sql::{ColType, Outcome};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const SERVER_VERSION: &str = "8.0.36-lampp";
const PLUGIN_NAME: &str = "mysql_native_password";

// capability flags we advertise (no SSL, no DEPRECATE_EOF, no MULTI_STMT)
const CLIENT_LONG_PASSWORD: u32 = 0x1;
const CLIENT_FOUND_ROWS: u32 = 0x2;
const CLIENT_LONG_FLAG: u32 = 0x4;
const CLIENT_CONNECT_WITH_DB: u32 = 0x8;
const CLIENT_PROTOCOL_41: u32 = 0x200;
const CLIENT_TRANSACTIONS: u32 = 0x2000;
const CLIENT_SECURE_CONNECTION: u32 = 0x8000;
const CLIENT_PLUGIN_AUTH: u32 = 0x80000;

const CAPS: u32 = CLIENT_LONG_PASSWORD
    | CLIENT_FOUND_ROWS
    | CLIENT_LONG_FLAG
    | CLIENT_CONNECT_WITH_DB
    | CLIENT_PROTOCOL_41
    | CLIENT_TRANSACTIONS
    | CLIENT_SECURE_CONNECTION
    | CLIENT_PLUGIN_AUTH;

const STATUS_AUTOCOMMIT: u16 = 0x0002;
const MAX_PACKET: usize = 0xFFFFFF;

fn main() {
    let mut listen = "127.0.0.1:3306".to_string();
    let mut console = "127.0.0.1:33061".to_string();
    let mut datadir = default_datadir();
    let mut seed: Option<String> = None;
    let mut max_rows: usize = 1000;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--listen" => {
                i += 1;
                listen = args.get(i).cloned().unwrap_or(listen);
            }
            "--console" => {
                i += 1;
                console = args.get(i).cloned().unwrap_or(console);
            }
            "--datadir" => {
                i += 1;
                datadir = PathBuf::from(args.get(i).cloned().unwrap_or_default());
            }
            "--seed" => {
                i += 1;
                seed = args.get(i).cloned();
            }
            "--max-rows" => {
                i += 1;
                max_rows = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(max_rows);
            }
            "-h" | "--help" => {
                println!(
                    "mysqld — the XAMPP lab database server\n\
                     --listen ADDR    MySQL wire protocol address (default 127.0.0.1:3306)\n\
                     --console ADDR   JSON SQL console address (default 127.0.0.1:33061)\n\
                     --datadir DIR    table storage root (default ~/.local/share/mcode/xampp/var/mysql)\n\
                     --seed FILE      SQL dump to import on first boot (empty datadir)\n\
                     --max-rows N     cap rows per resultset (default 1000)"
                );
                return;
            }
            other => {
                eprintln!("mysqld: unknown argument {other:?}");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    let engine = Arc::new(Mutex::new(sql::Engine::open(datadir.clone())));

    // first-boot seed import
    if let Some(seed_file) = seed {
        let empty = { engine.lock().unwrap().dbs.is_empty() };
        if empty {
            match std::fs::read_to_string(&seed_file) {
                Ok(raw) => {
                    let mut eng = engine.lock().unwrap();
                    match eng.run_script(&raw) {
                        Ok(_) => eprintln!("mysqld: seed imported from {seed_file}"),
                        Err(e) => {
                            eprintln!("mysqld: seed failed: {} {}", e.code, e.msg);
                            std::process::exit(3);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("mysqld: cannot read seed {seed_file}: {e}");
                    std::process::exit(3);
                }
            }
        }
    }

    // JSON console listener
    {
        let engine = Arc::clone(&engine);
        let console_addr = console.clone();
        std::thread::spawn(move || match TcpListener::bind(&console_addr) {
            Ok(l) => {
                eprintln!("mysqld: console ready on {console_addr}");
                for stream in l.incoming() {
                    if let Ok(s) = stream {
                        let eng = Arc::clone(&engine);
                        std::thread::spawn(move || serve_console(s, eng, max_rows));
                    }
                }
            }
            Err(e) => eprintln!("mysqld: console bind {console_addr} failed: {e}"),
        });
    }

    // MySQL wire listener
    let listener = match TcpListener::bind(&listen) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("mysqld: bind {listen} failed: {e}");
            std::process::exit(1);
        }
    };
    eprintln!(
        "mysqld: {SERVER_VERSION} ready on {listen} (datadir {})",
        datadir.display()
    );
    let mut conn_id: u32 = 1;
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            let eng = Arc::clone(&engine);
            let id = conn_id;
            conn_id = conn_id.wrapping_add(1);
            std::thread::spawn(move || serve_client(s, eng, id, max_rows));
        }
    }
}

fn default_datadir() -> PathBuf {
    if let Ok(x) = std::env::var("XAMPP_DATADIR") {
        return PathBuf::from(x);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".local/share/mcode/xampp/var/mysql")
}

// ================================================================ wire protocol

struct Conn {
    stream: TcpStream,
    seq: u8,
}

impl Conn {
    fn read_packet(&mut self) -> std::io::Result<Option<Vec<u8>>> {
        let mut head = [0u8; 4];
        match self.stream.read_exact(&mut head) {
            Ok(()) => {}
            Err(_) => return Ok(None),
        }
        let len = (head[0] as u32 | (head[1] as u32) << 8 | (head[2] as u32) << 16) as usize;
        self.seq = head[3].wrapping_add(1);
        let mut payload = vec![0u8; len];
        if len > 0 {
            self.stream.read_exact(&mut payload)?;
        }
        Ok(Some(payload))
    }

    fn write_packet(&mut self, payload: &[u8]) -> std::io::Result<()> {
        // split into MAX_PACKET-sized frames, sequence increments per frame
        if payload.is_empty() {
            let mut buf = [0u8; 4];
            buf[..3].copy_from_slice(&0u32.to_le_bytes()[..3]);
            buf[3] = self.seq;
            self.seq = self.seq.wrapping_add(1);
            return self.stream.write_all(&buf);
        }
        let mut offset = 0usize;
        while offset < payload.len() {
            let take = (payload.len() - offset).min(MAX_PACKET);
            let chunk = &payload[offset..offset + take];
            let mut buf = Vec::with_capacity(take + 4);
            let len_bytes = (take as u32).to_le_bytes();
            buf.extend_from_slice(&len_bytes[..3]);
            buf.push(self.seq);
            self.seq = self.seq.wrapping_add(1);
            buf.extend_from_slice(chunk);
            self.stream.write_all(&buf)?;
            offset += take;
        }
        Ok(())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }

    fn ok(&mut self, affected: u64, insert_id: u64, info: &str) -> std::io::Result<()> {
        let mut p = vec![0x00u8];
        p.extend_from_slice(&lenenc_u64(affected));
        p.extend_from_slice(&lenenc_u64(insert_id));
        p.extend_from_slice(&STATUS_AUTOCOMMIT.to_le_bytes());
        p.extend_from_slice(&0u16.to_le_bytes());
        if !info.is_empty() {
            p.extend_from_slice(info.as_bytes());
        }
        self.write_packet(&p)
    }

    fn err(&mut self, code: u16, state: &str, msg: &str) -> std::io::Result<()> {
        let mut p = vec![0xFFu8];
        p.extend_from_slice(&code.to_le_bytes());
        p.push(b'#');
        let mut st = state.to_string();
        st.truncate(5);
        while st.len() < 5 {
            st.push('0');
        }
        p.extend_from_slice(st.as_bytes());
        p.extend_from_slice(msg.as_bytes());
        self.write_packet(&p)
    }
}

fn lenenc_u64(v: u64) -> Vec<u8> {
    if v < 251 {
        vec![v as u8]
    } else if v < 65536 {
        let mut out = vec![0xFC];
        out.extend_from_slice(&(v as u16).to_le_bytes());
        out
    } else if v < 16_777_216 {
        let mut out = vec![0xFD];
        out.extend_from_slice(&(v as u32).to_le_bytes()[..3]);
        out
    } else {
        let mut out = vec![0xFE];
        out.extend_from_slice(&v.to_le_bytes());
        out
    }
}

fn lenenc_bytes(b: &[u8]) -> Vec<u8> {
    let mut out = lenenc_u64(b.len() as u64);
    out.extend_from_slice(b);
    out
}

fn cstring_at(buf: &[u8], pos: &mut usize) -> Option<String> {
    if *pos >= buf.len() {
        return None;
    }
    let start = *pos;
    let mut end = start;
    while end < buf.len() && buf[end] != 0 {
        end += 1;
    }
    let s = String::from_utf8_lossy(&buf[start..end]).to_string();
    *pos = (end + 1).min(buf.len());
    Some(s)
}

fn scramble() -> [u8; 20] {
    // unique per connection via nanos ^ pid, mapped to printable ASCII
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as u64;
    let pid = std::process::id() as u64;
    let mut state = nanos ^ (pid << 32) ^ 0x9E3779B97F4A7C15;
    let mut out = [0u8; 20];
    for b in out.iter_mut() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *b = 0x21 + ((state >> 24) as u8 % 0x5e);
    }
    out
}

fn serve_client(stream: TcpStream, engine: Arc<Mutex<sql::Engine>>, _conn_id: u32, max_rows: usize) {
    stream.set_nodelay(true).ok();
    let mut conn = Conn { stream, seq: 0 };

    // --- initial handshake v10 ---
    let sc = scramble();
    let mut hs = Vec::with_capacity(128);
    hs.push(0x0a);
    hs.extend_from_slice(SERVER_VERSION.as_bytes());
    hs.push(0);
    hs.extend_from_slice(&1u32.to_le_bytes()); // connection id
    hs.extend_from_slice(&sc[..8]);
    hs.push(0);
    hs.extend_from_slice(&(CAPS as u16).to_le_bytes());
    hs.push(45); // utf8mb4_general_ci
    hs.extend_from_slice(&STATUS_AUTOCOMMIT.to_le_bytes());
    hs.extend_from_slice(&((CAPS >> 16) as u16).to_le_bytes());
    hs.push(21); // auth plugin data length
    hs.extend_from_slice(&[0u8; 10]);
    hs.extend_from_slice(&sc[8..]);
    hs.push(0);
    hs.extend_from_slice(PLUGIN_NAME.as_bytes());
    hs.push(0);
    if conn.write_packet(&hs).and_then(|_| conn.flush()).is_err() {
        return;
    }

    // --- handshake response ---
    let resp = match conn.read_packet() {
        Ok(Some(p)) if !p.is_empty() => p,
        _ => return,
    };
    if resp.len() < 32 {
        let _ = conn.err(1043, "08S01", "Bad handshake");
        let _ = conn.flush();
        return;
    }
    let caps = u32::from_le_bytes([resp[0], resp[1], resp[2], resp[3]]);
    let mut pos = 32usize;
    if cstring_at(&resp, &mut pos).is_none() {
        let _ = conn.err(1043, "08S01", "Bad handshake (no user)");
        let _ = conn.flush();
        return;
    }
    // auth response
    if caps & CLIENT_PLUGIN_AUTH != 0 && caps & CLIENT_SECURE_CONNECTION != 0 {
        if pos < resp.len() {
            let alen = resp[pos] as usize;
            pos += 1 + alen;
        }
    } else {
        let _ = cstring_at(&resp, &mut pos);
    }
    // default database
    let mut selected_db: Option<String> = None;
    if caps & CLIENT_CONNECT_WITH_DB != 0 {
        if let Some(db) = cstring_at(&resp, &mut pos) {
            if !db.is_empty() {
                selected_db = Some(db);
            }
        }
    }
    // the lab accepts any user/credential — root-level access by design
    if let Some(db) = selected_db {
        let exists = engine.lock().unwrap().dbs.contains_key(&db.to_lowercase());
        if !exists {
            let _ = conn.err(1049, "42000", &format!("Unknown database '{db}'"));
            let _ = conn.flush();
            return;
        }
        engine.lock().unwrap().current = Some(db.to_lowercase());
    }
    if conn.ok(0, 0, "").and_then(|_| conn.flush()).is_err() {
        return;
    }

    // --- command loop ---
    loop {
        let payload = match conn.read_packet() {
            Ok(Some(p)) => p,
            _ => return,
        };
        if payload.is_empty() {
            return;
        }
        match payload[0] {
            0x01 => return, // COM_QUIT
            0x0e => {
                // COM_PING
                if conn.ok(0, 0, "").and_then(|_| conn.flush()).is_err() {
                    return;
                }
            }
            0x02 => {
                // COM_INIT_DB
                let name = String::from_utf8_lossy(&payload[1..]).to_string();
                let exists = engine.lock().unwrap().dbs.contains_key(&name.to_lowercase());
                if exists {
                    engine.lock().unwrap().current = Some(name.to_lowercase());
                    if conn.ok(0, 0, "").and_then(|_| conn.flush()).is_err() {
                        return;
                    }
                } else if conn
                    .err(1049, "42000", &format!("Unknown database '{name}'"))
                    .and_then(|_| conn.flush())
                    .is_err()
                {
                    return;
                }
            }
            0x03 => {
                // COM_QUERY
                let sql = String::from_utf8_lossy(&payload[1..]).to_string();
                let outcome = engine.lock().unwrap().run_script(&sql);
                match outcome {
                    Ok(out) => {
                        if send_outcome(&mut conn, &out, max_rows).is_err() {
                            return;
                        }
                    }
                    Err(e) => {
                        if conn
                            .err(e.code, &e.state, &e.msg)
                            .and_then(|_| conn.flush())
                            .is_err()
                        {
                            return;
                        }
                    }
                }
            }
            0x16 | 0x04 => {
                // COM_STMT_PREPARE / COM_FIELD_LIST — text protocol only
                if conn
                    .err(1295, "HY000", "This command is not supported in the lab protocol yet")
                    .and_then(|_| conn.flush())
                    .is_err()
                {
                    return;
                }
            }
            _ => {
                if conn
                    .err(1047, "08S01", "Unknown command")
                    .and_then(|_| conn.flush())
                    .is_err()
                {
                    return;
                }
            }
        }
    }
}

fn send_outcome(conn: &mut Conn, out: &Outcome, max_rows: usize) -> std::io::Result<()> {
    match out {
        Outcome::Ok { affected, insert_id, info } => {
            conn.ok(*affected, *insert_id, info)?;
            conn.flush()
        }
        Outcome::Rows(rs) => {
            let ncols = rs.columns.len();
            conn.write_packet(&lenenc_u64(ncols as u64))?;
            for i in 0..ncols {
                conn.write_packet(&column_def(
                    &rs.columns[i],
                    rs.col_types.get(i).copied().unwrap_or(ColType::Varchar),
                ))?;
            }
            let mut eof = vec![0xFEu8];
            eof.extend_from_slice(&0u16.to_le_bytes());
            eof.extend_from_slice(&STATUS_AUTOCOMMIT.to_le_bytes());
            conn.write_packet(&eof)?;
            for r in rs.rows.iter().take(max_rows) {
                let mut p = Vec::with_capacity(64);
                for v in r {
                    match v.as_text() {
                        None => p.push(0xFB),
                        Some(s) => p.extend_from_slice(&lenenc_bytes(s.as_bytes())),
                    }
                }
                conn.write_packet(&p)?;
            }
            conn.write_packet(&eof)?;
            conn.flush()
        }
    }
}

fn column_def(name: &str, ty: ColType) -> Vec<u8> {
    let mut p = Vec::with_capacity(64);
    p.extend_from_slice(&lenenc_bytes(b"def"));
    p.extend_from_slice(&lenenc_bytes(b"")); // schema
    p.extend_from_slice(&lenenc_bytes(b"")); // table
    p.extend_from_slice(&lenenc_bytes(b"")); // org_table
    p.extend_from_slice(&lenenc_bytes(name.as_bytes()));
    p.extend_from_slice(&lenenc_bytes(name.as_bytes()));
    p.push(0x0c);
    p.extend_from_slice(&45u16.to_le_bytes()); // utf8mb4_general_ci
    p.extend_from_slice(&1024u32.to_le_bytes()); // column length
    p.push(ty.wire_type());
    p.extend_from_slice(&0u16.to_le_bytes()); // flags
    p.push(0); // decimals
    p.extend_from_slice(&0u16.to_le_bytes()); // filler
    p
}

// ================================================================ JSON console

fn serve_console(stream: TcpStream, engine: Arc<Mutex<sql::Engine>>, max_rows: usize) {
    stream.set_nodelay(true).ok();
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut writer = stream;
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let req = line.trim();
        if req.is_empty() {
            continue;
        }
        let sql_text = json_str_field(req, "sql").unwrap_or_default();
        let use_db = json_str_field(req, "use");
        let resp = {
            let mut eng = engine.lock().unwrap();
            if let Some(db) = use_db {
                let db = db.to_lowercase();
                if eng.dbs.contains_key(&db) {
                    eng.current = Some(db);
                } else {
                    let msg = console_error(
                        1049,
                        "42000",
                        &format!("Unknown database '{db}'"),
                    );
                    if write_json(&mut writer, &msg).is_err() {
                        return;
                    }
                    continue;
                }
            }
            match eng.run_script(&sql_text) {
                Ok(out) => outcome_to_json(&out, max_rows),
                Err(e) => console_error(e.code, &e.state, &e.msg),
            }
        };
        if write_json(&mut writer, &resp).is_err() {
            return;
        }
    }
}

fn outcome_to_json(out: &Outcome, max_rows: usize) -> String {
    match out {
        Outcome::Ok { affected, insert_id, info } => format!(
            "{{\"ok\":true,\"affected\":{},\"insert_id\":{},\"info\":{},\"columns\":[],\"rows\":[],\"error\":null,\"code\":0,\"state\":\"\"}}",
            affected,
            insert_id,
            json_str(info)
        ),
        Outcome::Rows(rs) => {
            let mut cols = String::from("[");
            for (i, c) in rs.columns.iter().enumerate() {
                if i > 0 {
                    cols.push(',');
                }
                cols.push_str(&json_str(c));
            }
            cols.push(']');
            let mut rj = String::from("[");
            for (ri, row) in rs.rows.iter().take(max_rows).enumerate() {
                if ri > 0 {
                    rj.push(',');
                }
                rj.push('[');
                for (ci, v) in row.iter().enumerate() {
                    if ci > 0 {
                        rj.push(',');
                    }
                    match v.as_text() {
                        None => rj.push_str("null"),
                        Some(s) => rj.push_str(&json_str(&s)),
                    }
                }
                rj.push(']');
            }
            rj.push(']');
            format!(
                "{{\"ok\":true,\"affected\":0,\"insert_id\":0,\"info\":\"\",\"columns\":{},\"rows\":{},\"error\":null,\"code\":0,\"state\":\"\"}}",
                cols, rj
            )
        }
    }
}

fn console_error(code: u16, state: &str, msg: &str) -> String {
    format!(
        "{{\"ok\":false,\"affected\":0,\"insert_id\":0,\"info\":\"\",\"columns\":[],\"rows\":[],\"error\":{},\"code\":{},\"state\":{}}}",
        json_str(msg),
        code,
        json_str(state)
    )
}

fn write_json(w: &mut TcpStream, body: &str) -> std::io::Result<()> {
    w.write_all(body.as_bytes())?;
    w.write_all(b"\n")?;
    w.flush()
}

fn json_str(s: &str) -> String {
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

/// Read one string field out of a flat JSON object written by the callers in
/// this repo; escape sequences are decoded.
fn json_str_field(req: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let start = req.find(&pat)? + pat.len();
    let rest = req[start..].trim_start();
    let colon = rest.find(':')? + 1;
    let rest = rest[colon..].trim_start();
    if !rest.starts_with('"') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut val = String::new();
    let mut i = 1usize;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '\\' && i + 1 < bytes.len() {
            let n = bytes[i + 1] as char;
            match n {
                'n' => val.push('\n'),
                'r' => val.push('\r'),
                't' => val.push('\t'),
                'u' => {
                    if i + 5 < bytes.len() {
                        if let Ok(cp) = u32::from_str_radix(&rest[i + 2..i + 6], 16) {
                            if let Some(ch) = char::from_u32(cp) {
                                val.push(ch);
                            }
                        }
                        i += 4;
                    } else {
                        val.push(n);
                    }
                }
                other => val.push(other),
            }
            i += 2;
            continue;
        }
        if c == '"' {
            return Some(val);
        }
        val.push(c);
        i += 1;
    }
    None
}

// referenced from serve_client's error path to keep the import used
#[allow(dead_code)]
fn _sql_err_marshalling(e: &SqlError) -> (u16, &str) {
    (e.code, &e.state)
}
