//! `skill` — run any skill's Rust half from the command line.
//!
//! ```text
//! skill list                       every skill and its one-line summary
//! skill ops <skill>                the operations a skill exposes
//! skill run <skill> <op> [args…]   run one, with `--flag value` arguments
//! skill path                       where the skills live on disk
//! ```

use std::process::ExitCode;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = argv.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["help"] | ["--help"] | ["-h"] => {
            print!("{}", include_str!("../README.md"));
            ExitCode::SUCCESS
        }
        ["list"] => {
            for skill in skill::all() {
                let ops: Vec<&str> = skill.ops.iter().map(|op| op.name).collect();
                println!("{:<14} {}  [{}]", skill.name, trim(skill.summary, 88), ops.join(", "));
            }
            ExitCode::SUCCESS
        }
        ["ops", name] => match skill::find(name) {
            Some(found) => {
                println!("{} — {}", found.name, found.summary);
                println!("{}", found.dir);
                for op in found.ops {
                    println!("\n  {:<12} {}", op.name, op.summary);
                    println!("  {:<12} {}", "", op.usage);
                }
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("unknown skill {name:?}; try `skill list`");
                ExitCode::FAILURE
            }
        },
        ["path"] => {
            println!("{}", skill::repo_root().join("mcode/skills").display());
            ExitCode::SUCCESS
        }
        ["run", name, op, rest @ ..] => {
            let directory = std::env::var("SKILL_DIR").unwrap_or_else(|_| ".".into());
            let args: Vec<String> = rest.iter().map(|word| (*word).to_string()).collect();
            match skill::run(name, op, args, &directory) {
                Ok(out) => {
                    println!("{out}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: skill list | skill ops <skill> | skill run <skill> <op> [args…] | skill path");
            ExitCode::FAILURE
        }
    }
}

fn trim(text: &str, width: usize) -> String {
    if text.len() <= width {
        return text.to_string();
    }
    let mut cut = width;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}…", &text[..cut])
}
