//! rustllama-tensor: faithful Rust port of the ggml tensor ops used by the
//! LLaMA forward pass (`ggml/src/ggml-cpu/ops.cpp`).
//!
//! These are the scalar reference paths — no SIMD, no threading — matching
//! the C reference implementations. Operates on dense f32 buffers.

use crate::quants::{
    dequantize_row_f16, dequantize_row_f32, dequantize_row_q4_0, dequantize_row_q4_1,
    dequantize_row_q4k, dequantize_row_q5_0, dequantize_row_q5_1, dequantize_row_q5k,
    dequantize_row_q6k, dequantize_row_q8_0, dequantize_row_q8_1, dequantize_row_q2k,
    dequantize_row_q3k,
};

use crate::gguf::GgmlType;

/// Dequantize a tensor (any supported dtype) into a dense f32 buffer.
pub fn dequantize_to_f32(x: &[u8], ty: GgmlType, n: usize, out: &mut Vec<f32>) {
    out.resize(n, 0.0);
    match ty {
        GgmlType::F32 => dequantize_row_f32(x, out, n),
        GgmlType::F16 => dequantize_row_f16(x, out, n),
        GgmlType::Q4_0 => dequantize_row_q4_0(x, out, n),
        GgmlType::Q4_1 => dequantize_row_q4_1(x, out, n),
        GgmlType::Q5_0 => dequantize_row_q5_0(x, out, n),
        GgmlType::Q5_1 => dequantize_row_q5_1(x, out, n),
        GgmlType::Q8_0 => dequantize_row_q8_0(x, out, n),
        GgmlType::Q8_1 => dequantize_row_q8_1(x, out, n),
        GgmlType::Q2K => dequantize_row_q2k(x, out, n),
        GgmlType::Q3K => dequantize_row_q3k(x, out, n),
        GgmlType::Q4K => dequantize_row_q4k(x, out, n),
        GgmlType::Q5K => dequantize_row_q5k(x, out, n),
        GgmlType::Q6K => dequantize_row_q6k(x, out, n),
    }
}

/// matmul: C[m,n] = A[m,k] @ B[k,n]  (row-major).
///
/// Faithful port of `ggml_vec_mul_f32` applied per row (the reference
/// `ggml_compute_forward_mul_mat` scalar path). A is (m,k), B is (k,n), C is (m,n).
pub fn mul_mat_f32(a: &[f32], b: &[f32], c: &mut [f32], m: usize, k: usize, n: usize) {
    for i in 0..m {
        let a_row = &a[i * k..(i + 1) * k];
        for j in 0..n {
            // dot over k
            let mut sum = 0f32;
            let mut p = 0usize;
            while p < k {
                sum += a_row[p] * b[p * n + j];
                p += 1;
            }
            c[i * n + j] = sum;
        }
    }
}

/// matmul where A (the weight, [n,k] transposed) is dequantized on the fly and
/// B (the activations, [k,n]) is dense f32. Output C[m,n], m = batch rows.
///
/// This matches `ggml_mul_mat` where src0 (weights) is quantized: we walk each
/// output row, dequantize the corresponding weight row, dot it with B.
pub fn mul_mat_dequant(
    a_bytes: &[u8],
    a_ty: GgmlType,
    b: &[f32],
    c: &mut [f32],
    m: usize,
    k: usize,
    n: usize,
) {
    let bs = a_ty.block_size();
    let ts = a_ty.type_size();
    let mut w_row = vec![0f32; k];
    for i in 0..m {
        let blk_bytes = &a_bytes[i * (k / bs) * ts..(i + 1) * (k / bs) * ts];
        dequantize_to_f32(blk_bytes, a_ty, k, &mut w_row);
        for j in 0..n {
            let mut sum = 0f32;
            for p in 0..k {
                sum += w_row[p] * b[p * n + j];
            }
            c[i * n + j] = sum;
        }
    }
}

/// RMSNorm: y = x / sqrt(mean(x^2) + eps) * w
///
/// Faithful port of `ggml_compute_forward_rms_norm` (LLaMA variant, no bias).
/// `x` and `y` are `[n_rows, n]` row-major; `w` is `[n]`.
pub fn rms_norm(x: &[f32], w: &[f32], y: &mut [f32], n: usize, eps: f32) {
    let n_rows = x.len() / n;
    for r in 0..n_rows {
        let row = &x[r * n..(r + 1) * n];
        let mut ss = 0f32;
        for &v in row {
            ss += v * v;
        }
        let ms = ss / (n as f32);
        let denom = (ms + eps).sqrt();
        for j in 0..n {
            y[r * n + j] = (row[j] / denom) * w[j];
        }
    }
}

