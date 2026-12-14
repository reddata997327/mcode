//! The terminal card's own cell surface.
//!
//! The card needs a tiny subset of a TUI toolkit: an offscreen grid of styled cells, a rounded
//! block with titles, and a `Widget` hook for painting the parsed screen into that grid. That is
//! ~400 lines here, so the workspace does not carry a vendored renderer crate for it. The real
//! terminal is still RomaTui's `FrameBuffer`, which `card::paint` writes into.

use unicode_width::UnicodeWidthStr;

/// A terminal color, in the three shapes a parsed screen can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Color {
    #[default]
    Reset,
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    Gray,
    DarkGray,
    LightRed,
    LightGreen,
    LightYellow,
    LightBlue,
    LightMagenta,
    LightCyan,
    White,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

/// Text attributes, as a bit set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifier(u8);

impl Modifier {
    pub const BOLD: Modifier = Modifier(1 << 0);
    pub const DIM: Modifier = Modifier(1 << 1);
    pub const ITALIC: Modifier = Modifier(1 << 2);
    pub const UNDERLINED: Modifier = Modifier(1 << 3);
    pub const REVERSED: Modifier = Modifier(1 << 4);
    pub const CROSSED_OUT: Modifier = Modifier(1 << 5);

    pub const fn empty() -> Self {
        Modifier(0)
    }

    pub const fn contains(self, other: Modifier) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn insert(&mut self, other: Modifier) {
        self.0 |= other.0;
    }
}

impl std::ops::BitOr for Modifier {
    type Output = Modifier;
    fn bitor(self, other: Modifier) -> Modifier {
        Modifier(self.0 | other.0)
    }
}

impl std::ops::BitOrAssign for Modifier {
    fn bitor_assign(&mut self, other: Modifier) {
        self.0 |= other.0;
    }
}

/// A cell's colors and attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub add_modifier: Modifier,
}

impl Style {
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    pub fn add_modifier(mut self, modifier: Modifier) -> Self {
        self.add_modifier.insert(modifier);
        self
    }
}

/// A rectangle of cells, origin top-left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Rect {
    pub const fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn right(&self) -> u16 {
        self.x.saturating_add(self.width)
    }

    pub fn bottom(&self) -> u16 {
        self.y.saturating_add(self.height)
    }

    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// One cell: what to draw and how.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    symbol: String,
    style: Style,
}

impl Cell {
    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub fn style(&self) -> Style {
        self.style
    }

    pub fn set_symbol(&mut self, symbol: &str) -> &mut Self {
        self.symbol.clear();
        self.symbol.push_str(symbol);
        self
    }

    pub fn set_style(&mut self, style: Style) -> &mut Self {
        self.style = style;
        self
    }

    fn reset(&mut self) {
        self.symbol.clear();
        self.symbol.push(' ');
        self.style = Style::default();
    }
}

/// An offscreen grid of cells.
pub struct Buffer {
    pub area: Rect,
    cells: Vec<Cell>,
}

impl Buffer {
    pub fn empty(area: Rect) -> Self {
        let mut cell = Cell::default();
        cell.reset();
        Self {
            area,
            cells: vec![cell; usize::from(area.width) * usize::from(area.height)],
        }
    }

    fn index(&self, (x, y): (u16, u16)) -> Option<usize> {
        if x < self.area.x || y < self.area.y || x >= self.area.right() || y >= self.area.bottom() {
            return None;
        }
        Some(
            usize::from(y - self.area.y) * usize::from(self.area.width)
                + usize::from(x - self.area.x),
        )
    }

    pub fn cell(&self, position: (u16, u16)) -> Option<&Cell> {
        self.index(position).map(|index| &self.cells[index])
    }

    pub fn cell_mut(&mut self, position: (u16, u16)) -> Option<&mut Cell> {
        self.index(position).map(|index| &mut self.cells[index])
    }

    /// Sets the style of every cell in `area`.
    pub fn set_style(&mut self, area: Rect, style: Style) {
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                if let Some(cell) = self.cell_mut((x, y)) {
                    cell.set_style(style);
                }
            }
        }
    }
}

/// A styled run of text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub content: String,
    pub style: Style,
}

impl Span {
    pub fn styled(content: impl Into<String>, style: Style) -> Self {
        Self {
            content: content.into(),
            style,
        }
    }
}

/// Where a line sits in its row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Alignment {
    #[default]
    Left,
    Right,
}

/// A row of styled spans.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub spans: Vec<Span>,
    pub alignment: Alignment,
}

impl Line {
    pub fn right_aligned(mut self) -> Self {
        self.alignment = Alignment::Right;
        self
    }

    fn width(&self) -> u16 {
        self.spans
            .iter()
            .map(|span| UnicodeWidthStr::width(span.content.as_str()) as u16)
            .sum()
    }

