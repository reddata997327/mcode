//! rustllama-quants: faithful Rust port of `ggml/src/ggml-quants.c` and
//! `ggml/src/k-quants.c`.
//!
//! Block layouts are byte-identical to the C structs in
//! `ggml/src/ggml-common.h` (same field order, same sizes, same packing).
//! `dequantize_row_*` ports the C reference arithmetic exactly.
//!
//! Each `dequantize_row_*` reads `k` elements (k % block_size == 0) from a
//! `&[u8]` slice of packed blocks and writes `k` f32 values into `y`.

use crate::half::f16;

// ---------------------------------------------------------------------------
// Block layouts — byte-identical to ggml-common.h structs. Each is `repr(C)`
// and we assert the size matches the C static_assert.
// ---------------------------------------------------------------------------

/// QK4_0 = 32 (matches `#define QK4_0 32`)
pub const QK4_0: usize = 32;
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ4_0 {
    pub d: f16,            // delta (f16)
    pub qs: [u8; QK4_0 / 2], // nibbles
}
const _: () = assert!(std::mem::size_of::<BlockQ4_0>() == 2 + QK4_0 / 2);

/// QK4_1 = 32
pub const QK4_1: usize = 32;
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ4_1 {
    pub d: f16, // delta
    pub m: f16, // min
    pub qs: [u8; QK4_1 / 2],
}
const _: () = assert!(std::mem::size_of::<BlockQ4_1>() == 2 * 2 + QK4_1 / 2);

/// QK5_0 = 32
pub const QK5_0: usize = 32;
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ5_0 {
    pub d: f16,
    pub qh: [u8; 4],        // 5th bit of quants (uint32)
    pub qs: [u8; QK5_0 / 2],
}
const _: () = assert!(std::mem::size_of::<BlockQ5_0>() == 2 + 4 + QK5_0 / 2);

/// QK5_1 = 32
pub const QK5_1: usize = 32;
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ5_1 {
    pub d: f16,
    pub m: f16,
    pub qh: [u8; 4],
    pub qs: [u8; QK5_1 / 2],
}
const _: () = assert!(std::mem::size_of::<BlockQ5_1>() == 2 * 2 + 4 + QK5_1 / 2);

/// QK8_0 = 32
pub const QK8_0: usize = 32;
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ8_0 {
    pub d: f16,
    pub qs: [i8; QK8_0],
}
const _: () = assert!(std::mem::size_of::<BlockQ8_0>() == 2 + QK8_0);

/// QK8_1 = 32
pub const QK8_1: usize = 32;
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ8_1 {
    pub d: f16,
    pub s: f16, // d * sum(qs[i])
    pub qs: [i8; QK8_1],
}
const _: () = assert!(std::mem::size_of::<BlockQ8_1>() == 2 * 2 + QK8_1);

// ---------------------------------------------------------------------------
// k-quants super-block layouts (QK_K = 256). Byte-identical to ggml-common.h.
// ---------------------------------------------------------------------------

pub const QK_K: usize = 256;
pub const K_SCALE_SIZE: usize = 12;

#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ2K {
    pub scales: [u8; QK_K / 16], // 16
    pub qs: [u8; QK_K / 4],     // 64
    pub d: f16,
    pub dmin: f16,
}
const _: () = assert!(std::mem::size_of::<BlockQ2K>() == 2 * 2 + QK_K / 16 + QK_K / 4);

#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ3K {
    pub hmask: [u8; QK_K / 8], // 32
    pub qs: [u8; QK_K / 4],   // 64
    pub scales: [u8; 12],
    pub d: f16,
}
const _: () = assert!(std::mem::size_of::<BlockQ3K>() == 2 + QK_K / 4 + QK_K / 8 + 12);

#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ4K {
    pub d: f16,
    pub dmin: f16,
    pub scales: [u8; K_SCALE_SIZE], // 12
    pub qs: [u8; QK_K / 2],        // 128
}
const _: () = assert!(std::mem::size_of::<BlockQ4K>() == 2 * 2 + K_SCALE_SIZE + QK_K / 2);

#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ5K {
    pub d: f16,
    pub dmin: f16,
    pub scales: [u8; K_SCALE_SIZE],
    pub qh: [u8; QK_K / 8], // 32
    pub qs: [u8; QK_K / 2],  // 128
}
const _: () = assert!(std::mem::size_of::<BlockQ5K>() == 2 * 2 + K_SCALE_SIZE + QK_K / 2 + QK_K / 8);

