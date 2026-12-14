fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = mcode_server::serve_from_cli_args(args) {
        // never panic on a closed stderr: report the best we can, then fail with a code
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), "mcode-server: {e}");
        std::process::exit(1);
    }
}
