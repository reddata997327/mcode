//! `llm` — the llama-cli equivalent for this crate.
//!
//! ```text
//! llm --model <file.gguf> --prompt "…" --n-predict 64 \
//!     --temp 0.8 --top-k 40 --top-p 0.95 --threads 4
//! ```

use llm::{GgufFile, LlamaModel, Sampler, SamplerArgs, Tokenizer};
use std::time::Instant;

struct Flags {
    model: String,
    prompt: String,
    n_predict: usize,
    temp: f32,
    top_k: i32,
    top_p: f32,
    repeat_penalty: f32,
    verbose_prompt: bool,
}

impl Default for Flags {
    fn default() -> Flags {
        Flags {
            model: String::new(),
            prompt: String::new(),
            n_predict: 64,
            temp: 0.8,
            top_k: 40,
            top_p: 0.95,
            repeat_penalty: 1.1,
            verbose_prompt: false,
        }
    }
}

fn next(args: &mut std::iter::Skip<std::env::Args>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag}: missing value"))
}

fn parse() -> Result<Flags, String> {
    let mut flags = Flags::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-m" | "--model" => flags.model = next(&mut args, &arg)?,
            "-p" | "--prompt" => flags.prompt = next(&mut args, &arg)?,
            "-n" | "--n-predict" => {
                flags.n_predict = next(&mut args, &arg)?.parse().map_err(|_| "--n-predict: not a number")?
            }
            "--temp" => flags.temp = next(&mut args, &arg)?.parse().map_err(|_| "--temp: not a number")?,
            "--top-k" => flags.top_k = next(&mut args, &arg)?.parse().map_err(|_| "--top-k: not a number")?,
            "--top-p" => flags.top_p = next(&mut args, &arg)?.parse().map_err(|_| "--top-p: not a number")?,
            "--repeat-penalty" => {
                flags.repeat_penalty = next(&mut args, &arg)?.parse().map_err(|_| "--repeat-penalty: not a number")?
            }
            "-t" | "--threads" => {
                let _ = next(&mut args, &arg)?; // accepted for CLI parity: the scalar path is single-threaded
            }
            "--verbose-prompt" => flags.verbose_prompt = true,
            "-h" | "--help" => {
                println!(
                    "usage: llm --model <file.gguf> [--prompt TEXT] [--n-predict N] [--temp F] \
                     [--top-k N] [--top-p F] [--repeat-penalty F] [--threads N] [--verbose-prompt]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown flag {other:?}; try --help")),
        }
    }
    if flags.model.is_empty() {
        return Err("--model is required; try --help".into());
    }
    Ok(flags)
}

fn main() -> Result<(), String> {
    let flags = parse()?;
    eprintln!("llm: loading {}", flags.model);
    let started = Instant::now();
    let gguf = GgufFile::open(&flags.model)?;
    let model = LlamaModel::from_gguf(&gguf)?;
    eprintln!(
        "llm: model loaded in {:.2}s — {} layers, embd={}, vocab={}",
        started.elapsed().as_secs_f32(),
        model.hparams.n_layer,
        model.hparams.n_embd,
        model.hparams.n_vocab,
    );

    let tokenizer = Tokenizer::from_gguf(&gguf)?;
    let prompt_ids = tokenizer.encode(&flags.prompt, true);
    eprintln!("llm: prompt -> {} tokens", prompt_ids.len());

    if flags.verbose_prompt {
        let text: String = prompt_ids.iter().map(|token| tokenizer.detokenize(*token)).collect();
        println!("{text}");
    }

    let mut sampler = Sampler::new(SamplerArgs {
        temp: flags.temp,
        top_k: flags.top_k,
        top_p: flags.top_p,
        repeat_penalty: flags.repeat_penalty,
        repeat_last_n: 64,
    });

    // Eval the whole prompt, then generate token by token (the KV cache lives in `n_past`).
    let mut tokens = prompt_ids.clone();
    let mut n_past = 0usize;
    print!("{}", flags.prompt);
    use std::io::Write;
    let _ = std::io::stdout().flush();

    let started = Instant::now();
    for step in 0..flags.n_predict {
        let batch = if step == 0 { tokens.clone() } else { vec![*tokens.last().unwrap()] };
        let mut logits = model.eval(&batch, n_past)?;
        n_past += batch.len();
        let next = sampler.sample(&mut logits);
        tokens.push(next);
        if next == tokenizer.eos {
            break;
        }
        print!("{}", tokenizer.detokenize(next));
        let _ = std::io::stdout().flush();
    }
    let elapsed = started.elapsed().as_secs_f32();
    eprintln!(
        "\nllm: {} tokens in {elapsed:.2}s ({:.1} tok/s)",
        flags.n_predict,
        flags.n_predict as f32 / elapsed.max(1e-6),
    );
    Ok(())
}
