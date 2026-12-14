//! `roma.gguf` — the agent's brain as a real GGUF file.
//!
//! Written with the `llm` crate's GGUF writer, read back with the same crate's parser. Two halves:
//!
//! * **knowledge** — metadata: the fingerprint, the time, the tool/skill/source name lists and the
//!   text chunks the brain is made of.
//! * **index** — one F32 tensor, `roma.embeddings`, shape `[DIM, chunks]`: the hashed bag-of-words
//!   vector of every chunk, L2-normalised. Retrieval is a dot product, so `roma ask` answers from
//!   the same file the rest of the tree can read.
//!
//! A tiny, valid LLaMA-shaped head is included too (32-token vocab, 32-wide embeddings, one block),
//! so `llm --model roma/roma.gguf` loads it rather than failing on missing hyperparameters. The
//! agent's decisions come from the index and the planner, not from those untrained weights.

use std::path::Path;

use llm::{GgmlType, GgufFile, WVal, WTensor};

/// Width of the hashed embedding. 256 keeps a 5,000-chunk brain under 6 MB.
pub const DIM: usize = 256;

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn tokenise(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' || ch == '.' || ch == '/' {
            word.extend(ch.to_lowercase());
        } else if !word.is_empty() {
            out.push(std::mem::take(&mut word));
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

/// A hashed bag of unigrams and bigrams, L2-normalised.
pub fn embed(text: &str) -> Vec<f32> {
    let mut vector = vec![0f32; DIM];
    let words = tokenise(text);
    for word in &words {
        let hash = fnv1a(word.as_bytes());
        let index = (hash >> 16) as usize % DIM;
        let sign = if hash & 1 == 0 { 1.0 } else { -1.0 };
        vector[index] += sign;
    }
    for pair in words.windows(2) {
        let hash = fnv1a(format!("{} {}", pair[0], pair[1]).as_bytes());
        let index = (hash >> 16) as usize % DIM;
        let sign = if hash & 2 == 0 { 0.5 } else { -0.5 };
        vector[index] += sign;
    }
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 0.0 {
        for value in &mut vector {
            *value /= norm;
        }
    }
    vector
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    a[..n].iter().zip(&b[..n]).map(|(x, y)| x * y).sum()
}

pub struct Brain {
    pub chunks: Vec<String>,
    pub chunk_sources: Vec<String>,
    pub vectors: Vec<Vec<f32>>,
}

pub struct Meta {
    pub fingerprint: String,
    pub built: u64,
    pub skills: Vec<String>,
    pub tools: Vec<String>,
    pub sources: Vec<Vec<String>>,
    pub extensions: Vec<String>,
    pub sections: Vec<String>,
}

const VOCAB: [&str; 32] = [
    "<unk>", "<s>", "</s>", "the", "a", "to", "of", "and", "in", "is", "it", "you", "that", "for", "on", "with",
    "run", "task", "tool", "skill", "roma", "mcode", "server", "data", "file", "plan", "step", "then", "if",
    "fail", "next", "done",
];

fn zeros(n: usize) -> Vec<u8> {
    vec![0u8; n * 4]
}

fn tensor(name: &str, ne: Vec<i64>) -> WTensor {
    let count: usize = ne.iter().map(|n| *n as usize).product();
    WTensor { name: name.to_string(), ne, ty: GgmlType::F32, data: zeros(count) }
}

/// Write the brain. Returns the byte length.
pub fn write(path: &Path, meta: &Meta, brain: &Brain) -> Result<usize, String> {
    let mut kvs: Vec<(String, WVal)> = vec![
        ("general.architecture".into(), WVal::Str("llama".into())),
        ("general.name".into(), WVal::Str("roma".into())),
        ("general.alignment".into(), WVal::U32(32)),
        ("llama.context_length".into(), WVal::U32(2048)),
        ("llama.embedding_length".into(), WVal::U32(32)),
        ("llama.block_count".into(), WVal::U32(1)),
        ("llama.feed_forward_length".into(), WVal::U32(64)),
        ("llama.attention.head_count".into(), WVal::U32(4)),
        ("llama.attention.head_count_kv".into(), WVal::U32(4)),
        ("llama.attention.layer_norm_rms_epsilon".into(), WVal::F32(1e-5)),
        ("llama.vocab_size".into(), WVal::U32(VOCAB.len() as u32)),
        ("tokenizer.ggml.model".into(), WVal::Str("llama".into())),
        ("tokenizer.ggml.tokens".into(), WVal::ArrayStr(VOCAB.iter().map(|t| t.to_string()).collect())),
        ("tokenizer.ggml.eos_token_id".into(), WVal::U32(2)),
        ("tokenizer.ggml.bos_token_id".into(), WVal::U32(1)),
        ("roma.version".into(), WVal::Str(env!("CARGO_PKG_VERSION").into())),
        ("roma.fingerprint".into(), WVal::Str(meta.fingerprint.clone())),
        ("roma.built".into(), WVal::U32(meta.built as u32)),
        ("roma.dim".into(), WVal::U32(DIM as u32)),
        ("roma.chunks".into(), WVal::ArrayStr(brain.chunks.clone())),
        ("roma.chunk_sources".into(), WVal::ArrayStr(brain.chunk_sources.clone())),
        ("roma.sections".into(), WVal::ArrayStr(meta.sections.clone())),
        ("roma.skills".into(), WVal::ArrayStr(meta.skills.clone())),
        ("roma.tools".into(), WVal::ArrayStr(meta.tools.clone())),
        ("roma.extensions".into(), WVal::ArrayStr(meta.extensions.clone())),
        (
            "roma.sources".into(),
            WVal::ArrayStr(meta.sources.iter().map(|s| s.join(" | ")).collect()),
        ),
    ];
    kvs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut tensors: Vec<WTensor> = Vec::new();
    if !brain.vectors.is_empty() {
        let mut data = Vec::with_capacity(brain.vectors.len() * DIM * 4);
        for vector in &brain.vectors {
            for value in vector.iter().take(DIM) {
                data.extend_from_slice(&value.to_le_bytes());
            }
        }
        tensors.push(WTensor {
            name: "roma.embeddings".into(),
            ne: vec![DIM as i64, brain.vectors.len() as i64],
            ty: GgmlType::F32,
            data,
        });
    }

    // the loadable stub head
    for (name, ne) in [
        ("token_embd.weight", vec![32, 32]),
        ("output_norm.weight", vec![32]),
        ("output.weight", vec![32, 32]),
        ("blk.0.attn_norm.weight", vec![32]),
        ("blk.0.attn_q.weight", vec![32, 32]),
        ("blk.0.attn_k.weight", vec![32, 32]),
        ("blk.0.attn_v.weight", vec![32, 32]),
        ("blk.0.attn_output.weight", vec![32, 32]),
        ("blk.0.ffn_norm.weight", vec![32]),
        ("blk.0.ffn_gate.weight", vec![32, 64]),
        ("blk.0.ffn_up.weight", vec![32, 64]),
        ("blk.0.ffn_down.weight", vec![64, 32]),
    ] {
        tensors.push(tensor(name, ne));
    }

    let bytes = llm::write_gguf(&kvs, &tensors, Some(32));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    std::fs::write(path, &bytes).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(bytes.len())
}

pub struct Loaded {
    pub fingerprint: String,
    pub built: u64,
    pub chunks: Vec<String>,
    pub chunk_sources: Vec<String>,
    pub vectors: Vec<Vec<f32>>,
    pub skills: Vec<String>,
    pub tools: Vec<String>,
    pub sources: Vec<String>,
    pub extensions: Vec<String>,
}

pub fn read(path: &Path) -> Result<Loaded, String> {
    let file = GgufFile::open(path)?;
    let strings = |key: &str| -> Vec<String> {
        file.get(key).and_then(llm::GgufValue::as_array_of_str).unwrap_or_default()
    };
    let chunks = strings("roma.chunks");
    let chunk_sources = strings("roma.chunk_sources");
    let mut vectors = Vec::new();
    if let Some(info) = file.tensors.iter().find(|t| t.name == "roma.embeddings") {
        let bytes = file.tensor_bytes(info);
        let count = info.ne.iter().map(|n| *n as usize).product::<usize>();
        if count == chunks.len() * DIM && bytes.len() >= count * 4 {
            for chunk in 0..chunks.len() {
                let mut vector = Vec::with_capacity(DIM);
                for index in 0..DIM {
                    let at = (chunk * DIM + index) * 4;
                    vector.push(f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]));
                }
                vectors.push(vector);
            }
        }
    }
    Ok(Loaded {
        fingerprint: file.get("roma.fingerprint").map(|v| v.as_str().unwrap_or("").to_string()).unwrap_or_default(),
        built: file.get("roma.built").and_then(|v| v.as_u32()).map(u64::from).unwrap_or(0),
        chunks,
        chunk_sources,
        vectors,
        skills: strings("roma.skills"),
        tools: strings("roma.tools"),
        sources: strings("roma.sources"),
        extensions: strings("roma.extensions"),
    })
}

