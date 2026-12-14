//! rustllama-gguf: faithful Rust port of `ggml/src/gguf.cpp`.
//!
//! GGUF (GPT-Generated Unified Format) is the binary file format used by ggml.
//! Structure (from ggml/include/gguf.h):
//!
//! 1. File magic "GGUF" (4 bytes)
//! 2. File version (uint32)
//! 3. Number of tensors (int64)
//! 4. Number of KV pairs (int64)
//! 5. For each KV pair: key (string), value type (gguf_type), value bytes
//! 6. For each tensor: name (string), n_dims (uint32), ne[n_dims] (int64 each),
//!    tensor dtype (ggml_type), data offset (uint64)
//! 7. Tensor data blob (aligned to `general.alignment`, default 32)
//!
//! Strings: len (uint64) + UTF-8 bytes (no NUL). Enums stored as int32. Bools as int8.

use std::path::Path;

pub mod writer;
pub use writer::{write_gguf, WVal, WTensor};

/// GGUF magic bytes: b"GGUF".
pub const GGUF_MAGIC: [u8; 4] = *b"GGUF";
/// GGUF format version this crate reads/writes (matches `GGUF_VERSION`).
pub const GGUF_VERSION: u32 = 3;
/// Default alignment of the tensor data blob (matches `GGUF_DEFAULT_ALIGNMENT`).
pub const GGUF_DEFAULT_ALIGNMENT: usize = 32;
/// The KV key that overrides alignment.
pub const GGUF_KEY_GENERAL_ALIGNMENT: &str = "general.alignment";

/// A GGUF value type (matches the `gguf_type` enum, same integer codes).
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgufType {
    Uint8 = 0,
    Int8 = 1,
    Uint16 = 2,
    Int16 = 3,
    Uint32 = 4,
    Int32 = 5,
    Float32 = 6,
    Bool = 7,
    String = 8,
    Array = 9,
    Uint64 = 10,
    Int64 = 11,
    Float64 = 12,
}

impl GgufType {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Uint8),
            1 => Some(Self::Int8),
            2 => Some(Self::Uint16),
            3 => Some(Self::Int16),
            4 => Some(Self::Uint32),
            5 => Some(Self::Int32),
            6 => Some(Self::Float32),
            7 => Some(Self::Bool),
            8 => Some(Self::String),
            9 => Some(Self::Array),
            10 => Some(Self::Uint64),
            11 => Some(Self::Int64),
            12 => Some(Self::Float64),
            _ => None,
        }
    }
}

/// A ggml tensor data type (matches the `ggml_type` enum subset we support).
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgmlType {
    F32 = 0,
    F16 = 1,
    Q4_0 = 2,
    Q4_1 = 3,
    Q5_0 = 6,
    Q5_1 = 7,
    Q8_0 = 8,
    Q8_1 = 9,
    Q2K = 10,
    Q3K = 11,
    Q4K = 12,
    Q5K = 13,
    Q6K = 14,
}

impl GgmlType {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::F32),
            1 => Some(Self::F16),
            2 => Some(Self::Q4_0),
            3 => Some(Self::Q4_1),
            6 => Some(Self::Q5_0),
            7 => Some(Self::Q5_1),
            8 => Some(Self::Q8_0),
            9 => Some(Self::Q8_1),
            10 => Some(Self::Q2K),
            11 => Some(Self::Q3K),
            12 => Some(Self::Q4K),
            13 => Some(Self::Q5K),
            14 => Some(Self::Q6K),
            _ => None,
        }
    }

    /// Block size: number of elements per quantization block (matches `QK_*`).
    pub fn block_size(self) -> usize {
        match self {
            Self::F32 | Self::F16 => 1,
            Self::Q4_0 | Self::Q4_1 | Self::Q5_0 | Self::Q5_1 | Self::Q8_0 | Self::Q8_1 => 32,
            Self::Q2K | Self::Q3K | Self::Q4K | Self::Q5K | Self::Q6K => 256,
        }
    }

    /// Bytes per block for this dtype (matches `ggml_type_size`).
    pub fn type_size(self) -> usize {
        match self {
            Self::F32 => 4,
            Self::F16 => 2,
            Self::Q4_0 => 18, // 2 (f16 d) + 16 (qs)
            Self::Q4_1 => 20, // 2 (d) + 2 (m) + 16 (qs)
            Self::Q5_0 => 22, // 2 (d) + 4 (qh) + 16 (qs)
            Self::Q5_1 => 24, // 2 (d) + 2 (m) + 4 (qh) + 16 (qs)
            Self::Q8_0 => 34, // 2 (d) + 32 (qs)
            Self::Q8_1 => 36, // 2 (d) + 2 (s) + 32 (qs)
            Self::Q2K => 84,  // 2 (d) + 2 (dmin) + 16 (scales) + 64 (qs)
            Self::Q3K => 110, // 2 (d) + 64 (qs) + 32 (hmask) + 12 (scales)
            Self::Q4K => 144, // 2 (d) + 2 (dmin) + 12 (scales) + 128 (qs)
            Self::Q5K => 176, // 2 (d) + 2 (dmin) + 12 (scales) + 128 (qs) + 32 (qh)
            Self::Q6K => 210, // 2 (d) + 16 (scales) + 128 (ql) + 64 (qh)
        }
    }

    /// Bytes per element (type_size / block_size).
    pub fn type_size_per_elem(self) -> usize {
        let bs = self.block_size();
        if bs == 0 {
            return 0;
        }
        (self.type_size() + bs - 1) / bs
    }
}

