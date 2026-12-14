use crate::audio;
use crate::tools;

/// Entry dispatch for every CLI invocation.
pub fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        None => {
            print_help();
            Ok(())
        }
        Some("--version" | "-V" | "version") => {
            println!("ffrust {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--help" | "-h" | "help") => {
            print_help();
            Ok(())
        }
        Some("tools") => {
            let openai = args.iter().any(|a| a == "--openai");
            print_tools(openai);
            Ok(())
        }
        Some("call") => {
            let rest = &args[1..];
            if rest.len() < 2 {
                return Err("usage: ffrust call <tool> '<json-args>'".into());
            }
            let name = rest[0].as_str();
            let raw = rest[1..].join(" ");
            let parsed: serde_json::Value =
                serde_json::from_str(&raw).map_err(|e| format!("invalid JSON arguments: {e}"))?;
            let out = audio::call(name, parsed)?;
            println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
            Ok(())
        }
        Some(other) => Err(format!("unknown command '{other}' (run 'ffrust --help')")),
    }
}

fn print_help() {
    println!(
        "ffrust {} - pure-Rust audio toolkit (decode, edit, convert, visualize)

USAGE:
  ffrust call <tool> '<json>'     Run one tool
  ffrust tools [--openai]         List tools; --openai prints OpenAI function-calling JSON
  ffrust --version                Print version
  ffrust --help                   Show this help

TOOLS:
  audio_probe  audio_convert  audio_trim  audio_resample  audio_volume
  audio_fade  audio_waveform  audio_silence_detect  audio_concat

Run 'ffrust tools' for the descriptions and JSON schemas.",
        env!("CARGO_PKG_VERSION")
    );
}

fn print_tools(openai: bool) {
    let registry = tools::registry();
    if openai {
        let arr: Vec<serde_json::Value> = registry
            .iter()
            .map(|t| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": format!("ffrust_{}", t.name),
                        "description": t.description,
                        "parameters": t.schema,
                    }
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&arr).unwrap_or_else(|_| "[]".into())
        );
    } else {
        for t in &registry {
            println!("=== {} ===", t.name);
            println!("{}", t.description);
            println!(
                "schema: {}",
                serde_json::to_string(&t.schema).unwrap_or_default()
            );
            println!();
        }
    }
}