    /// Paints the line into `buffer` on row `y`, between `left` and `right` (exclusive), clipped.
    fn draw(&self, buffer: &mut Buffer, y: u16, left: u16, right: u16) {
        if right <= left {
            return;
        }
        let mut x = match self.alignment {
            Alignment::Left => left,
            Alignment::Right => right.saturating_sub(self.width()).max(left),
        };
        for span in &self.spans {
            for symbol in span.content.chars() {
                let mut text = [0u8; 4];
                let symbol = symbol.encode_utf8(&mut text);
                let width = UnicodeWidthStr::width(symbol).max(1) as u16;
                if x + width > right {
                    return;
                }
                if let Some(cell) = buffer.cell_mut((x, y)) {
                    cell.set_symbol(symbol).set_style(span.style);
                }
                x += width;
            }
        }
    }
}

impl From<Vec<Span>> for Line {
    fn from(spans: Vec<Span>) -> Self {
        Self {
            spans,
            alignment: Alignment::Left,
        }
    }
}

/// What a block's border looks like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BorderType {
    #[default]
    Plain,
    Rounded,
}

impl BorderType {
    /// `(top-left, top-right, bottom-left, bottom-right)` corners.
    fn corners(self) -> [char; 4] {
        match self {
            BorderType::Plain => ['┌', '┐', '└', '┘'],
            BorderType::Rounded => ['╭', '╮', '╰', '╯'],
        }
    }
}

/// A bordered frame with a title on the top-left and right-aligned titles on both borders.
#[derive(Clone, Debug, Default)]
pub struct Block {
    border_type: BorderType,
    border_style: Style,
    title: Option<Line>,
    title_top: Option<Line>,
    title_bottom: Option<Line>,
}

impl Block {
    pub fn bordered() -> Self {
        Self::default()
    }

    pub fn border_type(mut self, border_type: BorderType) -> Self {
        self.border_type = border_type;
        self
    }

    pub fn border_style(mut self, style: Style) -> Self {
        self.border_style = style;
        self
    }

    pub fn title(mut self, line: Line) -> Self {
        self.title = Some(line);
        self
    }

    pub fn title_top(mut self, line: Line) -> Self {
        self.title_top = Some(line);
        self
    }

    pub fn title_bottom(mut self, line: Line) -> Self {
        self.title_bottom = Some(line);
        self
    }

    /// The area inside the border.
    pub fn inner(&self, area: Rect) -> Rect {
        if area.width < 2 || area.height < 2 {
            return Rect::new(area.x, area.y, 0, 0);
        }
        Rect::new(area.x + 1, area.y + 1, area.width - 2, area.height - 2)
    }
}

impl Widget for Block {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        if area.width < 2 || area.height < 2 {
            return;
        }
        let [top_left, top_right, bottom_left, bottom_right] = self.border_type.corners();
        let top = area.y;
        let bottom = area.bottom() - 1;
        let left = area.x;
        let right = area.right() - 1;
        let style = self.border_style;
        let put = |buffer: &mut Buffer, x: u16, y: u16, symbol: char| {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                let mut text = [0u8; 4];
                cell.set_symbol(symbol.encode_utf8(&mut text))
                    .set_style(style);
            }
        };
        for x in left + 1..right {
            put(buffer, x, top, '─');
            put(buffer, x, bottom, '─');
        }
        for y in top + 1..bottom {
            put(buffer, left, y, '│');
            put(buffer, right, y, '│');
        }
        put(buffer, left, top, top_left);
        put(buffer, right, top, top_right);
        put(buffer, left, bottom, bottom_left);
        put(buffer, right, bottom, bottom_right);

        // The two top titles share one row: the left one owns its cells, and the right-aligned one is
        // clipped to start after it instead of overwriting it.
        let mut used = left + 1;
        if let Some(title) = self.title.as_ref() {
            title.draw(buffer, top, left + 1, right);
            used = (left + 1 + title.width()).min(right);
        }
        if let Some(title) = self.title_top.as_ref() {
            title.draw(buffer, top, used, right);
        }
        if let Some(title) = self.title_bottom.as_ref() {
            title.draw(buffer, bottom, left + 1, right);
        }
    }
}

/// Something that paints itself into a cell buffer.
pub trait Widget {
    fn render(self, area: Rect, buffer: &mut Buffer);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_draws_a_rounded_frame_with_its_titles() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 16, 3));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(Line::from(vec![Span::styled(" hi ", Style::default())]))
            .title_bottom(Line::from(vec![Span::styled(" 3x2 ", Style::default())]).right_aligned())
            .title_top(
                Line::from(vec![Span::styled(" mcode ", Style::default())]).right_aligned(),
            );
        let inner = block.inner(buffer.area);
        assert_eq!(inner, Rect::new(1, 1, 14, 1));
        block.render(buffer.area, &mut buffer);
        let row = |y: u16| -> String {
            (0..16)
                .map(|x| buffer.cell((x, y)).unwrap().symbol().to_owned())
                .collect()
        };
        assert_eq!(row(0), "╭ hi  mcode ╮");
        assert_eq!(row(2), "╰───────── 3x2 ╯");
        assert_eq!(buffer.cell((0, 1)).unwrap().symbol(), "│");
    }

    #[test]
    fn set_style_marks_every_cell() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 2));
        let style = Style::default().fg(Color::Rgb(1, 2, 3));
        buffer.set_style(buffer.area, style);
        assert_eq!(buffer.cell((1, 1)).unwrap().style(), style);
    }
}
