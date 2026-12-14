//! Wire-level reading and rewriting: varints, protobuf-shaped messages, and the
//! `u16 op + u16 len` framing that shows up when the protocol is neither.
//!
//! Everything here is offsets, not files: a `RawField` knows where it sits in the original bytes
//! so `forge` can mutate in place and only rebuild ancestors whose length prefix changed.

use core::ops::Range;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Wire {
    Varint,
    Fixed64,
    Len,
    Fixed32,
    /// Start-group / end-group: legal on the wire, never produced by a game.
    Group,
}

impl Wire {
    pub fn from_tag(tag: u64) -> Option<Self> {
        match tag & 7 {
            0 => Some(Self::Varint),
            1 => Some(Self::Fixed64),
            2 => Some(Self::Len),
            3 => Some(Self::Group),
            4 => Some(Self::Group),
            5 => Some(Self::Fixed32),
            _ => None,
        }
    }
}

/// A parsed field: the whole span (tag + value) and the value alone.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawField {
    pub id: u32,
    pub wire: Wire,
    /// Tag byte(s) and value, contiguous.
    pub span: Range<usize>,
    /// Value only (`span` minus the tag).
    pub value: Range<usize>,
    /// Present for `Wire::Varint`.
    pub varint: Option<u64>,
    /// Present for a `Wire::Len` that parsed cleanly as a message of its own.
    pub children: Option<Vec<RawField>>,
}

impl RawField {
    pub fn len(&self) -> usize {
        self.span.len()
    }

    pub fn is_empty(&self) -> bool {
        self.span.is_empty()
    }
}

/// Read a base-128 varint; `at` advances past it.
pub fn read_varint(buf: &[u8], at: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    let mut shift = 0u32;
    loop {
        let b = *buf.get(*at)?;
        *at += 1;
        if shift >= 64 {
            return None;
        }
        v |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Some(v);
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
}

pub fn write_varint(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            return;
        }
    }
}

pub fn varint_len(v: u64) -> usize {
    let mut n = 1;
    let mut v = v;
    while v >= 0x80 {
        v >>= 7;
        n += 1;
    }
    n
}

/// Parse a message that must consume `buf` exactly. `None` means "not this format".
pub fn parse(buf: &[u8]) -> Option<Vec<RawField>> {
    let mut at = 0;
    let fields = parse_level(buf, &mut at, 0)?;
    if at == buf.len() { Some(fields) } else { None }
}

