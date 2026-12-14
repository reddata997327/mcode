//! `run -f` inlines text in the prompt and attaches other files as data URLs.

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mcode_util::path::Flavor;

const ATTACH_FILE_MAX_BYTES: u64 = 10 * 1024 * 1024;

/// What the prompt gets for one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prepared {
    /// `<file name="…">` and the content, appended to the prompt text.
    Text(String),
    /// A `files` attachment: the data URL and the file name.
    Attachment { uri: String, name: String },
}

/// Reads `input`, relative to `root`. The errors are the TS messages.
pub fn prepare(input: &str, root: &Path) -> Result<Prepared, String> {
    let file = resolve(Flavor::NATIVE, root, input);
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    // A FIFO must reach the regular-file check without waiting for a writer.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);
    let mut handle = options
        .open(&file)
        .map_err(|_| format!("File not found: {input}"))?;
    let metadata = handle
        .metadata()
        .map_err(|_| format!("File not found: {input}"))?;
    if !metadata.is_file() || metadata.len() > ATTACH_FILE_MAX_BYTES {
        return Err(format!(
            "Cannot attach a directory, special file, or file larger than 10 MiB: {input}"
        ));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    // At most the size `stat` reported, as the TS read loop does.
    (&mut handle)
        .take(metadata.len())
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    let name = file
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(classify(&file.to_string_lossy(), name, bytes))
}

fn classify(path: &str, name: String, bytes: Vec<u8>) -> Prepared {
    let detected = mime_type(path);
    // Valid UTF-8 is exactly what survives `Buffer.toString` and back unchanged.
    let mime = if detected.starts_with("image/") || detected == "application/pdf" {
        detected
    } else if !is_binary(&bytes) && std::str::from_utf8(&bytes).is_ok() {
        "text/plain"
    } else {
        detected
    };
    // Any `text/plain` file goes inline, decoded with replacement characters when it is not UTF-8.
    if mime == "text/plain" {
        let text = String::from_utf8_lossy(&bytes);
        return Prepared::Text(format!("<file name=\"{name}\">\n{text}\n</file>"));
    }
    Prepared::Attachment {
        uri: format!("data:{mime};base64,{}", STANDARD.encode(&bytes)),
        name,
    }
}

/// `path.resolve(root, input)`: absolute, with `.` and `..` resolved lexically. POSIX folds `Path` components, so a
/// directory name that is not UTF-8 keeps its bytes.
fn resolve(flavor: Flavor, root: &Path, input: &str) -> PathBuf {
    if flavor == Flavor::Windows {
        return PathBuf::from(flavor.resolve(&["\\", &root.to_string_lossy(), input]));
    }
    let mut out = PathBuf::from("/");
    for part in root.join(input).components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(part) => out.push(part),
            _ => {}
        }
    }
    out
}

/// `FSUtil.mimeType`: `mime-types`' `lookup`, else `application/octet-stream`.
pub fn mime_type(path: &str) -> &'static str {
    mcode_util::mime::mime_type(path)
}

fn is_binary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    if bytes.contains(&0) {
        return true;
    }
    let control = bytes
        .iter()
        .filter(|byte| **byte < 9 || (**byte > 13 && **byte < 32))
        .count();
    control as f64 / bytes.len() as f64 > 0.3
}
