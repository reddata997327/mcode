//! rustllama-gguf writer: emit a valid GGUF v3 file with metadata KV pairs and
//! F32 tensors. Used by the end-to-end test (and is the Rust analogue of
//! `gguf_init_empty` + `gguf_write_to_buf`).
//!
//! Layout written (matches the read side exactly):
//!   "GGUF" | version u32 | n_tensors u64 | n_kv u64 |
//!   for each kv: key-str | type i32 | value bytes |
//!   for each tensor: name-str | n_dims u32 | ne[n_dims] i64 | ty i32 | offset u64 |
//!   padding to alignment |
//!   tensor data bytes (each tensor padded to alignment)

use super::{GgufType, GgmlType, GGUF_DEFAULT_ALIGNMENT, GGUF_MAGIC, GGUF_VERSION};

/// A minimal KV value the writer knows how to serialize.
#[derive(Debug, Clone)]
pub enum WVal {
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Str(String),
    ArrayStr(Vec<String>),
    ArrayF32(Vec<f32>),
    ArrayI32(Vec<i32>),
}

/// A tensor to be written (data + shape + dtype).
#[derive(Debug, Clone)]
pub struct WTensor {
    pub name: String,
    pub ne: Vec<i64>,     // n_dims = ne.len()
    pub ty: GgmlType,
    pub data: Vec<u8>,
}

/// Serialize a complete GGUF file to bytes.
pub fn write_gguf(kvs: &[(String, WVal)], tensors: &[WTensor], alignment: Option<usize>) -> Vec<u8> {
    let align = alignment.unwrap_or(GGUF_DEFAULT_ALIGNMENT);
    let mut w = Writer::new();

    // header
    w.write_bytes(&GGUF_MAGIC);
    w.write_u32(GGUF_VERSION);
    w.write_u64(tensors.len() as u64);
    w.write_u64(kvs.len() as u64);

    // KV pairs
    for (k, v) in kvs {
        w.write_string(k);
        write_val(&mut w, v);
    }

    // compute tensor data offsets (each tensor aligned to `align`)
    let mut offset: u64 = 0;
    let mut tensor_offsets = Vec::with_capacity(tensors.len());
    for t in tensors {
        let padded = ((offset as usize) + align - 1) / align * align;
        offset = padded as u64;
        tensor_offsets.push(offset);
        offset += t.data.len() as u64;
    }

    // tensor infos
    for (t, &off) in tensors.iter().zip(tensor_offsets.iter()) {
        w.write_string(&t.name);
        w.write_u32(t.ne.len() as u32);
        for &n in &t.ne {
            w.write_i64(n);
        }
        w.write_i32(t.ty as i32);
        w.write_u64(off);
    }

    // pad to alignment, then write tensor data
    let header_end = w.len();
    let data_start = (header_end + align - 1) / align * align;
    w.pad_to(data_start);
    for (t, &off) in tensors.iter().zip(tensor_offsets.iter()) {
        // pad each tensor to its aligned offset
        let target = data_start + off as usize;
        w.pad_to(target);
        w.write_bytes(&t.data);
    }

    w.into_bytes()
}

fn write_val(w: &mut Writer, v: &WVal) {
    match v {
        WVal::U32(x) => { w.write_i32(GgufType::Uint32 as i32); w.write_u32(*x); }
        WVal::I32(x) => { w.write_i32(GgufType::Int32 as i32); w.write_i32(*x); }
        WVal::F32(x) => { w.write_i32(GgufType::Float32 as i32); w.write_f32(*x); }
        WVal::Bool(x) => { w.write_i32(GgufType::Bool as i32); w.write_i8(*x as i8); }
        WVal::Str(x) => { w.write_i32(GgufType::String as i32); w.write_string(x); }
        WVal::ArrayStr(xs) => {
            w.write_i32(GgufType::Array as i32);
            w.write_i32(GgufType::String as i32);
            w.write_u64(xs.len() as u64);
            for s in xs { w.write_string(s); }
        }
        WVal::ArrayF32(xs) => {
            w.write_i32(GgufType::Array as i32);
            w.write_i32(GgufType::Float32 as i32);
            w.write_u64(xs.len() as u64);
            for x in xs { w.write_f32(*x); }
        }
        WVal::ArrayI32(xs) => {
            w.write_i32(GgufType::Array as i32);
            w.write_i32(GgufType::Int32 as i32);
            w.write_u64(xs.len() as u64);
            for x in xs { w.write_i32(*x); }
        }
    }
}

struct Writer { buf: Vec<u8> }
impl Writer {
    fn new() -> Self { Self { buf: Vec::new() } }
    fn len(&self) -> usize { self.buf.len() }
    fn into_bytes(self) -> Vec<u8> { self.buf }
    fn write_bytes(&mut self, b: &[u8]) { self.buf.extend_from_slice(b); }
    fn write_u32(&mut self, v: u32) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn write_i32(&mut self, v: i32) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn write_i64(&mut self, v: i64) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn write_u64(&mut self, v: u64) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn write_i8(&mut self, v: i8) { self.buf.push(v as u8); }
    fn write_f32(&mut self, v: f32) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn write_string(&mut self, s: &str) {
        let b = s.as_bytes();
        self.write_u64(b.len() as u64);
        self.buf.extend_from_slice(b);
    }
    fn pad_to(&mut self, target: usize) {
        while self.buf.len() < target {
            self.buf.push(0);
        }
    }
}
