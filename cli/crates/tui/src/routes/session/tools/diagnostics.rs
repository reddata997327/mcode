//! LSP error rows for file writes and edits.

use mcode_ui::theme::Paints;
use romatui::prelude::*;
use serde_json::{Map, Value};

use crate::routes::session::messages::list::Context;

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub line: f64,
    pub character: f64,
    pub message: String,
}

/// `parseDiagnostics`: the first three errors (severity 1) the tool's metadata lists for `path`.
pub fn parse(diagnostics: Option<&Value>, path: &str) -> Vec<Diagnostic> {
    let Some(Value::Array(items)) = diagnostics
        .and_then(Value::as_object)
        .and_then(|files| files.get(path))
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let item = item.as_object()?;
            let start = item
                .get("range")
                .and_then(Value::as_object)
                .and_then(|range| range.get("start"))
                .and_then(Value::as_object)?;
            let finite = |key: &str| {
                start
                    .get(key)
                    .and_then(mcode_ui::tool_info::finite_number)
            };
            let message = item.get("message").and_then(Value::as_str)?;
            let error = item.get("severity").and_then(Value::as_f64) == Some(1.0);
            if !error || message.is_empty() {
                return None;
            }
            Some(Diagnostic {
                line: finite("line")?,
                character: finite("character")?,
                message: message.to_owned(),
            })
        })
        .take(3)
        .collect()
}

/// The errors as lines of error text, or `None` when there are none; `paints` restyles them.
pub fn view(
    cx: &Context<'_>,
    metadata: &Map<String, Value>,
    path: &str,
    paints: &Paints,
) -> Option<View> {
    let errors = parse(metadata.get("diagnostics"), path);
    if errors.is_empty() {
        return None;
    }
    let column = View::new(cx.app).column();
    for error in errors {
        let line = format!(
            "Error [{}:{}] {}",
            super::dispatch::number(error.line + 1.0),
            super::dispatch::number(error.character + 1.0),
            error.message
        );
        let text = Text::new(cx.app, line);
        column.add(&text);
        paints.add(cx.theme, move |theme| {
            text.fg(theme.text.feedback.error.base);
        });
    }
    Some(column)
}