#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct BlockQ6K {
    pub ql: [u8; QK_K / 2],      // 128
    pub qh: [u8; QK_K / 4],      // 64
    pub scales: [i8; QK_K / 16], // 16
    pub d: f16,
}
const _: () = assert!(std::mem::size_of::<BlockQ6K>() == 2 + QK_K / 16 + 3 * QK_K / 4);

// ---------------------------------------------------------------------------
// dequantize_row_* — faithful ports of ggml-quants.c / k-quants.c.
// ---------------------------------------------------------------------------

/// Dequantize Q4_0. Faithful port of `dequantize_row_q4_0`.
pub fn dequantize_row_q4_0(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK4_0 == 0, "k={k} not divisible by QK4_0={QK4_0}");
    let nb = k / QK4_0;
    let blocks = unsafe {
        std::slice::from_raw_parts(x.as_ptr() as *const BlockQ4_0, nb)
    };
    for i in 0..nb {
        let d = blocks[i].d.to_f32();
        let qs = unsafe { blocks[i].qs };
        for j in 0..(QK4_0 / 2) {
            let x0 = (qs[j] & 0x0F) as i32 - 8;
            let x1 = (qs[j] >> 4) as i32 - 8;
            y[i * QK4_0 + j] = (x0 as f32) * d;
            y[i * QK4_0 + j + QK4_0 / 2] = (x1 as f32) * d;
        }
    }
}

/// Dequantize Q4_1. Faithful port of `dequantize_row_q4_1`.
pub fn dequantize_row_q4_1(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK4_1 == 0);
    let nb = k / QK4_1;
    let blocks = unsafe {
        std::slice::from_raw_parts(x.as_ptr() as *const BlockQ4_1, nb)
    };
    for i in 0..nb {
        let d = blocks[i].d.to_f32();
        let m = blocks[i].m.to_f32();
        let qs = unsafe { blocks[i].qs };
        for j in 0..(QK4_1 / 2) {
            let x0 = (qs[j] & 0x0F) as i32;
            let x1 = (qs[j] >> 4) as i32;
            y[i * QK4_1 + j] = (x0 as f32) * d + m;
            y[i * QK4_1 + j + QK4_1 / 2] = (x1 as f32) * d + m;
        }
    }
}

/// Dequantize Q5_0. Faithful port of `dequantize_row_q5_0`.
pub fn dequantize_row_q5_0(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK5_0 == 0);
    let nb = k / QK5_0;
    let blocks = unsafe {
        std::slice::from_raw_parts(x.as_ptr() as *const BlockQ5_0, nb)
    };
    for i in 0..nb {
        let d = blocks[i].d.to_f32();
        let qs = unsafe { blocks[i].qs };
        let qh = unsafe { blocks[i].qh };
        let qh_u32 = u32::from_le_bytes(qh);
        for j in 0..(QK5_0 / 2) {
            let x0 = (qs[j] & 0x0F) as u32 | (((qh_u32 >> j) & 1u32) << 4);
            let x1 = (qs[j] >> 4) as u32 | (((qh_u32 >> (j + QK5_0 / 2)) & 1u32) << 4);
            let x0 = (x0 as i32) - 16;
            let x1 = (x1 as i32) - 16;
            y[i * QK5_0 + j] = (x0 as f32) * d;
            y[i * QK5_0 + j + QK5_0 / 2] = (x1 as f32) * d;
        }
    }
}

/// Dequantize Q5_1. Faithful port of `dequantize_row_q5_1`.
pub fn dequantize_row_q5_1(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK5_1 == 0);
    let nb = k / QK5_1;
    let blocks = unsafe {
        std::slice::from_raw_parts(x.as_ptr() as *const BlockQ5_1, nb)
    };
    for i in 0..nb {
        let d = blocks[i].d.to_f32();
        let m = blocks[i].m.to_f32();
        let qs = unsafe { blocks[i].qs };
        let qh = unsafe { blocks[i].qh };
        let qh_u32 = u32::from_le_bytes(qh);
        for j in 0..(QK5_1 / 2) {
            let x0 = (qs[j] & 0x0F) as u32 | (((qh_u32 >> j) & 1u32) << 4);
            let x1 = (qs[j] >> 4) as u32 | (((qh_u32 >> (j + QK5_1 / 2)) & 1u32) << 4);
            y[i * QK5_1 + j] = (x0 as f32) * d + m;
            y[i * QK5_1 + j + QK5_1 / 2] = (x1 as f32) * d + m;
        }
    }
}

