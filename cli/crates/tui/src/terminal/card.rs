//! The terminal pane's default renderer: the mcode terminal card.
//!
//! The pane's real terminal engine is still the native `romatui::widget::TerminalView`, which owns
//! the PTY session, input encoding and focus. This card paints over it with a cell surface: a
//! rounded frame, a title bar and a status line around the parsed screen, with the program's colors
//! and attributes, and a block cursor. The vendored cell renderer's `Buffer` is converted to cells
//! in a RomaTui `FrameBuffer`, which is the surface RomaTui's renderer draws.
//!
//! Set `MCODE_TERMINAL=romatui` to use the native terminal view alone (the backup renderer).

use std::cell::{Cell, RefCell};

use crate::terminal::cells::{
    Block, BorderType, Buffer as CellBuffer, Color as AnsiColor, Line, Modifier, Rect, Span,
    Style as CellStyle, Widget as CellWidget,
};
use unicode_width::UnicodeWidthStr;
use vt100::{Color as TerminalColor, Parser};

use crate::prelude::*;

/// Scrollback rows the card keeps for wheel scrolling.
const SCROLLBACK: usize = 1024;

/// The colors the card draws its chrome in, copied from the page theme.
#[derive(Clone, Copy)]
struct Look {
    surface: Color,
    border: Color,
    accent: Color,
    text: Color,
    muted: Color,
    faint: Color,
}

impl Look {
    fn new(theme: &mcode_ui::theme::Theme) -> Self {
        Self {
            surface: theme.background.raised.base,
            border: theme.border.base,
            accent: theme.text.action.primary.base,
            text: theme.text.base,
            muted: theme.text.muted,
            faint: theme.text.faint,
        }
    }
}

/// Whether the mcode terminal card is the terminal renderer. The native terminal view is the backup.
pub fn enabled() -> bool {
    requested(std::env::var("MCODE_TERMINAL").ok().as_deref())
}

/// The renderer a `MCODE_TERMINAL` value selects: the mcode terminal card unless it names the
/// native terminal (`romatui`, `native` or `backup`, in any case and with surrounding space).
fn requested(value: Option<&str>) -> bool {
    match value {
        Some(value) => !matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "romatui" | "native" | "backup"
        ),
        None => true,
    }
}

/// One terminal card: the parsed screen, the cell surface, and the painted FrameBuffer.
pub struct Card {
    root: FrameBuffer,
    parser: RefCell<Parser>,
    look: RefCell<Look>,
    grid: Cell<(u16, u16)>,
    area: Cell<(u16, u16)>,
    title: RefCell<String>,
}

impl Card {
    pub fn new(app: &App, theme: &mcode_ui::theme::Theme) -> Self {
        let root = FrameBuffer::new(app, 80, 24)
            .absolute()
            .width(Length::percent(100.0))
            .height(Length::percent(100.0));
        let card = Self {
            root,
            parser: RefCell::new(Parser::new(24, 80, SCROLLBACK)),
            look: RefCell::new(Look::new(theme)),
            grid: Cell::new((80, 24)),
            area: Cell::new((80, 24)),
            title: RefCell::new("terminal".to_owned()),
        };
        card
    }

    pub fn root(&self) -> &FrameBuffer {
        &self.root
    }

    /// The size of the card's inner grid, in cells, as last claimed from the server.
    pub fn grid(&self) -> (u16, u16) {
        self.grid.get()
    }

    pub fn set_grid(&self, cols: u16, rows: u16) {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if self.grid.get() == (cols, rows) {
            return;
        }
        self.grid.set((cols, rows));
        self.parser.borrow_mut().screen_mut().set_size(rows, cols);
    }

    pub fn set_area(&self, width: u16, height: u16) {
        self.area.set((width.max(1), height.max(1)));
    }

    pub fn set_title(&self, title: &str) {
        let title = title.trim();
        if title.is_empty() {
            return;
        }
        *self.title.borrow_mut() = title.chars().take(48).collect();
    }

    pub fn restyle(&self, theme: &mcode_ui::theme::Theme) {
        *self.look.borrow_mut() = Look::new(theme);
    }

    /// Parses output bytes into the screen; new output returns the view to the live screen.
    pub fn feed(&self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let mut parser = self.parser.borrow_mut();
        parser.process(bytes);
        parser.screen_mut().set_scrollback(0);
    }

    /// Scrolls the viewport through scrollback rows; negative values go back in history.
    pub fn scroll(&self, rows: i32) {
        let mut parser = self.parser.borrow_mut();
        let current = parser.screen().scrollback() as i32;
        let next = (current + rows).clamp(0, SCROLLBACK as i32);
        parser.screen_mut().set_scrollback(next as usize);
    }

