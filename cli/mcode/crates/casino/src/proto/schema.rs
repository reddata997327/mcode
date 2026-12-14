//! Field statistics, type refinement, labelling and the settle detector.
//!
//! The schema is built from observed traffic only. A field is named positionally (`f1..fn`) until
//! labels arrive from a UI string or from the shape of the deltas, and a settle is a change to a
//! field that had been stable, inside the window where a `c2s` carried the same round id.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use super::wire;
use crate::frame::{ConnId, Dir, Frame, Opcode};

/// A settle is "within 500ms of a c2s carrying the same round id".
pub const SETTLE_WINDOW_MS: u64 = 500;
/// Why 10: a field that flips every frame is animation, not money.
pub const STABLE_FRAMES: u32 = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldType {
    Unknown,
    Constant,
    Counter,
    Uint64,
    Card,
    Jwt,
    Tag,
    Nonce,
}

impl FieldType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "?",
            Self::Constant => "const",
            Self::Counter => "counter",
            Self::Uint64 => "uint64",
            Self::Card => "card",
            Self::Jwt => "jwt",
            Self::Tag => "tag",
            Self::Nonce => "nonce",
        }
    }
}

/// One field's value in one frame, as it sat on the wire.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Val {
    pub off: usize,
    pub len: usize,
    pub raw: Vec<u8>,
    pub varint: Option<u64>,
    pub name: Option<String>,
}

/// Field id -> value. Ids come from the protobuf tag, or from a stable hash of the json key.
pub type FieldMap = BTreeMap<u32, Val>;

#[derive(Clone, Debug)]
pub struct FieldStat {
    pub id: u32,
    pub dir: Dir,
    pub off: usize,
    pub len: usize,
    pub seen: u64,
    pub min: u64,
    pub max: u64,
    pub distinct: usize,
    pub ty: FieldType,
    pub name: Option<String>,
    pub conf: f64,
    values: HashSet<Vec<u8>>,
    last: Option<u64>,
    monotonic: bool,
}

impl FieldStat {
    fn new(id: u32, dir: Dir) -> Self {
        Self {
            id,
            dir,
            off: 0,
            len: 0,
            seen: 0,
            min: u64::MAX,
            max: 0,
            distinct: 0,
            ty: FieldType::Unknown,
            name: None,
            conf: 0.0,
            values: HashSet::new(),
            last: None,
            monotonic: true,
        }
    }

    fn observe(&mut self, v: &Val) {
        self.seen += 1;
        self.off = v.off;
        self.len = v.len;
        if let Some(n) = v.varint {
            self.min = self.min.min(n);
            self.max = self.max.max(n);
            if self.last.is_some_and(|prev| n < prev) {
                self.monotonic = false;
            }
            self.last = Some(n);
        } else {
            self.monotonic = false;
        }
        if self.values.len() < 64 && !self.values.contains(&v.raw) {
            self.values.insert(v.raw.clone());
        }
        self.distinct = self.values.len();
        if self.name.is_none() {
            self.name = v.name.clone();
        }
        self.ty = refine(self);
    }

    /// `f1..fn` until a label lands.
    pub fn positional(&self) -> String {
        self.name.clone().unwrap_or_else(|| format!("f{}", self.id))
    }
}

/// The type ladder from the spec, cheapest evidence first.
fn refine(s: &FieldStat) -> FieldType {
    if s.values
        .iter()
        .any(|v| v.starts_with(b"eyJ") && v.iter().filter(|b| **b == b'.').count() == 2)
    {
        return FieldType::Jwt;
    }
    if s.distinct == 1 && s.seen >= 2 {
        let Some(v) = s.values.iter().next() else {
            return FieldType::Unknown;
        };
        if v.len() == 32 {
            return FieldType::Tag;
        }
        if v.len() == 16 && entropy(v) > 3.5 {
            return FieldType::Nonce;
        }
        return FieldType::Constant;
    }
    if let Some(n) = s.last {
        if s.min != u64::MAX && s.min < (1u64 << 32) && s.max >= (1u64 << 32) {
            return FieldType::Uint64;
        }
        let digits = n.to_string();
        if (12..=19).contains(&digits.len()) && luhn(&digits) {
            return FieldType::Card;
        }
    }
    if s.seen >= 3 && s.distinct > 1 && s.monotonic && s.last.is_some() {
        return FieldType::Counter;
    }
    FieldType::Unknown
}

pub fn entropy(v: &[u8]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut counts = [0u32; 256];
    for b in v {
        counts[*b as usize] += 1;
    }
    let n = v.len() as f64;
    -counts
        .iter()
        .filter(|c| **c > 0)
        .map(|c| {
            let p = f64::from(*c) / n;
            p * p.log2()
        })
        .sum::<f64>()
}