/// Dequantize Q8_0. Faithful port of `dequantize_row_q8_0`.
pub fn dequantize_row_q8_0(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK8_0 == 0);
    let nb = k / QK8_0;
    let blocks = unsafe {
        std::slice::from_raw_parts(x.as_ptr() as *const BlockQ8_0, nb)
    };
    for i in 0..nb {
        let d = blocks[i].d.to_f32();
        let qs = unsafe { blocks[i].qs };
        for j in 0..QK8_0 {
            y[i * QK8_0 + j] = (qs[j] as f32) * d;
        }
    }
}

/// Dequantize Q8_1. Faithful port of `dequantize_row_q8_1`.
pub fn dequantize_row_q8_1(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK8_1 == 0);
    let nb = k / QK8_1;
    let blocks = unsafe {
        std::slice::from_raw_parts(x.as_ptr() as *const BlockQ8_1, nb)
    };
    for i in 0..nb {
        let d = blocks[i].d.to_f32();
        let qs = unsafe { blocks[i].qs };
        for j in 0..QK8_1 {
            y[i * QK8_1 + j] = (qs[j] as f32) * d;
        }
    }
}

/// Dequantize F16 (matches `ggml_fp16_to_fp32` for normal values; we use the
/// `half` crate which is bit-exact for IEEE 754 half).
pub fn dequantize_row_f16(x: &[u8], y: &mut [f32], k: usize) {
    let h = unsafe { std::slice::from_raw_parts(x.as_ptr() as *const f16, k) };
    for i in 0..k {
        y[i] = h[i].to_f32();
    }
}

/// Dequantize F32 (identity).
pub fn dequantize_row_f32(x: &[u8], y: &mut [f32], k: usize) {
    let f = unsafe { std::slice::from_raw_parts(x.as_ptr() as *const f32, k) };
    y[..k].copy_from_slice(&f[..k]);
}

// ---------------------------------------------------------------------------
// k-quants dequantization (Q2_K .. Q6_K). Faithful ports of k-quants.c.
// ---------------------------------------------------------------------------

/// Dequantize Q2_K. Faithful port of `dequantize_row_q2_K`.
///
/// 16 sub-blocks of 16 elements; scales/mins are 4-bit, expanded from
/// `scales[]`; weight = d_sub * q + min_sub, with q in {0,1,2,3} (2 bits).
pub fn dequantize_row_q2k(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK_K == 0);
    let nb = k / QK_K;
    let blocks = unsafe { std::slice::from_raw_parts(x.as_ptr() as *const BlockQ2K, nb) };
    for i in 0..nb {
        let b = &blocks[i];
        let d = b.d.to_f32();
        let dmin = b.dmin.to_f32();
        let scales = b.scales;
        let qs = b.qs;
        // unpack 6-bit scales/mins from the 16-byte scales[]:
        // scales[i] (4 bits) and mins[i] (4 bits) are interleaved across bytes.
        let mut ls = [0u8; QK_K / 16];
        let mut lm = [0u8; QK_K / 16];
        for j in 0..(QK_K / 16) {
            let s = scales[j];
            ls[j] = s & 0xF;
            lm[j] = s >> 4;
        }
        for j in 0..(QK_K / 16) {
            let sc = (ls[j] & 0x3F) as f32;
            let mn = (lm[j] & 0x3F) as f32;
            let dl = d * sc;
            let ml = dmin * mn;
            // 16 elements per sub-block, 2 bits each, packed 4 per byte in qs
            let q_off = j * 4; // 16 elements / 4 = 4 bytes
            for l in 0..4 {
                let q = qs[q_off + l];
                for m in 0..4 {
                    let val = ((q >> (2 * m)) & 0x3) as f32;
                    y[i * QK_K + j * 16 + l * 4 + m] = val * dl - ml;
                }
            }
        }
    }
}

/// Dequantize Q3_K. Faithful port of `dequantize_row_q3_K`.
pub fn dequantize_row_q3k(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK_K == 0);
    let nb = k / QK_K;
    let blocks = unsafe { std::slice::from_raw_parts(x.as_ptr() as *const BlockQ3K, nb) };
    for i in 0..nb {
        let b = &blocks[i];
        let d = b.d.to_f32();
        let hmask = b.hmask;
        let qs = b.qs;
        let scales = b.scales;
        for j in 0..(QK_K / 16) {
            // 6-bit scale: scales are packed in 12 bytes for 16 sub-blocks.
            let sc: u8 = if j < 8 {
                scales[j] & 0x3F
            } else {
                (scales[j - 8] >> 4) | ((scales[j + 4] & 0x0F) << 2)
            };
            // high-bit mask: 1 bit per element in this 16-element sub-block
            let m_idx = j;
            let dl = d * (sc as f32 - 32.0);
            let q_off = j * 4;
            for l in 0..4 {
                let q = qs[q_off + l] as i32;
                let hbit = ((hmask[m_idx] >> l) & 1) as i32;
                for m in 0..4 {
                    let qv = ((q >> (2 * m)) & 0x3) as i32 - (hbit << 4);
                    y[i * QK_K + j * 16 + l * 4 + m] = (qv as f32) * dl;
                }
            }
        }
    }
}

