//! rustllama-llama: faithful Rust port of `llama.cpp`'s model definition and
//! the `llama_eval_internal` forward pass.
//!
//! Loads a GGUF, reads the LLaMA hyperparameters from metadata, builds the
//! per-layer weight view, and runs the decoder-only transformer:
//!
//!   for each layer:
//!     h_norm = rms_norm(h, attn_norm_w)
//!     qkv = h_norm @ (wq | wk | wv)^T
//!     q = rope(q, pos), k = rope(k, pos)
//!     attn = softmax(q @ k^T / sqrt(d)) @ v        (with GQA: n_kv_heads < n_heads)
//!     h += attn @ wo
//!     ffn_norm = rms_norm(h, ffn_norm_w)
//!     gate, up = ffn_norm @ (gate_w | up_w)^T
//!     ffn = (silu(gate) * up) @ down_w^T
//!     h += ffn
//!   logits = rms_norm(h, output_norm_w) @ output_w^T

use crate::gguf::{GgufFile, GgmlType, GgufValue};
use crate::tensor::{
    add_in_place, dequantize_to_f32, mul_mat_dequant, mul_mat_f32, rms_norm, rope_f32, silu, mul,
};

/// LLaMA hyperparameters (port of `llama_hparams`).
#[derive(Debug, Clone)]
pub struct Hyperparams {
    pub n_vocab: usize,
    pub n_embd: usize,
    pub n_layer: usize,
    pub n_head: usize,
    pub n_head_kv: usize,
    pub n_embd_head: usize,
    pub n_ctx: usize,
    pub f_norm_eps: f32,
    pub rope_theta: f32,
}

impl Hyperparams {
    pub fn head_dim(&self) -> usize {
        if self.n_embd_head != 0 {
            self.n_embd_head
        } else {
            self.n_embd / self.n_head
        }
    }
}

pub struct Weight<'a> {
    pub bytes: &'a [u8],
    pub ty: GgmlType,
    pub ne: [i64; 4],
}

impl<'a> Weight<'a> {
    pub fn n_elements(&self) -> usize {
        self.ne.iter().map(|&n| n.max(0) as usize).product()
    }
}

pub struct LayerWeights<'a> {
    pub attn_norm: Weight<'a>,
    pub wq: Weight<'a>,
    pub wk: Weight<'a>,
    pub wv: Weight<'a>,
    pub wo: Weight<'a>,
    pub ffn_norm: Weight<'a>,
    pub w_gate: Weight<'a>,
    pub w_up: Weight<'a>,
    pub w_down: Weight<'a>,
}

pub struct LlamaModel<'a> {
    pub hparams: Hyperparams,
    pub layers: Vec<LayerWeights<'a>>,
    pub output_norm: Weight<'a>,
    pub output: Weight<'a>,
    pub tok_embd: Weight<'a>,
}

fn w<'a>(g: &'a GgufFile, name: &str) -> Result<Weight<'a>, String> {
    let t = g
        .tensors
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| format!("tensor {name:?} not found in GGUF"))?;
    Ok(Weight {
        bytes: g.tensor_bytes(t),
        ty: t.ty,
        ne: t.ne,
    })
}

impl<'a> LlamaModel<'a> {
    pub fn from_gguf(g: &'a GgufFile) -> Result<Self, String> {
        let hp = read_hparams(g)?;
        let mut layers = Vec::with_capacity(hp.n_layer);
        for i in 0..hp.n_layer {
            let p = format!("blk.{i}.");
            layers.push(LayerWeights {
                attn_norm: w(g, &format!("{p}attn_norm.weight"))?,
                wq: w(g, &format!("{p}attn_q.weight"))?,
                wk: w(g, &format!("{p}attn_k.weight"))?,
                wv: w(g, &format!("{p}attn_v.weight"))?,
                wo: w(g, &format!("{p}attn_output.weight"))?,
                ffn_norm: w(g, &format!("{p}ffn_norm.weight"))?,
                w_gate: w(g, &format!("{p}ffn_gate.weight"))?,
                w_up: w(g, &format!("{p}ffn_up.weight"))?,
                w_down: w(g, &format!("{p}ffn_down.weight"))?,
            });
        }
        let output_norm = w(g, "output_norm.weight")?;
        let output = w(g, "output.weight").or_else(|_| w(g, "token_embd.weight"))?;
        let tok_embd = w(g, "token_embd.weight")?;
        Ok(Self { hparams: hp, layers, output_norm, output, tok_embd })
    }