    /// Renders the card at the last laid-out area and paints it into the FrameBuffer.
    pub fn render(&self, focused: bool) {
        let (width, height) = self.area.get();
        if width < 3 || height < 3 {
            return;
        }
        let look = *self.look.borrow();
        let mut buffer = CellBuffer::empty(Rect::new(0, 0, width, height));
        buffer.set_style(buffer.area, CellStyle::default().bg(rcolor(look.surface)));

        let (cols, rows) = self.grid.get();
        let border = if focused { look.accent } else { look.border };
        let title_style =
            CellStyle::default().fg(rcolor(if focused { look.accent } else { look.muted }));
        let chrome = CellStyle::default().fg(rcolor(look.faint));
        let title = Line::from(vec![
            Span::styled(" ● ", CellStyle::default().fg(rcolor(look.accent))),
            Span::styled(self.title.borrow().clone(), title_style),
            Span::styled(" ", CellStyle::default()),
        ]);
        let renderer = Line::from(vec![Span::styled(" mcode ", chrome)]).right_aligned();
        let status =
            Line::from(vec![Span::styled(format!(" {cols}x{rows} "), chrome)]).right_aligned();
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(CellStyle::default().fg(rcolor(border)))
            .title(title)
            .title_top(renderer)
            .title_bottom(status);
        let inner = block.inner(buffer.area);
        block.render(buffer.area, &mut buffer);

        let parser = self.parser.borrow();
        let screen = parser.screen();
        let grid = Grid { screen };
        grid.render(inner, &mut buffer);
        let cursor = (!screen.hide_cursor() && focused).then(|| screen.cursor_position());
        if let Some((row, col)) = cursor
            && row < inner.height
            && col < inner.width
            && let Some(cell) = buffer.cell_mut((inner.x + col, inner.y + row))
        {
            let style = cell.style().add_modifier(Modifier::REVERSED);
            cell.set_style(style);
        }
        drop(parser);

        self.paint(&buffer, &look);
    }

    /// Converts the cell buffer into the RomaTui cells the renderer draws.
    fn paint(&self, buffer: &CellBuffer, look: &Look) {
        let area = buffer.area;
        self.root.draw(|canvas| {
            canvas.clear(look.surface)?;
            for y in 0..area.height {
                let mut x = 0u16;
                while x < area.width {
                    let Some(cell) = buffer.cell((x, y)) else {
                        break;
                    };
                    let style = cell.style();
                    let run_style = convert(style, look);
                    let start = x;
                    let mut text = String::new();
                    while x < area.width {
                        let Some(cell) = buffer.cell((x, y)) else {
                            break;
                        };
                        if cell.style() != style {
                            break;
                        }
                        let symbol = cell.symbol();
                        text.push_str(symbol);
                        x += UnicodeWidthStr::width(symbol).max(1) as u16;
                    }
                    canvas.text(i32::from(start), i32::from(y), &text, run_style)?;
                }
            }
            Ok(())
        });
    }
}

/// The parsed screen as a cell widget: each cell's symbol, colors and attributes.
struct Grid<'a> {
    screen: &'a vt100::Screen,
}

impl CellWidget for Grid<'_> {
    fn render(self, area: Rect, buffer: &mut CellBuffer) {
        let (rows, cols) = self.screen.size();
        for y in 0..area.height.min(rows) {
            for x in 0..area.width.min(cols) {
                let Some(cell) = self.screen.cell(y, x) else {
                    continue;
                };
                if cell.is_wide_continuation() {
                    continue;
                }
                let mut style = CellStyle::default();
                if let Some(color) = terminal_color(cell.fgcolor()) {
                    style = style.fg(color);
                }
                if let Some(color) = terminal_color(cell.bgcolor()) {
                    style = style.bg(color);
                }
                let mut modifier = Modifier::empty();
                if cell.bold() {
                    modifier |= Modifier::BOLD;
                }
                if cell.dim() {
                    modifier |= Modifier::DIM;
                }
                if cell.italic() {
                    modifier |= Modifier::ITALIC;
                }
                if cell.underline() {
                    modifier |= Modifier::UNDERLINED;
                }
                if cell.inverse() {
                    modifier |= Modifier::REVERSED;
                }
                style = style.add_modifier(modifier);
                if let Some(target) = buffer.cell_mut((area.x + x, area.y + y)) {
                    target.set_symbol(cell.contents()).set_style(style);
                }
            }
        }
    }
}