/// A parsed KV value.
#[derive(Debug, Clone)]
pub enum GgufValue {
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Str(String),
    U64(u64),
    I64(i64),
    F64(f64),
    Array { ty: GgufType, items: Vec<GgufScalar> },
}

/// A single scalar in an array (scalars and strings).
#[derive(Debug, Clone)]
pub enum GgufScalar {
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Str(String),
    U64(u64),
    I64(i64),
    F64(f64),
}

/// Tensor info parsed from the header (before the data blob).
#[derive(Debug, Clone)]
pub struct TensorInfo {
    pub name: String,
    /// Number of dimensions actually stored (1..=4). ne is always length 4.
    pub n_dims: u32,
    /// Element counts per dim, ne[0] is contiguous. ne[d]=1 for d>=n_dims.
    pub ne: [i64; 4],
    pub ty: GgmlType,
    /// Byte offset into the (aligned) tensor data blob.
    pub offset: u64,
}

impl TensorInfo {
    pub fn n_elements(&self) -> usize {
        self.ne.iter().map(|&n| n.max(0) as usize).product()
    }

    /// Byte length of this tensor's data in the blob.
    pub fn nbytes(&self) -> usize {
        let n = self.n_elements();
        let bs = self.ty.block_size();
        let ts = self.ty.type_size();
        if bs == 0 || n == 0 {
            return 0;
        }
        (n / bs) * ts
    }
}

/// A parsed GGUF file: metadata + tensor table + the file's bytes.
pub struct GgufFile {
    pub version: u32,
    pub alignment: usize,
    pub kv: Vec<(String, GgufValue)>,
    pub tensors: Vec<TensorInfo>,
    /// The whole file; tensor data starts at `data_offset`.
    pub data: Vec<u8>,
    pub data_offset: usize,
}