    /// Forward pass for `tokens` starting at KV-cache position `n_past`.
    /// Returns logits for the LAST token: shape [n_vocab].
    pub fn eval(&self, tokens: &[u32], n_past: usize) -> Result<Vec<f32>, String> {
        let hp = &self.hparams;
        let n_embd = hp.n_embd;
        let n_head = hp.n_head;
        let n_head_kv = hp.n_head_kv;
        let head_dim = hp.head_dim();
        let n_ctx = hp.n_ctx.max(n_past + tokens.len());
        let n_tokens = tokens.len();
        let bpe = self.tok_embd.ty.type_size_per_elem();

        // 1. token embedding
        let mut h = vec![0f32; n_tokens * n_embd];
        let mut emb_row = Vec::new();
        for (t, tok) in tokens.iter().enumerate() {
            emb_row.clear();
            let off = (*tok as usize) * n_embd * bpe;
            dequantize_to_f32(&self.tok_embd.bytes[off..], self.tok_embd.ty, n_embd, &mut emb_row);
            for j in 0..n_embd {
                h[t * n_embd + j] = emb_row[j];
            }
        }

        let kv_len = n_head_kv * head_dim;
        let mut k_cache = vec![0f32; hp.n_layer * n_ctx * kv_len];
        let mut v_cache = vec![0f32; hp.n_layer * n_ctx * kv_len];

        for (li, layer) in self.layers.iter().enumerate() {
            // 2. attn norm
            let mut h_norm = vec![0f32; n_tokens * n_embd];
            rms_norm(&h, &dequant_vec(&layer.attn_norm, n_embd), &mut h_norm, n_embd, hp.f_norm_eps);

            // 3. qkv projections.
            // ggml weight convention: ne=[in, out]; W stored as [out_rows, in_cols].
            // mul_mat(W, x, out, m=out, k=in, n=batch). out is [out, batch] row-major.
            let q_out_len = n_head * head_dim;
            let mut q = vec![0f32; n_tokens * q_out_len];
            let mut k = vec![0f32; n_tokens * kv_len];
            let mut v = vec![0f32; n_tokens * kv_len];
            mul_mat_dequant(&layer.wq.bytes, layer.wq.ty, &h_norm, &mut q, q_out_len, n_embd, n_tokens);
            mul_mat_dequant(&layer.wk.bytes, layer.wk.ty, &h_norm, &mut k, kv_len, n_embd, n_tokens);
            mul_mat_dequant(&layer.wv.bytes, layer.wv.ty, &h_norm, &mut v, kv_len, n_embd, n_tokens);

            // 4. rope
            rope_f32(&mut q, n_tokens, n_head, head_dim, n_past, hp.rope_theta);
            rope_f32(&mut k, n_tokens, n_head_kv, head_dim, n_past, hp.rope_theta);

            // 5. write k,v into cache
            for t in 0..n_tokens {
                let pos = n_past + t;
                let coff = li * n_ctx * kv_len + pos * kv_len;
                let soff = t * kv_len;
                k_cache[coff..coff + kv_len].copy_from_slice(&k[soff..soff + kv_len]);
                v_cache[coff..coff + kv_len].copy_from_slice(&v[soff..soff + kv_len]);
            }

            // 6. attention (GQA: n_head query heads share n_head_kv kv heads)
            let scale = 1.0 / (head_dim as f32).sqrt();
            let mut attn_out = vec![0f32; n_tokens * n_head * head_dim];
            let kv_pos_end = n_past + n_tokens;
            for t in 0..n_tokens {
                for h_i in 0..n_head {
                    let kv_h = h_i % n_head_kv;
                    let q_off = (t * n_head + h_i) * head_dim;
                    let mut scores = vec![0f32; kv_pos_end];
                    for p in 0..kv_pos_end {
                        let k_off = li * n_ctx * kv_len + p * kv_len + kv_h * head_dim;
                        let mut s = 0f32;
                        for d in 0..head_dim {
                            s += q[q_off + d] * k_cache[k_off + d];
                        }
                        scores[p] = s * scale;
                    }
                    softmax_slice(&mut scores, kv_pos_end);
                    let out_off = (t * n_head + h_i) * head_dim;
                    for d in 0..head_dim {
                        let mut acc = 0f32;
                        for p in 0..kv_pos_end {
                            let v_off = li * n_ctx * kv_len + p * kv_len + kv_h * head_dim;
                            acc += scores[p] * v_cache[v_off + d];
                        }
                        attn_out[out_off + d] = acc;
                    }
                }
            }

            // 7. output projection: wo ne=[q_out=n_head*head_dim, n_embd]; out = wo @ attn_out
            let mut wo_out = vec![0f32; n_tokens * n_embd];
            mul_mat_dequant(&layer.wo.bytes, layer.wo.ty, &attn_out, &mut wo_out, n_embd, q_out_len, n_tokens);
            add_in_place(&mut h, &wo_out);

            // 8. FFN (SwiGLU)
            let mut ffn_norm = vec![0f32; n_tokens * n_embd];
            rms_norm(&h, &dequant_vec(&layer.ffn_norm, n_embd), &mut ffn_norm, n_embd, hp.f_norm_eps);

            // ggml weight convention: ne=[in, out] (ne[0] contiguous = in_features).
            // ffn_gate/up: ne=[n_embd, n_ff] -> W is [n_ff, n_embd], out = W @ ffn_norm
            //             -> mul_mat(W, x, out, m=n_ff, k=n_embd, n=n_tokens)
            let n_ff = layer.w_gate.ne[1] as usize;
            let mut gate = vec![0f32; n_tokens * n_ff];
            let mut up = vec![0f32; n_tokens * n_ff];
            mul_mat_dequant(&layer.w_gate.bytes, layer.w_gate.ty, &ffn_norm, &mut gate, n_ff, n_embd, n_tokens);
            mul_mat_dequant(&layer.w_up.bytes, layer.w_up.ty, &ffn_norm, &mut up, n_ff, n_embd, n_tokens);
            silu(&mut gate);
            let mut gated = vec![0f32; n_tokens * n_ff];
            mul(&gate, &up, &mut gated);

            // ffn_down: ne=[n_ff, n_embd] -> W is [n_embd, n_ff], out = W @ gated
            let mut down_out = vec![0f32; n_tokens * n_embd];
            mul_mat_dequant(&layer.w_down.bytes, layer.w_down.ty, &gated, &mut down_out, n_embd, n_ff, n_tokens);
            add_in_place(&mut h, &down_out);
        }

        // 9. final norm + lm_head -> logits for last token.
        // output.weight ne=[n_embd, n_vocab], stored [n_vocab, n_embd]; logits = W @ last.
        let mut h_final = vec![0f32; n_tokens * n_embd];
        rms_norm(&h, &dequant_vec(&self.output_norm, n_embd), &mut h_final, n_embd, hp.f_norm_eps);
        let last = &h_final[(n_tokens - 1) * n_embd..n_tokens * n_embd];
        let mut logits = vec![0f32; hp.n_vocab];
        if self.output.ty == GgmlType::F32 {
            let ow = unsafe {
                std::slice::from_raw_parts(self.output.bytes.as_ptr() as *const f32, hp.n_vocab * n_embd)
            };
            mul_mat_f32(ow, last, &mut logits, hp.n_vocab, n_embd, 1);
        } else {
            let mut ow = Vec::new();
            dequantize_to_f32(self.output.bytes, self.output.ty, hp.n_vocab * n_embd, &mut ow);
            mul_mat_f32(&ow, last, &mut logits, hp.n_vocab, n_embd, 1);
        }
        Ok(logits)
    }
}