/// Luhn over the decimal rendering, the check the spec runs on 12–19 digit fields.
pub fn luhn(digits: &str) -> bool {
    if digits.len() < 12 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let mut sum = 0u32;
    let mut double = false;
    for b in digits.bytes().rev() {
        let mut d = u32::from(b - b'0');
        if double {
            d *= 2;
            if d > 9 {
                d -= 9;
            }
        }
        sum += d;
        double = !double;
    }
    sum.is_multiple_of(10)
}

#[derive(Clone, Debug, Default)]
pub struct Labels {
    pub round: Option<u32>,
    pub balance: Option<u32>,
    names: HashMap<u32, String>,
    votes: HashMap<u32, u32>,
}

impl Labels {
    pub fn name(&self, id: u32) -> Option<&str> {
        self.names.get(&id).map(String::as_str)
    }

    pub fn set(&mut self, id: u32, name: &str) {
        self.names.insert(id, name.to_owned());
    }
}

/// A change inside the settle window: the frame, the field, and the money.
#[derive(Clone, Debug, PartialEq)]
pub struct Settle {
    pub conn: ConnId,
    pub ts: u64,
    pub field: u32,
    pub round: Option<Vec<u8>>,
    pub old: u64,
    pub new: u64,
    pub single_field: bool,
    pub conf: f64,
}

impl Settle {
    pub fn delta(&self) -> i64 {
        self.new as i64 - self.old as i64
    }
}

#[derive(Debug, Default)]
struct Conn {
    last: Option<(u64, FieldMap)>,
    stable: HashMap<u32, u32>,
    c2s: VecDeque<(u64, FieldMap)>,
}

/// What one frame did to the schema.
#[derive(Clone, Debug, Default)]
pub struct Observed {
    pub changed: Vec<u32>,
    pub settle: Option<Settle>,
}

#[derive(Debug, Default)]
pub struct Schema {
    pub fields: HashMap<(Dir, u32), FieldStat>,
    pub labels: Labels,
    conns: HashMap<ConnId, Conn>,
    pub settles: Vec<Settle>,
}

impl Schema {
    pub fn stat(&self, dir: Dir, id: u32) -> Option<&FieldStat> {
        self.fields.get(&(dir, id))
    }

    /// Fields in `dir`, positional order, for a report.
    pub fn table(&self, dir: Dir) -> Vec<&FieldStat> {
        let mut v: Vec<&FieldStat> = self
            .fields
            .iter()
            .filter(|((d, _), _)| *d == dir)
            .map(|(_, s)| s)
            .collect();
        v.sort_by_key(|s| s.id);
        v
    }

