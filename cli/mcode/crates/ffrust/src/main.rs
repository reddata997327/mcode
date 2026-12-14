mod audio;
mod cli;
mod tools;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match cli::run(&args) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("ffrust: error: {error}");
            1
        }
    };
    std::process::exit(code);
}
