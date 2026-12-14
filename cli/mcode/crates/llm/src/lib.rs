//! `llm` — a pure-Rust llama.cpp, in one crate.
//!
//! A faithful port of the parts of llama.cpp/ggml a CPU inference loop needs, with no C and no
//! dependencies:
//!
//! * `gguf`   — GGUF v3 reader/writer (`ggml/src/gguf.cpp`)
//! * `quants` — Q4_0/Q4_1/Q5_0/Q5_1/Q8_0/Q2_K…Q6_K block layouts and `dequantize_row`
//! * `tensor` — the ggml ops the forward pass uses: matmul, rmsnorm, rope, softmax, silu, scale, cpy
//! * `model`  — the LLaMA definition and its forward pass
//! * `common` — the BPE tokenizer and the sampler (greedy, temperature, top-k, top-p, repeat penalty)
//!
//! ```text
//! llm --model model.gguf --prompt "Once upon a time" --n-predict 64
//! ```

pub mod common;
pub mod gguf;
pub mod half;
pub mod model;
pub mod quants;
pub mod tensor;

pub use common::{Sampler, SamplerArgs, Tokenizer};
pub use gguf::{write_gguf, GgmlType, GgufFile, GgufValue, WVal, WTensor};
pub use model::LlamaModel;

/// The version of the port this crate implements.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