    pub fn observe(&mut self, f: &Frame) -> Observed {
        if !f.opcode.is_data() {
            return Observed::default();
        }
        let map = fields_of(f);
        let mut out = Observed::default();

        for (id, v) in &map {
            let stat = self
                .fields
                .entry((f.dir, *id))
                .or_insert_with(|| FieldStat::new(*id, f.dir));
            stat.observe(v);
            if stat.conf == 0.0 {
                stat.conf = 0.4;
            }
        }

        if f.dir == Dir::C2s {
            let conn = self.conns.entry(f.conn).or_default();
            conn.c2s.push_back((f.ts, map));
            while conn.c2s.len() > 8 {
                conn.c2s.pop_front();
            }
            return out;
        }

        // Round-id votes: equal bytes in a c2s and this s2c inside the window.
        let recent: Vec<(u64, FieldMap)> = self
            .conns
            .get(&f.conn)
            .map(|c| c.c2s.iter().cloned().collect())
            .unwrap_or_default();
        let mut voted: Vec<u32> = Vec::new();
        for (ts, c) in &recent {
            if f.ts.saturating_sub(*ts) > SETTLE_WINDOW_MS {
                continue;
            }
            for (id, v) in &map {
                if v.len >= 4 && c.get(id).is_some_and(|o| o.raw == v.raw) {
                    voted.push(*id);
                }
            }
        }
        for id in voted {
            *self.labels.votes.entry(id).or_default() += 1;
        }
        if self.labels.round.is_none()
            && let Some((id, _)) = self.labels.votes.iter().max_by_key(|(_, n)| **n)
            && self.labels.votes[id] >= 2
        {
            let id = *id;
            self.labels.round = Some(id);
            self.labels.set(id, "round_id");
        }

        let conn = self.conns.entry(f.conn).or_default();
        let Some((_, prev)) = conn.last.clone() else {
            conn.last = Some((f.ts, map));
            for id in conn
                .last
                .as_ref()
                .map(|(_, m)| m.keys().copied().collect::<Vec<_>>())
                .unwrap_or_default()
            {
                conn.stable.insert(id, 0);
            }
            return out;
        };

        // `stable` is the count of frames *before* this one that held the same value, so it is
        // read before the counter is reset for a change.
        let mut changed: Vec<(u32, Option<u64>, Option<u64>, u32)> = Vec::new();
        for (id, v) in &map {
            let before = prev.get(id);
            if before.is_some_and(|b| b.raw == v.raw) {
                let n = conn.stable.entry(*id).or_insert(0);
                *n = n.saturating_add(1);
            } else {
                let prior = conn.stable.insert(*id, 0).unwrap_or(0);
                out.changed.push(*id);
                changed.push((*id, before.and_then(|b| b.varint), v.varint, prior));
            }
        }
        conn.last = Some((f.ts, map));

        // A settle: a changed numeric field that had been stable, next to a round id.
        let total = out.changed.len();
        let candidate = changed
            .iter()
            .find(|(_, old, new, prior)| {
                old.is_some() && new.is_some() && old != new && *prior >= STABLE_FRAMES
            })
            .copied();
        let round = self.labels.round.and_then(|rid| {
            recent
                .iter()
                .rev()
                .find(|(ts, _)| f.ts.saturating_sub(*ts) <= SETTLE_WINDOW_MS)
                .and_then(|(_, m)| m.get(&rid))
                .map(|v| v.raw.clone())
        });

        if let Some((id, Some(old), Some(new), _)) = candidate {
            let single = total == 1;
            let conf = 0.4 + 0.3 + if single { 0.3 } else { 0.15 };
            let settle = Settle {
                conn: f.conn,
                ts: f.ts,
                field: id,
                round,
                old,
                new,
                single_field: single,
                conf,
            };
            self.labels.balance = Some(id);
            self.labels.set(id, "balance");
            self.settles.push(settle.clone());
            out.settle = Some(settle);
        }
        out
    }
}

/// Turn a frame into fields. Binary goes through the tag parser; text goes through json, with
/// ids hashed from the flattened key path so the id is stable across frames.
pub fn fields_of(f: &Frame) -> FieldMap {
    match f.opcode {
        Opcode::Binary => binary_fields(&f.payload),
        Opcode::Text => text_fields(&f.payload),
        _ => FieldMap::new(),
    }
}

pub fn binary_fields(buf: &[u8]) -> FieldMap {
    let mut out = FieldMap::new();
    let Some(fields) = wire::parse(buf) else {
        return out;
    };
    for f in fields {
        out.insert(
            f.id,
            Val {
                off: f.value.start,
                len: f.value.len(),
                raw: buf[f.value.clone()].to_vec(),
                varint: f.varint,
                name: None,
            },
        );
        if let Some(children) = f.children {
            for c in children {
                // Nested fields get an id that cannot collide with a top-level one.
                out.entry(1_000_000 + c.id).or_insert_with(|| Val {
                    off: c.value.start,
                    len: c.value.len(),
                    raw: buf[c.value.clone()].to_vec(),
                    varint: c.varint,
                    name: None,
                });
            }
        }
    }
    out
}

pub fn text_fields(buf: &[u8]) -> FieldMap {
    let mut out = FieldMap::new();
    let Ok(text) = core::str::from_utf8(buf) else {
        return out;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return out;
    };
    let mut flat = Vec::new();
    flatten(&v, "", &mut flat);
    for (key, val) in flat {
        let id = fnv1a(key.as_bytes()) & 0x7fff_ffff;
        let raw = match val {
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Bool(b) => b.to_string(),
            serde_json::Value::Null => "null".into(),
            _ => continue,
        };
        let varint = if val.is_number() {
            raw.parse::<i64>()
                .ok()
                .filter(|n| *n >= 0)
                .map(|n| n as u64)
        } else {
            None
        };
        out.entry(id).or_insert_with(|| Val {
            off: 0,
            len: raw.len(),
            raw: raw.into_bytes(),
            varint,
            name: Some(key),
        });
    }
    out
}

fn flatten<'a>(
    v: &'a serde_json::Value,
    prefix: &str,
    out: &mut Vec<(String, &'a serde_json::Value)>,
) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, v) in m {
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                flatten(v, &key, out);
            }
        }
        other => out.push((prefix.to_owned(), other)),
    }
}

pub fn fnv1a(bytes: &[u8]) -> u32 {
    let mut h = 0x811c_9dc5u32;
    for b in bytes {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}
