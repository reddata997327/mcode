//! A fence the model wrote without a language still renders in several syntax colors: the language
//! its body is gets inserted, and the code view highlights it. One color for every glyph means the
//! block fell back to plain text, which is the bug this guards.

use std::collections::BTreeSet;
use std::time::Duration;

use mcode_ui::markdown::{self, CodeBlockRenderers, tag_guessed_code_blocks};
use mcode_ui::theme::{Catalog, ThemeMode};
use romatui::prelude::*;
use romatui::testing::TestApp;

/// The foreground colors of every non-space glyph a Markdown source paints, rendered headlessly
/// until the highlight lands or the budget runs out.
fn painted_colors(source: &str) -> BTreeSet<(u8, u8, u8)> {
    let app = TestApp::new(48, 10);
    let theme = Catalog::default()
        .load("mcode", ThemeMode::Dark)
        .expect("the built-in theme loads")
        .theme;
    let syntax = mcode_ui::code::syntax_theme(&theme);
    let renderers = CodeBlockRenderers::default();
    let view = markdown::view(&app, &theme, &syntax, &renderers, false, false);
    view.set_markdown(source);
    app.root().add(&view);
    let mut colors = BTreeSet::new();
    for _ in 0..500 {
        let frame = app.render();
        colors = frame
            .cells
            .iter()
            .filter(|cell| !cell.symbol.trim().is_empty())
            .map(|cell| (cell.fg.r, cell.fg.g, cell.fg.b))
            .collect();
        if colors.len() >= 3 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    colors
}

#[test]
fn an_untagged_fence_highlights_after_its_language_is_guessed() {
    let source = "```\nfn main() {\n    let s = \"hi\"; // note\n}\n```\n";
    // The control: the same fence as written falls back to one color.
    let plain = painted_colors(source);
    assert!(
        plain.len() < 3,
        "the untagged fence already painted {} colors: {plain:?}",
        plain.len()
    );
    let tagged = tag_guessed_code_blocks(source);
    assert!(tagged.starts_with("```rust"), "guessed source: {tagged}");
    let colors = painted_colors(tagged.as_ref());
    assert!(
        colors.len() >= 3,
        "the guessed fence painted {} colors: {colors:?}",
        colors.len()
    );
}