impl GgufFile {
    /// Open and parse a GGUF file (read into memory; no mmap, no dependency).
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let bytes = std::fs::read(path.as_ref()).map_err(|e| format!("open: {e}"))?;
        let (ctx, data_offset) = Self::from_bytes(&bytes, bytes.as_ptr() as usize)?;
        Ok(GgufFile {
            version: ctx.version,
            alignment: ctx.alignment,
            kv: ctx.kv,
            tensors: ctx.tensors,
            data: bytes,
            data_offset,
        })
    }

    /// Parse a GGUF from an in-memory byte buffer. `base` is the address the
    /// buffer lives at (so we can return pointer offsets into the mmap); for a
    /// borrowed slice it's only used for length checks.
    pub fn from_bytes(buf: &[u8], base: usize) -> Result<(ParsedHeader, usize), String> {
        let mut r = Reader { buf, pos: 0 };
        // 1. magic
        let mut magic = [0u8; 4];
        r.read_exact(&mut magic)?;
        if magic != GGUF_MAGIC {
            return Err(format!("bad magic: {:?} (expected GGUF)", magic));
        }
        // 2. version
        let version = r.read_u32()?;
        if version > GGUF_VERSION {
            return Err(format!("unsupported GGUF version {version} (max {GGUF_VERSION})"));
        }
        // 3. n_tensors, 4. n_kv
        let n_tensors = r.read_u64()? as usize;
        let n_kv = r.read_u64()? as usize;

        // 5. KV pairs
        let mut kv = Vec::with_capacity(n_kv);
        for _ in 0..n_kv {
            let key = r.read_string()?;
            let ty = GgufType::from_i32(r.read_i32()?).ok_or("bad gguf_type")?;
            let val = read_value(&mut r, ty)?;
            kv.push((key, val));
        }

        // resolve alignment
        let alignment = kv
            .iter()
            .find(|(k, _)| k == GGUF_KEY_GENERAL_ALIGNMENT)
            .and_then(|(_, v)| match v {
                GgufValue::U32(a) => Some(*a as usize),
                _ => None,
            })
            .unwrap_or(GGUF_DEFAULT_ALIGNMENT);

        // 6. tensor infos
        let mut tensors = Vec::with_capacity(n_tensors);
        for _ in 0..n_tensors {
            let name = r.read_string()?;
            let n_dims = r.read_u32()?;
            if n_dims > 4 {
                return Err(format!("tensor {name}: n_dims={n_dims} > 4"));
            }
            let mut ne = [1i64; 4];
            for d in 0..n_dims as usize {
                ne[d] = r.read_i64()?;
            }
            let ty_i = r.read_i32()?;
            let ty = GgmlType::from_i32(ty_i)
                .ok_or_else(|| format!("tensor {name}: bad ggml_type {ty_i}"))?;
            let offset = r.read_u64()?;
            tensors.push(TensorInfo { name, n_dims, ne, ty, offset });
        }

        // 7. aligned data blob
        let raw_data_offset = r.pos;
        let data_offset = align_up(raw_data_offset, alignment);

        // record where in the buffer the tensor data begins
        let _ = base;
        Ok((
            ParsedHeader { version, alignment, kv, tensors, data_offset },
            data_offset,
        ))
    }

    /// Look up a KV value by key.
    pub fn get(&self, key: &str) -> Option<&GgufValue> {
        self.kv.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Borrow a tensor's raw bytes from the file image.
    pub fn tensor_bytes(&self, t: &TensorInfo) -> &[u8] {
        let start = self.data_offset + t.offset as usize;
        let end = start + t.nbytes();
        &self.data[start..end]
    }
}

/// Intermediate parse result (before the mmap is attached).
pub struct ParsedHeader {
    pub version: u32,
    pub alignment: usize,
    pub kv: Vec<(String, GgufValue)>,
    pub tensors: Vec<TensorInfo>,
    pub data_offset: usize,
}

fn align_up(n: usize, a: usize) -> usize {
    if a == 0 {
        return n;
    }
    (n + a - 1) / a * a
}

fn read_value(r: &mut Reader, ty: GgufType) -> Result<GgufValue, String> {
    Ok(match ty {
        GgufType::Uint8 => GgufValue::U8(r.read_u8()?),
        GgufType::Int8 => GgufValue::I8(r.read_i8()?),
        GgufType::Uint16 => GgufValue::U16(r.read_u16()?),
        GgufType::Int16 => GgufValue::I16(r.read_i16()?),
        GgufType::Uint32 => GgufValue::U32(r.read_u32()?),
        GgufType::Int32 => GgufValue::I32(r.read_i32()?),
        GgufType::Float32 => GgufValue::F32(r.read_f32()?),
        GgufType::Bool => GgufValue::Bool(r.read_i8()? != 0),
        GgufType::String => GgufValue::Str(r.read_string()?),
        GgufType::Uint64 => GgufValue::U64(r.read_u64()?),
        GgufType::Int64 => GgufValue::I64(r.read_i64()?),
        GgufType::Float64 => GgufValue::F64(r.read_f64()?),
        GgufType::Array => {
            let inner = GgufType::from_i32(r.read_i32()?).ok_or("bad array inner type")?;
            let n = r.read_u64()? as usize;
            let mut items = Vec::with_capacity(n);
            for _ in 0..n {
                items.push(read_scalar(r, inner)?);
            }
            GgufValue::Array { ty: inner, items }
        }
    })
}

fn read_scalar(r: &mut Reader, ty: GgufType) -> Result<GgufScalar, String> {
    Ok(match ty {
        GgufType::Uint8 => GgufScalar::U8(r.read_u8()?),
        GgufType::Int8 => GgufScalar::I8(r.read_i8()?),
        GgufType::Uint16 => GgufScalar::U16(r.read_u16()?),
        GgufType::Int16 => GgufScalar::I16(r.read_i16()?),
        GgufType::Uint32 => GgufScalar::U32(r.read_u32()?),
        GgufType::Int32 => GgufScalar::I32(r.read_i32()?),
        GgufType::Float32 => GgufScalar::F32(r.read_f32()?),
        GgufType::Bool => GgufScalar::Bool(r.read_i8()? != 0),
        GgufType::String => GgufScalar::Str(r.read_string()?),
        GgufType::Uint64 => GgufScalar::U64(r.read_u64()?),
        GgufType::Int64 => GgufScalar::I64(r.read_i64()?),
        GgufType::Float64 => GgufScalar::F64(r.read_f64()?),
        GgufType::Array => return Err("nested arrays not supported".into()),
    })
}

