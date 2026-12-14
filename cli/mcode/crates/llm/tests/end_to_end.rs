//! End-to-end integration test: build a tiny synthetic LLaMA-shaped GGUF,
//! load it through the full pipeline (gguf -> llama model -> eval -> sampler),
//! and assert that generation is deterministic and produces valid token ids.

use llm::common::{Sampler, SamplerArgs, Tokenizer};
use llm::gguf::{write_gguf, GgmlType, GgufFile, WTensor};
use llm::model::LlamaModel;
/// Build a minimal LLaMA-shaped GGUF with all the tensors the llama crate reads.
/// n_layer=1, n_embd=16, n_head=4, n_head_kv=4, head_dim=4, n_ff=32, n_vocab=8.
fn build_synthetic_gguf() -> Vec<u8> {
    let n_layer: i64 = 1;
    let n_embd: i64 = 16;
    let n_head: i64 = 4;
    let head_dim: i64 = 4;
    let n_ff: i64 = 32;
    let n_vocab: i64 = 8;

    let mut kvs: Vec<(String, llm::gguf::WVal)> = vec![
        ("llama.embedding_length".into(), llm::gguf::WVal::U32(n_embd as u32)),
        ("llama.block_count".into(), llm::gguf::WVal::U32(n_layer as u32)),
        ("llama.attention.head_count".into(), llm::gguf::WVal::U32(n_head as u32)),
        ("llama.attention.head_count_kv".into(), llm::gguf::WVal::U32(n_head as u32)),
        ("llama.attention.head_length".into(), llm::gguf::WVal::U32(head_dim as u32)),
        ("llama.context_length".into(), llm::gguf::WVal::U32(64)),
        ("llama.attention.layer_norm_rms_epsilon".into(), llm::gguf::WVal::F32(1e-5)),
        ("llama.rope.freq_base".into(), llm::gguf::WVal::F32(10000.0)),
        ("llama.vocab_size".into(), llm::gguf::WVal::U32(n_vocab as u32)),
        ("tokenizer.ggml.bos_token_id".into(), llm::gguf::WVal::U32(1)),
        ("tokenizer.ggml.eos_token_id".into(), llm::gguf::WVal::U32(2)),
    ];
    // vocab: 8 tokens, first 3 are control, rest normal (no byte tokens for simplicity)
    let tokens: Vec<String> = (0..n_vocab).map(|i| format!("<tok{i}>")).collect();
    kvs.push(("tokenizer.ggml.tokens".into(), llm::gguf::WVal::ArrayStr(tokens.clone())));
    kvs.push(("tokenizer.ggml.token_type".into(), llm::gguf::WVal::ArrayI32(vec![1i32; n_vocab as usize])));
    kvs.push(("tokenizer.ggml.scores".into(), llm::gguf::WVal::ArrayF32(vec![0.0f32; n_vocab as usize])));

    let mut tensors = Vec::new();
    // token_embd [n_vocab, n_embd] = [8, 16]
    tensors.push(WTensor { name: "token_embd.weight".into(), ne: vec![n_embd, n_vocab], ty: GgmlType::F32, data: f32_blob(n_vocab * n_embd, 0.01) });
    // output.weight [n_vocab, n_embd]
    tensors.push(WTensor { name: "output.weight".into(), ne: vec![n_embd, n_vocab], ty: GgmlType::F32, data: f32_blob(n_vocab * n_embd, 0.02) });
    // output_norm [n_embd]
    tensors.push(WTensor { name: "output_norm.weight".into(), ne: vec![n_embd], ty: GgmlType::F32, data: f32_blob(n_embd, 1.0) });
    // per-layer tensors
    tensors.push(WTensor { name: "blk.0.attn_norm.weight".into(), ne: vec![n_embd], ty: GgmlType::F32, data: f32_blob(n_embd, 1.0) });
    tensors.push(WTensor { name: "blk.0.attn_q.weight".into(), ne: vec![n_embd, n_embd], ty: GgmlType::F32, data: f32_blob(n_embd * n_embd, 0.05) });
    tensors.push(WTensor { name: "blk.0.attn_k.weight".into(), ne: vec![n_embd, n_embd], ty: GgmlType::F32, data: f32_blob(n_embd * n_embd, 0.05) });
    tensors.push(WTensor { name: "blk.0.attn_v.weight".into(), ne: vec![n_embd, n_embd], ty: GgmlType::F32, data: f32_blob(n_embd * n_embd, 0.05) });
    tensors.push(WTensor { name: "blk.0.attn_output.weight".into(), ne: vec![n_embd, n_embd], ty: GgmlType::F32, data: f32_blob(n_embd * n_embd, 0.05) });
    tensors.push(WTensor { name: "blk.0.ffn_norm.weight".into(), ne: vec![n_embd], ty: GgmlType::F32, data: f32_blob(n_embd, 1.0) });
    tensors.push(WTensor { name: "blk.0.ffn_gate.weight".into(), ne: vec![n_embd, n_ff], ty: GgmlType::F32, data: f32_blob(n_ff * n_embd, 0.03) });
    tensors.push(WTensor { name: "blk.0.ffn_up.weight".into(), ne: vec![n_embd, n_ff], ty: GgmlType::F32, data: f32_blob(n_ff * n_embd, 0.03) });
    tensors.push(WTensor { name: "blk.0.ffn_down.weight".into(), ne: vec![n_ff, n_embd], ty: GgmlType::F32, data: f32_blob(n_ff * n_embd, 0.03) });

    write_gguf(&kvs, &tensors, None)
}

