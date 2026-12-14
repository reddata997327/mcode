//! The chunk envelope.
//!
//! ```text
//! 0    2   magic "RC"
//! 2    1   ver = 1
//! 3    1   flags (b0 compressed, b1 final)
//! 4    8   eng
//! 12   4   src
//! 16   1   table_len
//! 17   n   table
//! ..   2   cursor_len
//! ..   n   cursor
//! ..   8   seq
//! ..   4   rows
//! ..   32  rows_mac
//! ```
//!
//! `rows` is the count of rows in the payload and `rows_mac` is HMAC-SHA256 over bytes
//! `0..len-32`, keyed by the table's stream key. A chunk is never re-serialized: the row payload
//! is carried as bytes because re-encoding rows loses column order and default-encoded nulls.

use bytes::{Buf, BufMut, Bytes, BytesMut};
use ring::hmac;

pub const MAGIC: [u8; 2] = *b"RC";
pub const VERSION: u8 = 1;
pub const MAC_LEN: usize = 32;

/// Shortest possible chunk: magic, ver, flags, eng, src, empty table, empty cursor, seq, rows, mac.
pub const HEADER_MIN: usize = 2 + 1 + 1 + 8 + 4 + 1 + 2 + 8 + 4 + MAC_LEN;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Flags(pub u8);

impl Flags {
    pub const COMPRESSED: u8 = 1 << 0;
    pub const FINAL: u8 = 1 << 1;

    pub fn compressed(self) -> bool {
        self.0 & Self::COMPRESSED != 0
    }

    pub fn final_chunk(self) -> bool {
        self.0 & Self::FINAL != 0
    }

    pub fn with(mut self, bit: u8, on: bool) -> Self {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
        self
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum EnvelopeError {
    #[error("envelope: short buffer ({0} < {HEADER_MIN})")]
    Short(usize),
    #[error("envelope: bad magic")]
    Magic,
    #[error("envelope: version {0}")]
    Version(u8),
    #[error("envelope: table name is not utf-8")]
    TableUtf8,
    #[error("envelope: bad mac")]
    Mac,
    #[error("envelope: cursor/table length runs past the buffer")]
    Overrun,
}

/// One chunk. `rows` is raw table payload, not a decoded row list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Envelope {
    pub eng: u64,
    pub src: u32,
    pub table: String,
    pub cursor: Bytes,
    pub seq: u64,
    pub rows: u32,
    pub flags: Flags,
    pub payload: Bytes,
}

impl Envelope {
    /// Encode with `key` (the table's stream key). The mac covers the header and the payload.
    pub fn encode(&self, key: &[u8]) -> Bytes {
        let mut out = BytesMut::with_capacity(
            17 + self.table.len() + 2 + self.cursor.len() + 12 + self.payload.len() + MAC_LEN,
        );
        out.extend_from_slice(&MAGIC);
        out.put_u8(VERSION);
        out.put_u8(self.flags.0);
        out.put_u64(self.eng);
        out.put_u32(self.src);
        out.put_u8(self.table.len() as u8);
        out.extend_from_slice(self.table.as_bytes());
        out.put_u16(self.cursor.len() as u16);
        out.extend_from_slice(&self.cursor);
        out.put_u64(self.seq);
        out.put_u32(self.rows);
        out.extend_from_slice(&self.payload);

        let tag = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), &out);
        out.extend_from_slice(tag.as_ref());
        out.freeze()
    }

    /// Decode and verify. The key is the table's, so a chunk spliced from another table fails.
    pub fn decode(mut buf: Bytes, key: &[u8]) -> Result<Self, EnvelopeError> {
        if buf.len() < HEADER_MIN {
            return Err(EnvelopeError::Short(buf.len()));
        }
        let mac_at = buf.len() - MAC_LEN;
        if hmac::verify(
            &hmac::Key::new(hmac::HMAC_SHA256, key),
            &buf[..mac_at],
            &buf[mac_at..],
        )
        .is_err()
        {
            return Err(EnvelopeError::Mac);
        }
        // Cut the mac off after verifying; the body is what the fields read from.
        buf.truncate(mac_at);

        if buf[..2] != MAGIC {
            return Err(EnvelopeError::Magic);
        }
        buf.advance(2);
        let ver = buf.get_u8();
        if ver != VERSION {
            return Err(EnvelopeError::Version(ver));
        }
        let flags = Flags(buf.get_u8());
        let eng = buf.get_u64();
        let src = buf.get_u32();
        if buf.remaining() < 1 {
            return Err(EnvelopeError::Overrun);
        }
        let table_len = buf.get_u8() as usize;
        if buf.remaining() < table_len + 2 {
            return Err(EnvelopeError::Overrun);
        }
        let table = core::str::from_utf8(&buf[..table_len])
            .map_err(|_| EnvelopeError::TableUtf8)?
            .to_owned();
        buf.advance(table_len);
        let cursor_len = buf.get_u16() as usize;
        if buf.remaining() < cursor_len + 12 {
            return Err(EnvelopeError::Overrun);
        }
        let cursor = buf.copy_to_bytes(cursor_len);
        let seq = buf.get_u64();
        let rows = buf.get_u32();
        Ok(Self {
            eng,
            src,
            table,
            cursor,
            seq,
            rows,
            flags,
            payload: buf.copy_to_bytes(buf.remaining()),
        })
    }

    /// Structural view for logs: never the payload.
    pub fn summary(&self) -> String {
        format!(
            "RC seq={} rows={} cursor={}B payload={}B{}{}",
            self.seq,
            self.rows,
            self.cursor.len(),
            self.payload.len(),
            if self.flags.compressed() {
                " compressed"
            } else {
                ""
            },
            if self.flags.final_chunk() {
                " final"
            } else {
                ""
            }
        )
    }
}

/// The sending side: numbers chunks, carries the cursor forward, and never re-uses a seq.
#[derive(Debug)]
pub struct Stream {
    eng: u64,
    src: u32,
    table: String,
    key: Vec<u8>,
    seq: u64,
    cursor: Bytes,
}

impl Stream {
    pub fn new(eng: u64, src: u32, table: impl Into<String>, key: impl Into<Vec<u8>>) -> Self {
        Self {
            eng,
            src,
            table: table.into(),
            key: key.into(),
            seq: 0,
            cursor: Bytes::new(),
        }
    }

    pub fn with_seq(mut self, seq: u64) -> Self {
        self.seq = seq;
        self
    }

    pub fn cursor(&self) -> &Bytes {
        &self.cursor
    }

    /// Frame `payload` (already-serialized rows) with the current cursor, then advance.
    pub fn chunk(&mut self, payload: impl Into<Bytes>, rows: u32, final_chunk: bool) -> Bytes {
        let env = Envelope {
            eng: self.eng,
            src: self.src,
            table: self.table.clone(),
            cursor: self.cursor.clone(),
            seq: self.seq,
            rows,
            flags: Flags::default().with(Flags::FINAL, final_chunk),
            payload: payload.into(),
        };
        self.seq += 1;
        env.encode(&self.key)
    }

    /// Client ack: the next `chunk` continues from here.
    pub fn ack(&mut self, cursor: impl Into<Bytes>) {
        self.cursor = cursor.into();
    }
}