/// RoPE (rotary positional embedding), LLaMA style with theta=10000.
///
/// Faithful port of `ggml_compute_forward_rope` for the standard (non-NeoX) mode
/// on a 1D head_dim. `x` is [n_tokens, n_heads, head_dim]; rotates pairs
/// (x[2i], x[2i+1]) by angle pos / theta^(2i/head_dim).
pub fn rope_f32(x: &mut [f32], n_tokens: usize, n_heads: usize, head_dim: usize, pos_base: usize, theta: f32) {
    let half = head_dim / 2;
    for t in 0..n_tokens {
        let pos = (pos_base + t) as f32;
        for h in 0..n_heads {
            let base = (t * n_heads + h) * head_dim;
            for i in 0..half {
                let theta_i = pos / theta.powf((2.0 * i as f32) / head_dim as f32);
                let (sin, cos) = theta_i.sin_cos();
                let a = x[base + i];
                let b = x[base + i + half];
                x[base + i] = a * cos - b * sin;
                x[base + i + half] = a * sin + b * cos;
            }
        }
    }
}

/// Softmax over the last dim. Faithful port of `ggml_compute_forward_soft_max`.
pub fn softmax(x: &mut [f32], n: usize) {
    for row in x.chunks_exact_mut(n) {
        let mut max = f32::NEG_INFINITY;
        for &v in row.iter() {
            if v > max { max = v; }
        }
        let mut sum = 0f32;
        for v in row.iter_mut() {
            *v = (*v - max).exp();
            sum += *v;
        }
        for v in row.iter_mut() {
            *v /= sum;
        }
    }
}

/// SiLU: x * sigmoid(x). Faithful port of `ggml_compute_forward_silu`.
pub fn silu(x: &mut [f32]) {
    for v in x.iter_mut() {
        let sig = 1.0 / (1.0 + (-*v).exp());
        *v = *v * sig;
    }
}

/// Element-wise scale: x *= s. Faithful port of `ggml_compute_forward_scale`.
pub fn scale(x: &mut [f32], s: f32) {
    for v in x.iter_mut() {
        *v *= s;
    }
}

/// Copy (memcpy). Faithful port of `ggml_compute_forward_cpy`.
pub fn cpy(src: &[f32], dst: &mut [f32]) {
    let n = src.len().min(dst.len());
    dst[..n].copy_from_slice(&src[..n]);
}

/// Add: y = a + b. Faithful port of `ggml_compute_forward_add`.
pub fn add(a: &[f32], b: &[f32], y: &mut [f32]) {
    let n = a.len().min(b.len()).min(y.len());
    for i in 0..n {
        y[i] = a[i] + b[i];
    }
}

/// In-place add: a += b (matches `ggml_compute_forward_add` when dst == src0).
pub fn add_in_place(a: &mut [f32], b: &[f32]) {
    let n = a.len().min(b.len());
    for i in 0..n {
        a[i] += b[i];
    }
}

/// Mul (element-wise): y = a * b.
pub fn mul(a: &[f32], b: &[f32], y: &mut [f32]) {
    let n = a.len().min(b.len()).min(y.len());
    for i in 0..n {
        y[i] = a[i] * b[i];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matmul_basic() {
        // A = [[1,2],[3,4]] (2x2), B = [[5,6],[7,8]] (2x2), C = A@B = [[19,22],[43,50]]
        let a = [1f32, 2.0, 3.0, 4.0];
        let b = [5f32, 6.0, 7.0, 8.0];
        let mut c = [0f32; 4];
        mul_mat_f32(&a, &b, &mut c, 2, 2, 2);
        assert!((c[0] - 19.0).abs() < 1e-5);
        assert!((c[1] - 22.0).abs() < 1e-5);
        assert!((c[2] - 43.0).abs() < 1e-5);
        assert!((c[3] - 50.0).abs() < 1e-5);
    }

    #[test]
    fn rms_norm_unit_input() {
        // x = [3,4], LLaMA RMSNorm: mean(x^2) = (9+16)/2 = 12.5,
        // denom = sqrt(12.5 + eps) ≈ 3.5356 ; y = x/denom * w
        // y[0] = 3/3.5356 * 2 ≈ 1.697 ; y[1] = 4/3.5356 * 1 ≈ 1.131
        let x = [3.0f32, 4.0];
        let w = [2.0f32, 1.0];
        let mut y = [0f32; 2];
        rms_norm(&x, &w, &mut y, 2, 1e-6);
        assert!((y[0] - 1.6970).abs() < 1e-3, "y[0] = {}", y[0]);
        assert!((y[1] - 1.1314).abs() < 1e-3, "y[1] = {}", y[1]);
    }

    #[test]
    fn softmax_sums_to_one() {
        let mut x = [1.0f32, 2.0, 3.0];
        softmax(&mut x, 3);
        let s: f32 = x.iter().sum();
        assert!((s - 1.0).abs() < 1e-5);
        assert!(x[2] > x[1] && x[1] > x[0]);
    }

    #[test]
    fn silu_at_zero() {
        let mut x = [0.0f32];
        silu(&mut x);
        assert!(x[0].abs() < 1e-6);
    }

    #[test]
    fn rope_preserves_norm() {
        // rotating a vector preserves its L2 norm.
        let mut x = [3.0f32, 4.0, 1.0, 2.0]; // 1 token, 1 head, head_dim=4
        let before = x.iter().map(|v| v * v).sum::<f32>();
        rope_f32(&mut x, 1, 1, 4, 0, 10000.0);
        let after = x.iter().map(|v| v * v).sum::<f32>();
        assert!((before - after).abs() < 1e-3, "norm changed: {before} -> {after}");
    }
}