// Convenience accessors on GgufValue.
impl GgufValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_i32(&self) -> Option<i32> {
        match self {
            Self::I32(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_u32(&self) -> Option<u32> {
        match self {
            Self::U32(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Self::F32(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_array_of_i32(&self) -> Option<Vec<i32>> {
        match self {
            Self::Array { ty: GgufType::Int32, items } => {
                Some(items.iter().map(|s| match s { GgufScalar::I32(v) => *v, _ => 0 }).collect())
            }
            _ => None,
        }
    }
    pub fn as_array_of_str(&self) -> Option<Vec<String>> {
        match self {
            Self::Array { ty: GgufType::String, items } => {
                Some(items.iter().map(|s| match s { GgufScalar::Str(v) => v.clone(), _ => String::new() }).collect())
            }
            _ => None,
        }
    }
}

/// Little-endian cursor over a byte buffer.
struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn read_exact(&mut self, out: &mut [u8]) -> Result<(), String> {
        if self.pos + out.len() > self.buf.len() {
            return Err(format!("eof: need {} at {} (len {})", out.len(), self.pos, self.buf.len()));
        }
        out.copy_from_slice(&self.buf[self.pos..self.pos + out.len()]);
        self.pos += out.len();
        Ok(())
    }
    fn read_u8(&mut self) -> Result<u8, String> { let mut b = [0u8; 1]; self.read_exact(&mut b)?; Ok(b[0]) }
    fn read_i8(&mut self) -> Result<i8, String> { Ok(self.read_u8()? as i8) }
    fn read_u16(&mut self) -> Result<u16, String> { let mut b = [0u8; 2]; self.read_exact(&mut b)?; Ok(u16::from_le_bytes(b)) }
    fn read_i16(&mut self) -> Result<i16, String> { Ok(self.read_u16()? as i16) }
    fn read_u32(&mut self) -> Result<u32, String> { let mut b = [0u8; 4]; self.read_exact(&mut b)?; Ok(u32::from_le_bytes(b)) }
    fn read_i32(&mut self) -> Result<i32, String> { Ok(self.read_u32()? as i32) }
    fn read_u64(&mut self) -> Result<u64, String> { let mut b = [0u8; 8]; self.read_exact(&mut b)?; Ok(u64::from_le_bytes(b)) }
    fn read_i64(&mut self) -> Result<i64, String> { Ok(self.read_u64()? as i64) }
    fn read_f32(&mut self) -> Result<f32, String> { Ok(f32::from_bits(self.read_u32()?)) }
    fn read_f64(&mut self) -> Result<f64, String> { Ok(f64::from_bits(self.read_u64()?)) }
    fn read_string(&mut self) -> Result<String, String> {
        let n = self.read_u64()? as usize;
        let mut b = vec![0u8; n];
        self.read_exact(&mut b)?;
        String::from_utf8(b).map_err(|e| format!("utf8: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_sizes_match_llama_cpp() {
        // Must match ggml/src/ggml-common.h static_asserts.
        assert_eq!(GgmlType::Q4_0.type_size(), 18);
        assert_eq!(GgmlType::Q4_1.type_size(), 20);
        assert_eq!(GgmlType::Q5_0.type_size(), 22);
        assert_eq!(GgmlType::Q5_1.type_size(), 24);
        assert_eq!(GgmlType::Q8_0.type_size(), 34);
        assert_eq!(GgmlType::Q8_1.type_size(), 36);
        assert_eq!(GgmlType::Q2K.type_size(), 84);
        assert_eq!(GgmlType::Q3K.type_size(), 110);
        assert_eq!(GgmlType::Q4K.type_size(), 144);
        assert_eq!(GgmlType::Q5K.type_size(), 176);
        assert_eq!(GgmlType::Q6K.type_size(), 210);
        // block sizes
        assert_eq!(GgmlType::Q4_0.block_size(), 32);
        assert_eq!(GgmlType::Q6K.block_size(), 256);
    }
}
