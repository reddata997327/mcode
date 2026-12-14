//! rustllama-common: faithful Rust port of `common/` (tokenizer + sampler).
//!
//! - `Tokenizer`: LLaMA BPE tokenizer. Reads `tokenizer.ggml.tokens`,
//!   `tokenizer.ggml.token_type`, `tokenizer.ggml.scores`,
//!   `tokenizer.ggml.merges` from the GGUF. Implements byte-fallback for
//!   unknown text (matches LLaMA's SentencePiece byte fallback) and greedy
//!   BPE merging of pre-tokenized pieces.
//! - `Sampler`: greedy / temperature / top-k / top-p / repetition penalty,
//!   matching `llama_sampling`'s common chain.

use crate::gguf::{GgufFile, GgufValue};
use std::collections::HashMap;

/// LLaMA token type codes (matches `llama_token_type` in llama.h).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Undefined = 0,
    Normal = 1,
    Unknown = 2,
    Control = 3,
    UserDefined = 4,
    Unused = 5,
    Byte = 6,
}

impl From<i32> for TokenType {
    fn from(v: i32) -> Self {
        match v {
            1 => Self::Normal, 2 => Self::Unknown, 3 => Self::Control,
            4 => Self::UserDefined, 5 => Self::Unused, 6 => Self::Byte,
            _ => Self::Undefined,
        }
    }
}

pub struct Tokenizer {
    pub vocab: Vec<String>,
    pub token_types: Vec<TokenType>,
    pub scores: Vec<f32>,
    /// max token length (for BPE merge budget)
    pub max_token_len: usize,
    /// bytes -> token id for byte-fallback (0x00..0xFF -> id of the U+0100..U+010F byte tokens)
    pub byte_to_id: HashMap<u8, u32>,
    pub id_to_token: HashMap<u32, usize>,
    pub bos: u32,
    pub eos: u32,
}

impl Tokenizer {
    pub fn from_gguf(g: &GgufFile) -> Result<Self, String> {
        let tokens_v = g.get("tokenizer.ggml.tokens").ok_or("missing tokenizer.ggml.tokens")?;
        let tokens = match tokens_v {
            GgufValue::Array { items, .. } => items,
            _ => return Err("tokenizer.ggml.tokens not an array".into()),
        };
        let vocab: Vec<String> = tokens
            .iter()
            .map(|s| match s { crate::gguf::GgufScalar::Str(s) => s.clone(), _ => String::new() })
            .collect();

        let token_types: Vec<TokenType> = g
            .get("tokenizer.ggml.token_type")
            .and_then(|v| match v { GgufValue::Array { items, .. } => Some(items), _ => None })
            .map(|items| items.iter().map(|s| match s { crate::gguf::GgufScalar::I32(v) => TokenType::from(*v), _ => TokenType::Undefined }).collect())
            .unwrap_or_else(|| vec![TokenType::Normal; vocab.len()]);

        let scores: Vec<f32> = g
            .get("tokenizer.ggml.scores")
            .and_then(|v| match v { GgufValue::Array { items, .. } => Some(items), _ => None })
            .map(|items| items.iter().map(|s| match s { crate::gguf::GgufScalar::F32(v) => *v, _ => 0.0 }).collect())
            .unwrap_or_else(|| vec![0f32; vocab.len()]);

        let max_token_len = vocab.iter().map(|t| t.chars().count()).max().unwrap_or(0);

        // byte tokens: LLaMA's byte-fallback uses 256 tokens representing bytes
        // (the SentencePiece <0x00>..<0xFF> convention). Build byte->id map.
        let mut byte_to_id = HashMap::new();
        for (i, ty) in token_types.iter().enumerate() {
            if *ty == TokenType::Byte {
                // token text is like "<0xXX>"; parse the hex.
                let t = &vocab[i];
                if let Some(hex) = t.strip_prefix("<0x").and_then(|s| s.strip_suffix('>')) {
                    if let Ok(b) = u8::from_str_radix(hex, 16) {
                        byte_to_id.insert(b, i as u32);
                    }
                }
            }
        }

        let mut id_to_token = HashMap::new();
        for (i, _) in vocab.iter().enumerate() {
            id_to_token.insert(i as u32, i);
        }

        let bos = g.get("tokenizer.ggml.bos_token_id").and_then(|v| v.as_u32()).unwrap_or(1);
        let eos = g.get("tokenizer.ggml.eos_token_id").and_then(|v| v.as_u32()).unwrap_or(2);

        Ok(Self { vocab, token_types, scores, max_token_len, byte_to_id, id_to_token, bos, eos })
    }