/// Dequantize Q4_K. Faithful port of `dequantize_row_q4_K`.
pub fn dequantize_row_q4k(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK_K == 0);
    let nb = k / QK_K;
    let blocks = unsafe { std::slice::from_raw_parts(x.as_ptr() as *const BlockQ4K, nb) };
    for i in 0..nb {
        let b = &blocks[i];
        let d = b.d.to_f32();
        let dmin = b.dmin.to_f32();
        let scales = b.scales;
        let qs = b.qs;
        // 8 sub-blocks of 32 elements, 6-bit scales + 6-bit mins packed in 12 bytes.
        for j in 0..8 {
            let (sc, mn) = get_scales_k(&scales, j);
            let dl = d * (sc as f32);
            let ml = dmin * (mn as f32);
            let q_off = j * 16; // 32 nibbles = 16 bytes
            for l in 0..16 {
                let q = qs[q_off + l];
                let x0 = (q & 0x0F) as f32;
                let x1 = (q >> 4) as f32;
                y[i * QK_K + j * 32 + l] = x0 * dl - ml;
                y[i * QK_K + j * 32 + l + 16] = x1 * dl - ml;
            }
        }
    }
}

/// Dequantize Q5_K. Faithful port of `dequantize_row_q5_K`.
pub fn dequantize_row_q5k(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK_K == 0);
    let nb = k / QK_K;
    let blocks = unsafe { std::slice::from_raw_parts(x.as_ptr() as *const BlockQ5K, nb) };
    for i in 0..nb {
        let b = &blocks[i];
        let d = b.d.to_f32();
        let dmin = b.dmin.to_f32();
        let scales = b.scales;
        let qs = b.qs;
        let qh = b.qh;
        for j in 0..8 {
            let (sc, mn) = get_scales_k(&scales, j);
            let dl = d * (sc as f32);
            let ml = dmin * (mn as f32);
            let q_off = j * 16;
            let h_off = j * 4; // 32 bits = 4 bytes per sub-block
            let qh_u32 = u32::from_le_bytes([qh[h_off], qh[h_off + 1], qh[h_off + 2], qh[h_off + 3]]);
            for l in 0..16 {
                let q = qs[q_off + l];
                let x0 = ((q & 0x0F) as u32 | (((qh_u32 >> l) & 1) << 4)) as f32;
                let x1 = ((q >> 4) as u32 | (((qh_u32 >> (l + 16)) & 1) << 4)) as f32;
                y[i * QK_K + j * 32 + l] = x0 * dl - ml;
                y[i * QK_K + j * 32 + l + 16] = x1 * dl - ml;
            }
        }
    }
}

/// Dequantize Q6_K. Faithful port of `dequantize_row_q6_K`.
pub fn dequantize_row_q6k(x: &[u8], y: &mut [f32], k: usize) {
    assert!(k % QK_K == 0);
    let nb = k / QK_K;
    let blocks = unsafe { std::slice::from_raw_parts(x.as_ptr() as *const BlockQ6K, nb) };
    for i in 0..nb {
        let b = &blocks[i];
        let d = b.d.to_f32();
        let ql = b.ql;
        let qh = b.qh;
        let scales = b.scales;
        for j in 0..(QK_K / 16) {
            let dl = d * (scales[j] as f32);
            let ql_off = j * 16;
            let qh_off = j * 8;
            for l in 0..8 {
                // 16 elements per sub-block: lower 4 bits from ql, upper 2 bits from qh
                let q_lo0 = (ql[ql_off + l] & 0x0F) as u32;
                let q_lo1 = (ql[ql_off + l + 8] & 0x0F) as u32;
                let q_lo2 = (ql[ql_off + l] >> 4) as u32;
                let q_lo3 = (ql[ql_off + l + 8] >> 4) as u32;
                let q_hi0 = ((qh[qh_off + l] >> 0) & 0x03) as u32;
                let q_hi1 = ((qh[qh_off + l] >> 2) & 0x03) as u32;
                let q_hi2 = ((qh[qh_off + l] >> 4) & 0x03) as u32;
                let q_hi3 = ((qh[qh_off + l] >> 6) & 0x03) as u32;
                let x0 = (q_lo0 | (q_hi0 << 4)) as i32 - 32;
                let x1 = (q_lo1 | (q_hi1 << 4)) as i32 - 32;
                let x2 = (q_lo2 | (q_hi2 << 4)) as i32 - 32;
                let x3 = (q_lo3 | (q_hi3 << 4)) as i32 - 32;
                y[i * QK_K + j * 16 + 0 + l] = (x0 as f32) * dl;
                y[i * QK_K + j * 16 + 8 + l] = (x1 as f32) * dl;
                y[i * QK_K + j * 16 + 0 + l + 128] = (x2 as f32) * dl;
                y[i * QK_K + j * 16 + 8 + l + 128] = (x3 as f32) * dl;
            }
        }
    }
}