/// Whether `name` carries `word` as a whole token (`docs` is not `docx`, `writer` is not `write`).
fn name_has(name: &str, word: &str) -> bool {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token == word)
}

/// The bolded name of a catalog entry (`## skills\n- **telnyx** — …`), lowercased.
fn chunk_name(text: &str) -> Option<String> {
    let line = text.lines().nth(1)?.trim();
    let rest = line.strip_prefix("- **")?;
    Some(rest.split("**").next().unwrap_or("").to_lowercase())
}

/// Top `k` chunks for `query`, by cosine similarity. Falls back to keyword overlap when the file
/// carries no index (an old brain).
pub fn search(loaded: &Loaded, query: &str, k: usize) -> Vec<(usize, f32)> {
    let words: Vec<String> = tokenise(query)
        .into_iter()
        .filter(|word| word.len() > 2 && !matches!(word.as_str(), "the" | "and" | "for" | "all" | "how" | "what" | "with" | "from" | "into" | "does"))
        .collect();
    if loaded.vectors.len() == loaded.chunks.len() && !loaded.vectors.is_empty() {
        let query_vector = embed(query);
        // Document frequency per query word: `telnyx` appears in one chunk, `voice` in dozens. A flat
        // hit count treats them as equal, so a query about Telnyx ranked a generic voice-agent entry
        // first. The weight is capped so a typo never dominates.
        let total = loaded.chunks.len().max(1) as f32;
        let mut df = vec![0.0f32; words.len()];
        for chunk in &loaded.chunks {
            let lower = chunk.to_lowercase();
            for (slot, word) in df.iter_mut().zip(&words) {
                if lower.contains(word.as_str()) {
                    *slot += 1.0;
                }
            }
        }
        let idf: Vec<f32> = df.iter().map(|count| (1.0 + total / (1.0 + count)).ln().min(6.0)).collect();
        let idf_total: f32 = idf.iter().sum::<f32>().max(1.0);
        let mut scored: Vec<(usize, f32)> = loaded
            .vectors
            .iter()
            .enumerate()
            .map(|(index, vector)| {
                let cosine = cosine(&query_vector, vector);
                let text = loaded.chunks.get(index).map(|c| c.to_lowercase()).unwrap_or_default();
                let hits: f32 = words
                    .iter()
                    .zip(&idf)
                    .filter(|(word, _)| text.contains(word.as_str()))
                    .map(|(_, weight)| *weight)
                    .sum();
                // The entry's own name (`- **telnyx**`) matching a *rare* query word is a stronger
                // signal than any amount of prose around it. The match is on whole tokens
                // (`write` must not score `writer`) and the rarity check keeps a common word like
                // `container` from promoting every docker entry.
                let bonus = chunk_name(&text)
                    .map(|name| {
                        let named: f32 = words
                            .iter()
                            .zip(&idf)
                            .filter(|(word, weight)| **weight > 3.5 && name_has(&name, word))
                            .map(|(_, weight)| *weight)
                            .sum();
                        if named > 0.0 { 0.6 } else { 0.0 }
                    })
                    .unwrap_or(0.0);
                (index, cosine + 0.5 * hits / idf_total + bonus)
            })
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(k);
        return scored;
    }
    let words = tokenise(query);
    let mut scored: Vec<(usize, f32)> = loaded
        .chunks
        .iter()
        .enumerate()
        .map(|(index, chunk)| {
            let lower = chunk.to_lowercase();
            let hits = words.iter().filter(|word| lower.contains(word.as_str())).count() as f32;
            (index, hits)
        })
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(k);
    scored
}
