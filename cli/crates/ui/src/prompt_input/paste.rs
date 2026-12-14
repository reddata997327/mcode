use base64::Engine;
use romatui::input::decode_paste_bytes;
use romatui::native::ClipboardOutcome;

/// The clipboard as `clipboard.read` returns it.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Base64 image data.
    Image {
        mime: String,
        data: String,
    },
    Text(String),
}

/// `clipboard.read`: PNG as base64, text decoded (nothing for empty text); failed, timed-out, unsupported, and
/// oversized reads are errors.
pub fn content(outcome: ClipboardOutcome) -> Result<Option<Content>, String> {
    match outcome {
        ClipboardOutcome::Read { mime_type, data } => match mime_type.as_str() {
            "image/png" => Ok(Some(Content::Image {
                data: base64::engine::general_purpose::STANDARD.encode(&data),
                mime: mime_type,
            })),
            "text/plain" if data.is_empty() => Ok(None),
            "text/plain" => Ok(Some(Content::Text(decode_paste_bytes(&data)))),
            other => Err(format!("Unexpected clipboard MIME type: {other}")),
        },
        ClipboardOutcome::Failed { message, .. } => Err(message),
        ClipboardOutcome::TimedOut => Err("Clipboard read timed out".to_owned()),
        ClipboardOutcome::Unsupported => {
            Err("Clipboard read is not supported on this system".to_owned())
        }
        ClipboardOutcome::LimitExceeded => {
            Err("Clipboard content exceeded configured read or image conversion limits".to_owned())
        }
        _ => Ok(None),
    }
}