fn terminal_color(color: TerminalColor) -> Option<AnsiColor> {
    match color {
        TerminalColor::Default => None,
        TerminalColor::Idx(index) => Some(AnsiColor::Indexed(index)),
        TerminalColor::Rgb(r, g, b) => Some(AnsiColor::Rgb(r, g, b)),
    }
}

fn rcolor(color: Color) -> AnsiColor {
    AnsiColor::Rgb(color.r, color.g, color.b)
}

fn romatui_color(color: AnsiColor, fallback: Color) -> Color {
    match color {
        AnsiColor::Reset => fallback,
        AnsiColor::Black => Color::indexed(0),
        AnsiColor::Red => Color::indexed(1),
        AnsiColor::Green => Color::indexed(2),
        AnsiColor::Yellow => Color::indexed(3),
        AnsiColor::Blue => Color::indexed(4),
        AnsiColor::Magenta => Color::indexed(5),
        AnsiColor::Cyan => Color::indexed(6),
        AnsiColor::Gray => Color::indexed(7),
        AnsiColor::DarkGray => Color::indexed(8),
        AnsiColor::LightRed => Color::indexed(9),
        AnsiColor::LightGreen => Color::indexed(10),
        AnsiColor::LightYellow => Color::indexed(11),
        AnsiColor::LightBlue => Color::indexed(12),
        AnsiColor::LightMagenta => Color::indexed(13),
        AnsiColor::LightCyan => Color::indexed(14),
        AnsiColor::White => Color::indexed(15),
        AnsiColor::Indexed(index) => Color::indexed(index),
        AnsiColor::Rgb(r, g, b) => Color::rgb(r, g, b),
    }
}

fn convert(style: CellStyle, look: &Look) -> Style {
    let mut out = Style::new()
        .fg(romatui_color(
            style.fg.unwrap_or(AnsiColor::Reset),
            look.text,
        ))
        .bg(romatui_color(
            style.bg.unwrap_or(AnsiColor::Reset),
            look.surface,
        ));
    let modifier = style.add_modifier;
    if modifier.contains(Modifier::BOLD) {
        out = out.add(Attributes::BOLD);
    }
    if modifier.contains(Modifier::DIM) {
        out = out.add(Attributes::DIM);
    }
    if modifier.contains(Modifier::ITALIC) {
        out = out.add(Attributes::ITALIC);
    }
    if modifier.contains(Modifier::UNDERLINED) {
        out = out.add(Attributes::UNDERLINE);
    }
    if modifier.contains(Modifier::REVERSED) {
        out = out.add(Attributes::INVERSE);
    }
    if modifier.contains(Modifier::CROSSED_OUT) {
        out = out.add(Attributes::STRIKETHROUGH);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mcode_card_is_the_default() {
        assert!(requested(None), "no setting must select the mcode card");
        assert!(requested(Some("card")));
        assert!(requested(Some(" card ")));
        assert!(requested(Some("")));
    }

    #[test]
    fn the_native_terminal_stays_the_backup() {
        for value in ["romatui", "native", "backup", " ROMATUI ", "Native"] {
            assert!(
                !requested(Some(value)),
                "{value:?} must select the native terminal"
            );
        }
    }

    #[test]
    fn terminal_colors_map_to_the_ansi_palette() {
        assert_eq!(
            romatui_color(AnsiColor::Red, Color::WHITE),
            Color::indexed(1)
        );
        assert_eq!(
            romatui_color(AnsiColor::LightCyan, Color::WHITE),
            Color::indexed(14)
        );
        assert_eq!(
            romatui_color(AnsiColor::Indexed(200), Color::WHITE),
            Color::indexed(200)
        );
        assert_eq!(
            romatui_color(AnsiColor::Rgb(1, 2, 3), Color::WHITE),
            Color::rgb(1, 2, 3)
        );
        assert_eq!(romatui_color(AnsiColor::Reset, Color::WHITE), Color::WHITE);
    }

    #[test]
    fn modifiers_become_romatui_attributes() {
        let look = Look {
            surface: Color::BLACK,
            border: Color::WHITE,
            accent: Color::GREEN,
            text: Color::WHITE,
            muted: Color::WHITE,
            faint: Color::WHITE,
        };
        let style = CellStyle::default().add_modifier(Modifier::BOLD | Modifier::REVERSED);
        let style = convert(style, &look);
        assert!(style.attributes.contains(Attributes::BOLD));
        assert!(style.attributes.contains(Attributes::INVERSE));
        assert!(!style.attributes.contains(Attributes::UNDERLINE));
    }

    #[test]
    fn wide_symbols_advance_two_cells() {
        assert_eq!(UnicodeWidthStr::width("你"), 2);
        assert_eq!(UnicodeWidthStr::width("a"), 1);
    }
}