fn parse_level(buf: &[u8], at: &mut usize, depth: u8) -> Option<Vec<RawField>> {
    let mut out = Vec::new();
    while *at < buf.len() {
        let start = *at;
        let tag = read_varint(buf, at)?;
        let id = u32::try_from(tag >> 3).ok()?;
        // Field 0 is illegal in protobuf and in every game protocol that borrowed the shape.
        if id == 0 {
            return None;
        }
        let wire = Wire::from_tag(tag)?;
        let tag_end = *at;
        // `value` starts after the tag and, for `Len`, after the length prefix: the prefix is
        // framing, not payload, and `forge` writes at the payload offset.
        let (end, varint, children, value_start) = match wire {
            Wire::Varint => {
                let v = read_varint(buf, at)?;
                (*at, Some(v), None, tag_end)
            }
            Wire::Fixed64 => {
                *at = at.checked_add(8).filter(|e| *e <= buf.len())?;
                (*at, None, None, tag_end)
            }
            Wire::Fixed32 => {
                *at = at.checked_add(4).filter(|e| *e <= buf.len())?;
                (*at, None, None, tag_end)
            }
            Wire::Group => return None,
            Wire::Len => {
                let len = usize::try_from(read_varint(buf, at)?).ok()?;
                let start = *at;
                let end = start.checked_add(len)?;
                if end > buf.len() {
                    return None;
                }
                let inner = &buf[start..end];
                let children = if depth < 4 {
                    parse_quiet(inner, depth + 1)
                } else {
                    None
                };
                *at = end;
                (end, None, children, start)
            }
        };
        out.push(RawField {
            id,
            wire,
            span: start..end,
            value: value_start..end,
            varint,
            children,
        });
        if out.len() > 4096 {
            return None;
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

/// A len-delimited body counts as a submessage only when it parses and is not better read as
/// json or arbitrary bytes: callers treat `children: None` as opaque.
fn parse_quiet(buf: &[u8], depth: u8) -> Option<Vec<RawField>> {
    if buf.is_empty() || buf.len() < 2 {
        return None;
    }
    // Reject bodies that are printable text: they are a string field, not a message.
    let printable = buf.iter().filter(|b| (0x20..0x7f).contains(*b)).count();
    if printable * 100 > buf.len() * 95 {
        return None;
    }
    let mut at = 0;
    let fields = parse_level(buf, &mut at, depth)?;
    if at == buf.len() { Some(fields) } else { None }
}

/// Every `(op, len)` frame in a `u16 op + u16 len` stream, when the framing is stable.
pub fn custom_frames(buf: &[u8]) -> Option<Vec<(u16, Range<usize>)>> {
    let mut at = 0;
    let mut out = Vec::new();
    while at + 4 <= buf.len() {
        let op = u16::from_be_bytes([buf[at], buf[at + 1]]);
        let len = u16::from_be_bytes([buf[at + 2], buf[at + 3]]) as usize;
        let body = at + 4;
        if body + len > buf.len() {
            return None;
        }
        out.push((op, body..body + len));
        at = body + len;
    }
    if at == buf.len() && !out.is_empty() {
        Some(out)
    } else {
        None
    }
}

/// Flatbuffers: root offset into the buffer, then a vtable whose length points back into range.
pub fn flatbuffers_root(buf: &[u8]) -> Option<usize> {
    if buf.len() < 8 {
        return None;
    }
    let root = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if root + 4 > buf.len() {
        return None;
    }
    let soffset = i16::from_le_bytes([buf[root], buf[root + 1]]) as i64;
    let vtable = (root as i64 - soffset) as usize;
    if vtable + 4 > buf.len() {
        return None;
    }
    let vt_len = u16::from_le_bytes([buf[vtable], buf[vtable + 1]]) as usize;
    if !(4..=512).contains(&vt_len) || vtable + vt_len > buf.len() {
        return None;
    }
    Some(root)
}

/// One edit: the path to a field (`[]` is top level) and its new varint value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edit {
    pub path: Vec<u32>,
    pub value: u64,
}

/// Rewrite a message with `edits`, re-encoding only the touched fields and every length prefix
/// above them. Untouched bytes are copied verbatim, which is what keeps padding and field order.
pub fn rebuild(buf: &[u8], edits: &[Edit]) -> Option<Vec<u8>> {
    let fields = parse(buf)?;
    let mut path = Vec::new();
    let out = write_level(buf, &fields, edits, &mut path)?;
    Some(out)
}

fn write_level(
    buf: &[u8],
    fields: &[RawField],
    edits: &[Edit],
    path: &mut Vec<u32>,
) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(buf.len());
    for f in fields {
        path.push(f.id);
        let edit = edits
            .iter()
            .find(|e| e.path.as_slice() == path.as_slice())
            .map(|e| e.value);

        let mut replacement: Option<Vec<u8>> = None;
        if let Some(new) = edit {
            if f.wire != Wire::Varint {
                return None;
            }
            let mut v = Vec::with_capacity(10);
            write_varint(&mut v, new);
            replacement = Some(v);
        } else if f.wire == Wire::Len
            && let Some(children) = &f.children
        {
            let inner = write_level(&buf[f.value.clone()], children, edits, path)?;
            if inner != buf[f.value.clone()] {
                replacement = Some(inner);
            }
        }
        path.pop();

        match replacement {
            // Untouched field: tag and value copied verbatim, so ordering, padding and
            // default-encoded values survive the rebuild.
            None => out.extend_from_slice(&buf[f.span.clone()]),
            Some(value) if f.wire == Wire::Len => {
                let mut tag = Vec::with_capacity(5);
                write_varint(&mut tag, u64::from(f.id) << 3 | 2);
                out.extend_from_slice(&tag);
                write_varint(&mut out, value.len() as u64);
                out.extend_from_slice(&value);
            }
            Some(value) => {
                // Varint: the tag bytes are unchanged, only the value is re-encoded.
                out.extend_from_slice(&buf[f.span.start..f.value.start]);
                out.extend_from_slice(&value);
            }
        }
    }
    Some(out)
}
