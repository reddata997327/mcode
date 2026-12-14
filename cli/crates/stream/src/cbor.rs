//! The cbor subset a resume token needs: one map of unsigned keys to `u64`, `bstr` or `tstr`.
//!
//! A full cbor crate is not worth it for eight fields, and hand-rolling the subset keeps the
//! token payload's byte length stable across Rust versions — which matters because the token is
//! compared byte-for-byte by the watermark check.

/// Append a cbor head: major type + argument, shortest form.
pub fn head(buf: &mut Vec<u8>, major: u8, arg: u64) {
    let m = major << 5;
    if arg < 24 {
        buf.push(m | arg as u8);
    } else if arg <= u8::MAX as u64 {
        buf.push(m | 24);
        buf.push(arg as u8);
    } else if arg <= u16::MAX as u64 {
        buf.push(m | 25);
        buf.extend_from_slice(&(arg as u16).to_be_bytes());
    } else if arg <= u32::MAX as u64 {
        buf.push(m | 26);
        buf.extend_from_slice(&(arg as u32).to_be_bytes());
    } else {
        buf.push(m | 27);
        buf.extend_from_slice(&arg.to_be_bytes());
    }
}

pub fn put_uint(buf: &mut Vec<u8>, v: u64) {
    head(buf, 0, v);
}

pub fn put_bstr(buf: &mut Vec<u8>, v: &[u8]) {
    head(buf, 2, v.len() as u64);
    buf.extend_from_slice(v);
}

pub fn put_tstr(buf: &mut Vec<u8>, v: &str) {
    head(buf, 3, v.len() as u64);
    buf.extend_from_slice(v.as_bytes());
}

pub fn put_map(buf: &mut Vec<u8>, pairs: u64) {
    head(buf, 5, pairs);
}

/// A reader that never trusts a length.
pub struct Reader<'a> {
    buf: &'a [u8],
    at: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum CborError {
    #[error("cbor: truncated at {0}")]
    Truncated(usize),
    #[error("cbor: item at {0} is not a map")]
    NotAMap(usize),
    #[error("cbor: key at {0} is not an unsigned int")]
    NotAKey(usize),
    #[error("cbor: value at {0} is not the type the field needs")]
    WrongKind(usize),
    #[error("cbor: trailing bytes")]
    Trailing,
}

type R<T> = Result<T, CborError>;

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, at: 0 }
    }

    pub fn at(&self) -> usize {
        self.at
    }

    fn byte(&mut self) -> R<u8> {
        let b = *self.buf.get(self.at).ok_or(CborError::Truncated(self.at))?;
        self.at += 1;
        Ok(b)
    }

    fn take(&mut self, n: usize) -> R<&'a [u8]> {
        let end = self
            .at
            .checked_add(n)
            .ok_or(CborError::Truncated(self.at))?;
        let s = self
            .buf
            .get(self.at..end)
            .ok_or(CborError::Truncated(self.at))?;
        self.at = end;
        Ok(s)
    }

    /// `(major, argument)` and, for major 7, the raw byte.
    fn head(&mut self) -> R<(u8, u64)> {
        let b = self.byte()?;
        let major = b >> 5;
        let add = b & 0x1f;
        let arg = match add {
            0..=23 => add as u64,
            24 => self.byte()? as u64,
            25 => u16::from_be_bytes([self.byte()?, self.byte()?]) as u64,
            26 => {
                u32::from_be_bytes([self.byte()?, self.byte()?, self.byte()?, self.byte()?]) as u64
            }
            27 => u64::from_be_bytes([
                self.byte()?,
                self.byte()?,
                self.byte()?,
                self.byte()?,
                self.byte()?,
                self.byte()?,
                self.byte()?,
                self.byte()?,
            ]),
            // 28..=30 are reserved, 31 is indefinite length: this subset has neither.
            _ => return Err(CborError::WrongKind(self.at - 1)),
        };
        Ok((major, arg))
    }

    pub fn uint(&mut self) -> R<u64> {
        let at = self.at;
        let (major, arg) = self.head()?;
        if major != 0 {
            return Err(CborError::WrongKind(at));
        }
        Ok(arg)
    }

    pub fn bstr(&mut self) -> R<&'a [u8]> {
        let at = self.at;
        let (major, arg) = self.head()?;
        if major != 2 {
            return Err(CborError::WrongKind(at));
        }
        let len = usize::try_from(arg).map_err(|_| CborError::WrongKind(at))?;
        self.take(len)
    }

    pub fn tstr(&mut self) -> R<&'a str> {
        let at = self.at;
        let (major, arg) = self.head()?;
        if major != 3 {
            return Err(CborError::WrongKind(at));
        }
        let len = usize::try_from(arg).map_err(|_| CborError::WrongKind(at))?;
        core::str::from_utf8(self.take(len)?).map_err(|_| CborError::WrongKind(at))
    }

    pub fn map_len(&mut self) -> R<u64> {
        let at = self.at;
        let (major, arg) = self.head()?;
        if major != 5 {
            return Err(CborError::NotAMap(at));
        }
        Ok(arg)
    }

    /// Skip one value of any type in the subset (used for fields a newer version adds).
    pub fn skip(&mut self) -> R<()> {
        let at = self.at;
        let (major, arg) = self.head()?;
        match major {
            0 | 1 | 7 => Ok(()),
            2 | 3 => {
                let len = usize::try_from(arg).map_err(|_| CborError::WrongKind(at))?;
                self.take(len).map(|_| ())
            }
            4 => {
                for _ in 0..arg {
                    self.skip()?;
                }
                Ok(())
            }
            5 => {
                for _ in 0..arg {
                    self.skip()?;
                    self.skip()?;
                }
                Ok(())
            }
            _ => Err(CborError::WrongKind(at)),
        }
    }

    pub fn finish(self) -> R<()> {
        if self.at == self.buf.len() {
            Ok(())
        } else {
            Err(CborError::Trailing)
        }
    }
}