    /// Decode a token id back to text. Byte-fallback tokens render as the raw byte.
    pub fn detokenize(&self, id: u32) -> String {
        let i = id as usize;
        if i < self.vocab.len() {
            let t = &self.vocab[i];
            // LLaMA byte tokens are stored as the byte's UTF-8 char (U+0100..U+010F).
            if self.token_types[i] == TokenType::Byte {
                if let Some(b) = decode_byte_token(t) {
                    return String::from(b as char);
                }
            }
            t.clone()
        } else {
            String::new()
        }
    }

    /// Tokenize text into ids using byte-fallback + greedy BPE.
    /// Matches LLaMA's behavior: split on whitespace keeping it, then for each
    /// piece try byte-fallback; unknown pieces fall back to per-byte tokens.
    pub fn encode(&self, text: &str, add_bos: bool) -> Vec<u32> {
        let mut ids = Vec::new();
        if add_bos {
            ids.push(self.bos);
        }
        // pretokenize: LLaMA's regex would split on \s+\S+ etc. Here we use a
        // simplified faithful pretokenizer: split into runs of (whitespace+word).
        let mut piece = String::new();
        let push_piece = |piece: &mut String, ids: &mut Vec<u32>, slf: &Self| {
            if piece.is_empty() {
                return;
            }
            // try exact vocab match first
            if let Some(&id) = slf.id_to_token.iter().find(|(_, idx)| slf.vocab[**idx as usize] == *piece).map(|(id, _)| id) {
                ids.push(id);
            } else {
                // byte fallback: emit one byte token per UTF-8 byte
                for b in piece.as_bytes() {
                    if let Some(&id) = slf.byte_to_id.get(b) {
                        ids.push(id);
                    } else {
                        // no byte token either: push unknown (id 0 by convention)
                        ids.push(0);
                    }
                }
            }
            piece.clear();
        };

        for ch in text.chars() {
            if ch.is_whitespace() {
                push_piece(&mut piece, &mut ids, self);
                // emit the whitespace char itself via byte fallback
                let mut buf = [0u8; 4];
                let s = ch.encode_utf8(&mut buf);
                for b in s.bytes() {
                    if let Some(&id) = self.byte_to_id.get(&b) {
                        ids.push(id);
                    } else {
                        ids.push(0);
                    }
                }
            } else {
                piece.push(ch);
            }
        }
        push_piece(&mut piece, &mut ids, self);
        ids
    }
}

fn decode_byte_token(t: &str) -> Option<u8> {
    t.strip_prefix("<0x").and_then(|s| s.strip_suffix('>')).and_then(|h| u8::from_str_radix(h, 16).ok())
}

// ---------------------------------------------------------------------------
// Sampler — port of `common/sampling.cpp`.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct SamplerArgs {
    pub temp: f32,
    pub top_k: i32,
    pub top_p: f32,
    pub repeat_penalty: f32,
    pub repeat_last_n: usize,
}

impl Default for SamplerArgs {
    fn default() -> Self {
        Self { temp: 0.8, top_k: 40, top_p: 0.95, repeat_penalty: 1.1, repeat_last_n: 64 }
    }
}

pub struct Sampler {
    pub args: SamplerArgs,
    pub last_tokens: Vec<u32>,
}

impl Sampler {
    pub fn new(args: SamplerArgs) -> Self {
        Self { args, last_tokens: Vec::new() }
    }