fn dequant_vec(wt: &Weight, n: usize) -> Vec<f32> {
    let mut v = Vec::new();
    dequantize_to_f32(wt.bytes, wt.ty, n, &mut v);
    v
}

fn softmax_slice(x: &mut [f32], n: usize) {
    let max = x[..n].iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0f32;
    for v in x[..n].iter_mut() {
        *v = (*v - max).exp();
        sum += *v;
    }
    for v in x[..n].iter_mut() {
        *v /= sum;
    }
}

fn read_hparams(g: &GgufFile) -> Result<Hyperparams, String> {
    let get_u32 = |k: &str| -> Result<usize, String> {
        g.get(k).and_then(|v| v.as_u32()).map(|v| v as usize).ok_or_else(|| format!("missing KV {k}"))
    };
    let get_f32 = |k: &str| -> Result<f32, String> {
        g.get(k).and_then(|v| v.as_f32()).ok_or_else(|| format!("missing KV {k}"))
    };
    let n_embd = get_u32("llama.embedding_length")?;
    let n_layer = get_u32("llama.block_count")?;
    let n_head = get_u32("llama.attention.head_count")?;
    let n_head_kv = g.get("llama.attention.head_count_kv").and_then(|v| v.as_u32()).map(|v| v as usize).unwrap_or(n_head);
    let n_embd_head = g.get("llama.attention.head_length").and_then(|v| v.as_u32()).map(|v| v as usize).unwrap_or(0);
    let n_ctx = g.get("llama.context_length").and_then(|v| v.as_u32()).map(|v| v as usize).unwrap_or(2048);
    let f_norm_eps = get_f32("llama.attention.layer_norm_rms_epsilon")?;
    let rope_theta = g.get("llama.rope.freq_base").and_then(|v| v.as_f32()).unwrap_or(10000.0);
    let tokens_count = g.get("tokenizer.ggml.tokens").and_then(|v| match v { GgufValue::Array { items, .. } => Some(items.len()), _ => None }).unwrap_or(0);
    let n_vocab_u = g.get("llama.vocab_size").and_then(|v| v.as_u32().or_else(|| v.as_i32().map(|i| i as u32))).map(|v| v as usize);
    let n_vocab = n_vocab_u.unwrap_or(tokens_count).max(tokens_count);

    Ok(Hyperparams { n_vocab, n_embd, n_layer, n_head, n_head_kv, n_embd_head, n_ctx, f_norm_eps, rope_theta })
}