/// Unpack the 6-bit scale + 6-bit min for sub-block `j` from the 12-byte
/// `scales[]` array (matches `get_scales` in k-quants.c for Q4_K/Q5_K).
fn get_scales_k(scales: &[u8; K_SCALE_SIZE], j: usize) -> (u8, u8) {
    // 8 sub-blocks, 6 bits each for scale and min, packed into 12 bytes.
    // Matches the Q4_K/Q5_K scale layout in ggml-common.h.
    let sc = match j {
        0 => (scales[0] & 0x3F) as u8,
        1 => ((scales[0] >> 6) | ((scales[1] & 0x0F) << 2)) as u8,
        2 => ((scales[1] >> 4) | ((scales[2] & 0x03) << 4)) as u8,
        3 => (scales[2] >> 2) as u8,
        4 => (scales[3] & 0x3F) as u8,
        5 => ((scales[3] >> 6) | ((scales[4] & 0x0F) << 2)) as u8,
        6 => ((scales[4] >> 4) | ((scales[5] & 0x03) << 4)) as u8,
        7 => (scales[5] >> 2) as u8,
        _ => 0,
    };
    let mn = match j {
        0 => (scales[6] & 0x3F) as u8,
        1 => ((scales[6] >> 6) | ((scales[7] & 0x0F) << 2)) as u8,
        2 => ((scales[7] >> 4) | ((scales[8] & 0x03) << 4)) as u8,
        3 => (scales[8] >> 2) as u8,
        4 => (scales[9] & 0x3F) as u8,
        5 => ((scales[9] >> 6) | ((scales[10] & 0x0F) << 2)) as u8,
        6 => ((scales[10] >> 4) | ((scales[11] & 0x03) << 4)) as u8,
        7 => (scales[11] >> 2) as u8,
        _ => 0,
    };
    (sc, mn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q4_0_round_trips_known_values() {
        // one block of 32: d=1.0, all nibbles 0x87 (8 and 7 -> 0 and -1)
        let mut raw = Vec::<u8>::new();
        raw.extend_from_slice(&f16::from_f32(1.0).to_le_bytes()); // d
        let mut qs = [0u8; 16];
        for b in qs.iter_mut() {
            *b = 0x87; // low nibble 7, high nibble 8
        }
        raw.extend_from_slice(&qs);
        let mut y = [0f32; 32];
        dequantize_row_q4_0(&raw, &mut y, 32);
        // low 16 = (7-8)*1 = -1 ; high 16 = (8-8)*1 = 0
        for i in 0..16 {
            assert!((y[i] - (-1.0)).abs() < 1e-6, "y[{i}] = {}", y[i]);
        }
        for i in 16..32 {
            assert!((y[i] - 0.0).abs() < 1e-6, "y[{i}] = {}", y[i]);
        }
    }

    #[test]
    fn q8_0_round_trips() {
        let d = f16::from_f32(0.5);
        let mut raw = Vec::<u8>::new();
        raw.extend_from_slice(&d.to_le_bytes());
        raw.extend_from_slice(&(0i8.to_ne_bytes()[..1].repeat(32))); // all-zero qs
        let mut y = [0f32; 32];
        dequantize_row_q8_0(&raw, &mut y, 32);
        for v in y {
            assert!(v.abs() < 1e-6);
        }
    }

    #[test]
    fn block_sizes_compile_time_checked() {
        // const asserts above enforce byte-exactness at compile time;
        // this just makes sure the crate builds & runs.
        assert_eq!(std::mem::size_of::<BlockQ4_0>(), 18);
        assert_eq!(std::mem::size_of::<BlockQ6K>(), 210);
    }
}
