//! Formats error reports for script plugins: one-line escaped text cut to the mailbox limit, with stack tracebacks
//! cut to the first and last ten frames.

const FRAMES: usize = 10;

/// Formats plugin `id`'s error `message` and `frames` into the mailbox report layout, skipping the middle past
/// `2 * FRAMES` frames.
pub(crate) fn format<'a>(
    id: &str,
    message: &str,
    frames: impl IntoIterator<Item = &'a str>,
) -> String {
    let mut frames: Vec<String> = frames
        .into_iter()
        .map(|frame| plain(frame, crate::mailbox::REPORT))
        .collect();
    if frames.len() > 2 * FRAMES {
        let skipped = frames.len() - 2 * FRAMES;
        frames.splice(
            FRAMES..frames.len() - FRAMES,
            [format!("... ({skipped} frames)")],
        );
    }
    let message = plain(message, crate::mailbox::REPORT);
    if frames.is_empty() {
        return format!("{id}: {message}");
    }
    format!(
        "{id}: {message}\nstack traceback:\n\t{}",
        frames.join("\n\t")
    )
}

fn plain(text: &str, most: usize) -> String {
    let end = |s: &str| {
        (0..=most.min(s.len()))
            .rev()
            .find(|&i| s.is_char_boundary(i))
            .unwrap_or(0)
    };
    let raw = &text[..end(text)];
    let mut escaped = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() {
            escaped.extend(ch.escape_default());
        } else {
            escaped.push(ch);
        }
    }
    if escaped.len() <= most && raw.len() == text.len() {
        return escaped;
    }
    format!("{}... ({} bytes)", &escaped[..end(&escaped)], text.len())
}
