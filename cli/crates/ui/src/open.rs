//! Platform launcher for URLs and paths.

use base64::Engine;
use std::process::Command;

/// `openUrl`'s check: the normalized `href` of an http or https link, or the error to show. Check a URL with this
/// before [`command`], which also starts programs and opens files.
pub fn web_url(input: &str) -> Result<String, String> {
    match mcode_api_types::js::parse_url(input) {
        Err(error @ mcode_api_types::js::UrlError::NonAsciiHost(_)) => Err(error.to_string()),
        url => url
            .ok()
            .filter(|url| matches!(url.scheme(), "http" | "https"))
            .map(String::from)
            .ok_or_else(|| {
                format!("Only http and https links can be opened in the browser: {input}")
            }),
    }
}

/// A command that opens `target` in the system's default app. The caller sets stdio and spawns it.
pub fn command(target: &str) -> Command {
    let system_root = std::env::var("SYSTEMROOT")
        .or_else(|_| std::env::var("windir"))
        .ok();
    let (program, args) = opener(std::env::consts::OS, target, system_root.as_deref());
    let mut command = Command::new(program);
    // `open` detaches `xdg-open`, so a browser it starts does not stop with this client's group on Ctrl+Z.
    #[cfg(all(unix, not(target_os = "macos")))]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command.args(args);
    command
}

/// The program and arguments for `os`. On Windows, `open` runs PowerShell's `Start` on the target, single-quoted and
/// Base64-encoded, so no shell parses `&`, `|`, `^` or `%VAR%` in it.
fn opener(os: &str, target: &str, system_root: Option<&str>) -> (String, Vec<String>) {
    match os {
        "macos" => ("open".to_owned(), vec![target.to_owned()]),
        "windows" => {
            // `powerShellPath` and `executePowerShell` of `powershell-utils`.
            let root = system_root.unwrap_or(r"C:\Windows");
            // `escapeArgument`: PowerShell ends a single-quoted string at any of these quotes, so double each.
            let quoted: String = target
                .chars()
                .flat_map(|ch| match ch {
                    '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' => vec![ch, ch],
                    _ => vec![ch],
                })
                .collect();
            let script = format!("$ProgressPreference = 'SilentlyContinue'; Start '{quoted}'");
            let utf16: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
            let encoded = base64::engine::general_purpose::STANDARD.encode(utf16);
            let args = [
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-EncodedCommand",
            ];
            let mut args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
            args.push(encoded);
            (
                format!(r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe"),
                args,
            )
        }
        _ => ("xdg-open".to_owned(), vec![target.to_owned()]),
    }
}