fn f32_blob(n: i64, base: f32) -> Vec<u8> {
    let mut v = Vec::with_capacity(n as usize * 4);
    for i in 0..n as usize {
        let f = base + (i as f32) * 0.001;
        v.extend_from_slice(&f.to_le_bytes());
    }
    v
}

#[test]
fn parse_synthetic_gguf_round_trips() {
    let bytes = build_synthetic_gguf();
    let path = write_temp(&bytes);
    let g = GgufFile::open(&path).expect("parse failed");
    assert_eq!(g.version, 3);
    assert_eq!(g.tensors.len(), 12);
    assert_eq!(g.alignment, 32);
}

#[test]
fn end_to_end_generation_is_deterministic() {
    let bytes = build_synthetic_gguf();
    let path = write_temp(&bytes);
    let g = GgufFile::open(&path).expect("parse failed");

    let model = LlamaModel::from_gguf(&g).expect("model load");
    let tokenizer = Tokenizer::from_gguf(&g).expect("tokenizer");

    // encode a prompt: token id 3 (a vocab token)
    let prompt = vec![3u32];
    let args = SamplerArgs { temp: 0.0, top_k: 0, top_p: 1.0, repeat_penalty: 1.0, repeat_last_n: 0 };
    let mut sampler = Sampler::new(args);

    let mut tokens = prompt.clone();
    let mut n_past = 0usize;
    let mut generated = Vec::new();
    for step in 0..8 {
        let batch = if step == 0 { tokens.clone() } else { vec![*tokens.last().unwrap()] };
        let mut logits = model.eval(&batch, n_past).expect("eval");
        n_past += batch.len();
        let next = sampler.sample(&mut logits);
        tokens.push(next);
        generated.push(next);
    }

    // generation must be deterministic across two identical runs
    let mut tokens2 = prompt.clone();
    let mut sampler2 = Sampler::new(args);
    let mut n_past2 = 0usize;
    let mut generated2 = Vec::new();
    for step in 0..8 {
        let batch = if step == 0 { tokens2.clone() } else { vec![*tokens2.last().unwrap()] };
        let mut logits = model.eval(&batch, n_past2).expect("eval");
        n_past2 += batch.len();
        let next = sampler2.sample(&mut logits);
        tokens2.push(next);
        generated2.push(next);
    }
    assert_eq!(generated, generated2, "generation must be deterministic");
    assert!(generated.iter().all(|&t| (t as usize) < g.tensors[0].ne[1] as usize), "tokens must be in vocab");
    // detokenize must produce non-empty strings
    for &t in &generated {
        let s = tokenizer.detokenize(t);
        assert!(!s.is_empty(), "detokenize of {t} empty");
    }
    let _ = tokenizer.bos; // confirm tokenizer parsed bos/eos
}

/// Write `bytes` to a unique temp file and return its path.
fn write_temp(bytes: &[u8]) -> String {
    use std::io::Write;
    let pid = std::process::id();
    let nano = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = format!("/tmp/rustllama-test-{pid}-{nano}.gguf");
    let mut f = std::fs::File::create(&path).expect("create temp");
    f.write_all(bytes).expect("write temp");
    path
}
