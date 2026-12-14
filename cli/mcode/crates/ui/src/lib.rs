//! UI kit on romatui: themes, keymap, dialogs, and content widgets.

pub mod activity_calendar;
pub mod alert;
pub mod bind;
pub mod code;
pub mod confirm;
pub mod dialog;
pub mod diff;
pub mod form;
pub mod fuzzy;
pub mod grammars;
pub mod help;
pub mod keymap;
pub mod locale;
pub mod markdown;
pub mod motion;
pub mod open;
pub mod palette;
pub mod path;
pub mod permission;
pub mod prompt;
pub mod prompt_input;
pub mod qr;
pub mod root;
pub mod scroll;
pub mod select;
pub mod theme;
pub mod toast;
pub mod tool_info;

use romatui::prelude::MousePointer;

/// Show a hand pointer only over actionable elements.
pub fn click_pointer(clickable: bool) -> MousePointer {
    if clickable {
        MousePointer::POINTER
    } else {
        MousePointer::DEFAULT
    }
}

/// A terminal title with each run of C0 and C1 control characters replaced by one space (`setTerminalTitle`), so a
/// session title with a newline cannot break the escape sequence, and cut to the [`TITLE_BYTES`] RomaTui takes on a
/// character boundary.
pub fn terminal_title(title: &str) -> String {
    let mut out = terminal_title_uncut(title);
    out.truncate(out.floor_char_boundary(TITLE_BYTES));
    out
}

/// The longest title RomaTui sends, in UTF-8 bytes: its sequence `ESC ] 0 ; <title> BEL` fits 4096 bytes. A longer
/// one fails the app's terminal session, which ends the TUI (`session.zig` `title_bytes_max`).
pub const TITLE_BYTES: usize = 4096 - "\x1b]0;\x07".len();

fn terminal_title_uncut(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let mut control = false;
    for char in title.chars() {
        let is_control = matches!(char, '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}');
        if is_control && !control {
            out.push(' ');
        }
        if !is_control {
            out.push(char);
        }
        control = is_control;
    }
    out
}

/// Strips escape sequences, DEL and C0/C1 controls except tab and newline before writing untrusted text outside the
/// renderer.
pub fn terminal_text(text: &str) -> std::borrow::Cow<'_, str> {
    static ANSI: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        // `ansi-regex` 6.3, as `normalizeText` in the attention feature.
        regex::Regex::new(concat!(
            r"\x1b\][^\x07\x1b\x{9c}]*(?:\x07|\x1b\\|\x{9c})",
            r"|[\x1b\x{9b}][\[\]()#;?]*(?:\d{1,4}(?:[;:]\d{0,4})*)?[\dA-PR-TZcf-nq-uy=><~]",
        ))
        .unwrap()
    });
    let control =
        |char: char| matches!(char, '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{7f}'..='\u{9f}');
    if !text.contains(control) {
        return text.into();
    }
    ANSI.replace_all(text, "").replace(control, "").into()
}
