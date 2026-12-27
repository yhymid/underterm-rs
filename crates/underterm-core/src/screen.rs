use unicode_width::UnicodeWidthChar;

use crate::{Attributes, Cell, Color};

/// Cursor position in zero-based screen coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    pub column: usize,
    pub row: usize,
}

/// Errors returned when creating or resizing a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenError {
    ZeroDimensions,
}

/// A rectangular terminal grid with a cursor and basic line operations.
///
/// This is the first Rust core milestone, not yet a VT/ANSI implementation.
/// Escape-sequence parsing, scrollback, alternate screens and terminal modes
/// will be layered on top of this model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    columns: usize,
    rows: usize,
    cells: Vec<Cell>,
    cursor: Cursor,
    wraparound: bool,
    foreground: Color,
    background: Color,
    attributes: Attributes,
    saved_cursor: Cursor,
}

impl Screen {
    pub fn new(columns: usize, rows: usize) -> Result<Self, ScreenError> {
        if columns == 0 || rows == 0 {
            return Err(ScreenError::ZeroDimensions);
        }

        let Some(cell_count) = columns.checked_mul(rows) else {
            return Err(ScreenError::ZeroDimensions);
        };

        Ok(Self {
            columns,
            rows,
            cells: vec![Cell::default(); cell_count],
            cursor: Cursor::default(),
            wraparound: true,
            foreground: Color::Default,
            background: Color::Default,
            attributes: Attributes::empty(),
            saved_cursor: Cursor::default(),
        })
    }

    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }

    #[must_use]
    pub const fn cursor(&self) -> Cursor {
        self.cursor
    }

    pub fn set_foreground(&mut self, color: Color) {
        self.foreground = color;
    }

    pub fn set_background(&mut self, color: Color) {
        self.background = color;
    }

    pub fn set_attributes(&mut self, attributes: Attributes) {
        self.attributes = attributes;
    }

    pub fn reset_rendition(&mut self) {
        self.foreground = Color::Default;
        self.background = Color::Default;
        self.attributes = Attributes::empty();
    }

    pub fn save_cursor(&mut self) {
        self.saved_cursor = self.cursor;
    }

    pub fn restore_cursor(&mut self) {
        self.set_cursor(self.saved_cursor.column, self.saved_cursor.row);
    }

    pub fn erase_line(&mut self, mode: u16) {
        let start = self.cursor.row * self.columns;
        let (from, to) = match mode {
            1 => (start, start + self.cursor.column + 1),
            2 => (start, start + self.columns),
            _ => (start + self.cursor.column, start + self.columns),
        };
        self.cells[from..to].fill(Cell::default());
    }

    pub fn erase_display(&mut self, mode: u16) {
        match mode {
            1 => {
                let end = self.cursor.row * self.columns + self.cursor.column + 1;
                self.cells[..end].fill(Cell::default());
            }
            2 | 3 => self.cells.fill(Cell::default()),
            _ => {
                let start = self.cursor.row * self.columns + self.cursor.column;
                self.cells[start..].fill(Cell::default());
            }
        }
    }

    pub fn set_wraparound(&mut self, enabled: bool) {
        self.wraparound = enabled;
    }

    #[must_use]
    pub fn cell(&self, column: usize, row: usize) -> Option<&Cell> {
        if column >= self.columns || row >= self.rows {
            return None;
        }
        self.cells.get(row * self.columns + column)
    }

    pub fn set_cursor(&mut self, column: usize, row: usize) {
        self.cursor.column = column.min(self.columns - 1);
        self.cursor.row = row.min(self.rows - 1);
    }

    pub fn carriage_return(&mut self) {
        self.cursor.column = 0;
    }

    pub fn backspace(&mut self) {
        self.cursor.column = self.cursor.column.saturating_sub(1);
    }

    pub fn line_feed(&mut self) {
        if self.cursor.row + 1 < self.rows {
            self.cursor.row += 1;
        } else {
            self.scroll_up(1);
            self.cursor.row = self.rows - 1;
        }
    }

    /// Write one Unicode scalar value into the grid.
    ///
    /// Character width is determined using Unicode's terminal-width tables.
    /// Combining-mark composition and terminal-specific grapheme behaviour
    /// are intentionally left for the parser/rendering milestones.
    pub fn put_char(&mut self, character: char) {
        match character {
            '\n' => {
                self.line_feed();
                return;
            }
            '\r' => {
                self.carriage_return();
                return;
            }
            '\u{0008}' => {
                self.backspace();
                return;
            }
            '\t' => {
                let next_tab = ((self.cursor.column / 8) + 1) * 8;
                self.cursor.column = next_tab.min(self.columns - 1);
                return;
            }
            c if c.is_control() => return,
            _ => {}
        }

        let width = UnicodeWidthChar::width(character).unwrap_or(1).max(1);
        let width = width.min(self.columns);

        if self.cursor.column + width > self.columns {
            if self.wraparound {
                self.cursor.column = 0;
                self.line_feed();
            } else {
                self.cursor.column = self.columns - width;
            }
        }

        let index = self.cursor.row * self.columns + self.cursor.column;
        self.cells[index] = Cell {
            character,
            width: width as u8,
            foreground: self.foreground,
            background: self.background,
            attributes: self.attributes,
            ..Cell::default()
        };

        for offset in 1..width {
            self.cells[index + offset] = Cell {
                character: ' ',
                width: 0,
                continuation: true,
                ..Cell::default()
            };
        }

        self.cursor.column += width;
        if self.cursor.column >= self.columns {
            if self.wraparound {
                self.cursor.column = 0;
                self.line_feed();
            } else {
                self.cursor.column = self.columns - 1;
            }
        }
    }

    pub fn clear(&mut self) {
        self.cells.fill(Cell::default());
        self.cursor = Cursor::default();
        self.reset_rendition();
    }

    /// Scroll the visible grid upward, discarding the requested number of rows.
    pub fn scroll_up(&mut self, count: usize) {
        let count = count.min(self.rows);
        if count == 0 {
            return;
        }

        let remaining = self.rows - count;
        self.cells.copy_within(count * self.columns.., 0);
        self.cells[remaining * self.columns..].fill(Cell::default());
        self.cursor.row = self.cursor.row.saturating_sub(count);
    }

    /// Resize the grid while preserving the top-left portion that still fits.
    pub fn resize(&mut self, columns: usize, rows: usize) -> Result<(), ScreenError> {
        if columns == 0 || rows == 0 {
            return Err(ScreenError::ZeroDimensions);
        }

        let Some(new_len) = columns.checked_mul(rows) else {
            return Err(ScreenError::ZeroDimensions);
        };
        let mut resized = vec![Cell::default(); new_len];
        let copy_columns = self.columns.min(columns);
        let copy_rows = self.rows.min(rows);

        for row in 0..copy_rows {
            let old_start = row * self.columns;
            let new_start = row * columns;
            resized[new_start..new_start + copy_columns]
                .copy_from_slice(&self.cells[old_start..old_start + copy_columns]);
        }

        self.columns = columns;
        self.rows = rows;
        self.cells = resized;
        self.set_cursor(self.cursor.column, self.cursor.row);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_ascii_into_cells() {
        let mut screen = Screen::new(4, 2).unwrap();
        screen.put_char('A');
        screen.put_char('B');

        assert_eq!(screen.cell(0, 0).unwrap().character, 'A');
        assert_eq!(screen.cell(1, 0).unwrap().character, 'B');
        assert_eq!(screen.cursor(), Cursor { column: 2, row: 0 });
    }

    #[test]
    fn line_feed_scrolls_at_bottom() {
        let mut screen = Screen::new(3, 2).unwrap();
        screen.put_char('A');
        screen.line_feed();
        screen.carriage_return();
        screen.put_char('B');
        screen.line_feed();

        assert_eq!(screen.cell(0, 0).unwrap().character, 'B');
        assert_eq!(screen.cell(0, 1).unwrap().character, ' ');
        assert_eq!(screen.cursor(), Cursor { column: 1, row: 1 });
    }

    #[test]
    fn wide_characters_reserve_continuation_cells() {
        let mut screen = Screen::new(4, 2).unwrap();
        screen.put_char('界');

        assert_eq!(screen.cell(0, 0).unwrap().width, 2);
        assert!(screen.cell(1, 0).unwrap().continuation);
        assert_eq!(screen.cursor().column, 2);
    }

    #[test]
    fn resize_preserves_intersection() {
        let mut screen = Screen::new(4, 2).unwrap();
        screen.put_char('X');
        screen.resize(2, 1).unwrap();

        assert_eq!(screen.cell(0, 0).unwrap().character, 'X');
        assert_eq!(screen.columns(), 2);
        assert_eq!(screen.rows(), 1);
    }
}
