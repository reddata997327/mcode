//! Edit the prompt in `$VISUAL` or `$EDITOR`, then restore its mentions.

use std::path::PathBuf;

use mcode_ui::prompt_input;
use mcode_ui::prompt_input::editor::{Mention, edit, normalize, realign_mentions};

use super::editor::Inner;

use crate::prelude::*;

pub fn open(tui: &Tui, prompt: &Rc<Inner>) {
    tui.dialogs.clear();
    let Some(command) = ["VISUAL", "EDITOR"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
    else {
        failed(tui, "Set $VISUAL or $EDITOR to open an external editor");
        return;
    };
    let snapshot = super::paste::expand_prompt(&tui.app, &prompt.snapshot(), |offset| {
        prompt_input::index_at(&prompt.textarea, offset)
    });
    let cwd = working_directory(tui, prompt);
    let weak = Rc::downgrade(prompt);
    let released = crate::features::foreground::release(tui, move || {
        let result = edit(
            &command,
            snapshot["text"].as_str().unwrap_or_default(),
            &cwd,
        );
        let Some(prompt) = weak.upgrade() else { return };
        let Some(tui) = prompt.tui.upgrade() else {
            return;
        };
        match result {
            Err(message) => failed(&tui, &message),
            Ok(None) => {}
            Ok(Some(content)) => {
                let text = normalize(&content);
                // The buffer measures the mentions' new offsets, so it shows the text first.
                prompt.textarea.set_text(&text);
                let mut next = realign(&text, &snapshot, |index| {
                    prompt_input::offset_at(&prompt.textarea, index)
                });
                next["pasted"] = json!([]);
                next["mode"] = Value::String(prompt.mode.get().as_str().to_owned());
                prompt.restore(next);
                prompt.textarea.set_cursor_offset(prompt.text_end());
            }
        }
        tui.app.request_redraw();
    });
    if !released {
        failed(tui, "Another program is in the foreground");
    }
}

fn failed(tui: &Tui, message: &str) {
    tui.toasts
        .show(ToastOptions::new(Variant::Error, message.to_owned()).title("Failed to open editor"));
}

/// The project's directory unless it is `/`, else the location's, else the TUI's.
fn working_directory(tui: &Tui, prompt: &Inner) -> PathBuf {
    let location = prompt.location(tui);
    let project = tui.data.read(|state| {
        state
            .location(Some(&location))
            .or_else(|| state.location(None))
            .and_then(|data| data.info.as_ref())
            .map(|info| info.project.directory.0.clone())
    });
    let directory = project
        .filter(|directory| directory != "/")
        .unwrap_or(location.directory);
    PathBuf::from(if directory.is_empty() {
        tui.directory.clone()
    } else {
        directory
    })
}

/// The `PromptInfo` for `content`: each mention with text moves to an occurrence of that text, the one
/// nearest its old offset, and a part whose text is gone is dropped (`realignPromptInputMentions`). `offset` gives the
/// cursor offset of a byte index of `content`.
pub fn realign(content: &str, prompt: &Value, offset: impl Fn(usize) -> u32) -> Value {
    const KEYS: [&str; 3] = ["files", "agents", "skills"];
    let lists: Vec<Option<&Vec<Value>>> = KEYS
        .iter()
        .map(|key| prompt.get(*key).and_then(Value::as_array))
        .collect();
    let parts: Vec<&Value> = lists
        .iter()
        .flatten()
        .flat_map(|list| list.iter())
        .collect();
    let mentions: Vec<Option<Mention>> = parts.iter().map(|part| mention(part)).collect();
    let aligned = realign_mentions(content, &mentions, offset);

    let mut next = json!({ "text": content });
    let mut index = 0;
    for (key, list) in KEYS.iter().zip(lists) {
        let Some(list) = list else { continue };
        let kept: Vec<Value> = list
            .iter()
            .filter_map(|part| {
                let at = index;
                index += 1;
                if mention(part).is_none() {
                    return Some(part.clone());
                }
                let mention = aligned[at].as_ref()?;
                let mut part = part.clone();
                part["mention"] =
                    json!({ "text": mention.text, "start": mention.start, "end": mention.end });
                Some(part)
            })
            .collect();
        next[*key] = Value::Array(kept);
    }
    next
}

fn mention(part: &Value) -> Option<Mention> {
    let mention = part.get("mention")?;
    let text = mention
        .get("text")?
        .as_str()
        .filter(|text| !text.is_empty())?;
    let offset = |key: &str| mention.get(key).and_then(Value::as_f64).unwrap_or_default() as u32;
    Some(Mention {
        start: offset("start"),
        end: offset("end"),
        text: text.to_owned(),
    })
}