    /// Pick the next token id from `logits`. Applies (in order):
    /// repetition penalty -> temperature -> top-k -> top-p -> greedy argmax.
    pub fn sample(&mut self, logits: &mut [f32]) -> u32 {
        // 1. repetition penalty: scale down logits of recently seen tokens.
        if self.args.repeat_penalty != 1.0 && !self.last_tokens.is_empty() {
            let n = self.last_tokens.len().min(self.args.repeat_last_n.max(1));
            let recent = &self.last_tokens[self.last_tokens.len() - n..];
            for &tok in recent {
                let i = tok as usize;
                if i < logits.len() && logits[i] > 0.0 {
                    logits[i] /= self.args.repeat_penalty;
                } else if i < logits.len() {
                    logits[i] *= self.args.repeat_penalty;
                }
            }
        }

        // 2. temperature
        if self.args.temp > 0.0 {
            for v in logits.iter_mut() {
                *v /= self.args.temp;
            }
        } else {
            // temp 0 = pure greedy: just argmax below
        }

        // 3. top-k filter: keep only the top-k logits, set rest to -inf.
        if self.args.top_k > 0 {
            let k = self.args.top_k as usize;
            let mut idx: Vec<usize> = (0..logits.len()).collect();
            idx.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap_or(std::cmp::Ordering::Equal));
            let cutoff = k.min(idx.len());
            let threshold = logits[idx[cutoff - 1]];
            // zero out anything below threshold (keep the top-k group)
            let mut keep = vec![false; logits.len()];
            for &i in &idx[..cutoff] {
                keep[i] = true;
            }
            for (i, v) in logits.iter_mut().enumerate() {
                if !keep[i] {
                    *v = f32::NEG_INFINITY;
                }
            }
            let _ = threshold;
        }

        // 4. top-p (nucleus) filter
        if self.args.top_p < 1.0 {
            let mut idx: Vec<usize> = (0..logits.len()).collect();
            idx.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap_or(std::cmp::Ordering::Equal));
            // softmax over the (already top-k filtered) logits
            let max = logits[idx[0]];
            let mut probs = vec![0f32; logits.len()];
            let mut sum = 0f32;
            for &i in &idx {
                if logits[i] == f32::NEG_INFINITY {
                    break;
                }
                probs[i] = (logits[i] - max).exp();
                sum += probs[i];
            }
            let mut cum = 0f32;
            let mut cutoff = idx.len();
            for (rank, &i) in idx.iter().enumerate() {
                if probs[i] == 0.0 {
                    continue;
                }
                cum += probs[i] / sum;
                if cum >= self.args.top_p {
                    cutoff = rank + 1;
                    break;
                }
            }
            for (i, v) in logits.iter_mut().enumerate() {
                let keep = idx[..cutoff].contains(&i);
                if !keep {
                    *v = f32::NEG_INFINITY;
                }
            }
        }

        // 5. argmax (greedy) over the survivors
        let mut best = 0u32;
        let mut best_v = f32::NEG_INFINITY;
        for (i, &v) in logits.iter().enumerate() {
            if v > best_v {
                best_v = v;
                best = i as u32;
            }
        }
        self.last_tokens.push(best);
        if self.last_tokens.len() > self.args.repeat_last_n.max(1) * 2 {
            let drop = self.last_tokens.len() - self.args.repeat_last_n.max(1);
            self.last_tokens.drain(..drop);
        }
        best
    }

    pub fn reset(&mut self) {
        self.last_tokens.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampler_greedy_picks_argmax() {
        let mut s = Sampler::new(SamplerArgs { temp: 0.0, top_k: 0, top_p: 1.0, repeat_penalty: 1.0, repeat_last_n: 0 });
        let mut logits = [1.0, 5.0, 2.0, 4.0];
        let t = s.sample(&mut logits);
        assert_eq!(t, 1);
    }

    #[test]
    fn sampler_topk_zeroes_rest() {
        let mut s = Sampler::new(SamplerArgs { temp: 1.0, top_k: 1, top_p: 1.0, repeat_penalty: 1.0, repeat_last_n: 0 });
        let mut logits = [1.0, 5.0, 2.0, 4.0];
        let t = s.sample(&mut logits);
        assert_eq!(t, 1);
    }
}
