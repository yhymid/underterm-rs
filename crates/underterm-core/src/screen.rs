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
    DimensionsTooLarge,
    AllocationFailed,
}

/// A rectangular terminal grid with cursor, rendition and basic erase/scroll
/// operations. VT parsing and scrollback storage live in separate crates.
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
    wrap_pending: bool,
    scroll_top: usize,
    scroll_bottom: usize,
    hyperlink: Option<u32>,
}

impl Screen {
    pub fn new(columns: usize, rows: usize) -> Result<Self, ScreenError> {
        if columns == 0 || rows == 0 {
            return Err(ScreenError::ZeroDimensions);
        }

        let cell_count = columns
            .checked_mul(rows)
            .ok_or(ScreenError::DimensionsTooLarge)?;
        let mut cells = Vec::new();
        cells
            .try_reserve_exact(cell_count)
            .map_err(|_| ScreenError::AllocationFailed)?;
        cells.resize(cell_count, Cell::default());

        Ok(Self {
            columns,
            rows,
            cells,
            cursor: Cursor::default(),
            wraparound: true,
            foreground: Color::Default,
            background: Color::Default,
            attributes: Attributes::empty(),
            saved_cursor: Cursor::default(),
            wrap_pending: false,
            scroll_top: 0,
            scroll_bottom: rows - 1,
            hyperlink: None,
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
    pub const fn scroll_region(&self) -> (usize, usize) {
        (self.scroll_top, self.scroll_bottom)
    }

    #[must_use]
    pub fn will_wrap(&self, character: char) -> bool {
        if !self.wraparound || character.is_control() {
            return false;
        }
        let width = UnicodeWidthChar::width(character)
            .unwrap_or(1)
            .max(1)
            .min(self.columns);
        self.wrap_pending || self.cursor.column + width > self.columns
    }

    #[must_use]
    pub fn row_cells(&self, row: usize) -> Option<&[Cell]> {
        if row >= self.rows {
            return None;
        }
        let start = row * self.columns;
        self.cells.get(start..start + self.columns)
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

    pub fn set_hyperlink(&mut self, hyperlink: Option<u32>) {
        self.hyperlink = hyperlink;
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

    fn blank_cell(&self) -> Cell {
        Cell {
            background: self.background,
            ..Cell::default()
        }
    }

    pub fn erase_line(&mut self, mode: u16) {
        let blank = self.blank_cell();
        let start = self.cursor.row * self.columns;
        let (from, to) = match mode {
            1 => (start, start + self.cursor.column + 1),
            2 => (start, start + self.columns),
            _ => (start + self.cursor.column, start + self.columns),
        };
        self.cells[from..to].fill(blank);
        self.normalize_row_glyphs(self.cursor.row);
    }

    pub fn erase_display(&mut self, mode: u16) {
        let blank = self.blank_cell();
        match mode {
            1 => {
                let end = self.cursor.row * self.columns + self.cursor.column + 1;
                self.cells[..end].fill(blank);
                self.normalize_row_glyphs(self.cursor.row);
            }
            2 => self.cells.fill(blank),
            3 => {}
            _ => {
                let start = self.cursor.row * self.columns + self.cursor.column;
                self.cells[start..].fill(blank);
                self.normalize_row_glyphs(self.cursor.row);
            }
        }
    }

    pub fn set_wraparound(&mut self, enabled: bool) {
        self.wraparound = enabled;
        if !enabled {
            self.wrap_pending = false;
        }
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
        self.wrap_pending = false;
    }

    pub fn carriage_return(&mut self) {
        self.cursor.column = 0;
        self.wrap_pending = false;
    }

    pub fn backspace(&mut self) {
        self.cursor.column = self.cursor.column.saturating_sub(1);
        self.wrap_pending = false;
    }

    pub fn line_feed(&mut self) {
        self.wrap_pending = false;
        if self.cursor.row == self.scroll_bottom {
            self.scroll_region_up(1);
        } else if self.cursor.row + 1 < self.rows {
            self.cursor.row += 1;
        }
    }

    /// Set the inclusive vertical scrolling region. Invalid or inverted
    /// regions are ignored; a valid region homes the cursor to its origin.
    pub fn set_scroll_region(&mut self, top: usize, bottom: usize) {
        if top <= bottom && bottom < self.rows {
            self.scroll_top = top;
            self.scroll_bottom = bottom;
            self.set_cursor(0, 0);
        }
    }

    pub fn scroll_region_up(&mut self, count: usize) {
        let height = self.scroll_bottom - self.scroll_top + 1;
        let count = count.min(height);
        if count == 0 {
            return;
        }
        let width = self.columns;
        let start = self.scroll_top * width;
        let end = (self.scroll_bottom + 1) * width;
        let blank = self.blank_cell();
        self.cells.copy_within(start + count * width..end, start);
        self.cells[end - count * width..end].fill(blank);
    }

    pub fn scroll_region_down(&mut self, count: usize) {
        let height = self.scroll_bottom - self.scroll_top + 1;
        let count = count.min(height);
        if count == 0 {
            return;
        }
        let width = self.columns;
        let start = self.scroll_top * width;
        let end = (self.scroll_bottom + 1) * width;
        let blank = self.blank_cell();
        self.cells
            .copy_within(start..end - count * width, start + count * width);
        self.cells[start..start + count * width].fill(blank);
    }

    pub fn insert_lines(&mut self, count: usize) {
        if (self.scroll_top..=self.scroll_bottom).contains(&self.cursor.row) {
            let saved_top = self.scroll_top;
            self.scroll_top = self.cursor.row;
            self.scroll_region_down(count);
            self.scroll_top = saved_top;
        }
    }

    pub fn delete_lines(&mut self, count: usize) {
        if (self.scroll_top..=self.scroll_bottom).contains(&self.cursor.row) {
            let saved_top = self.scroll_top;
            self.scroll_top = self.cursor.row;
            self.scroll_region_up(count);
            self.scroll_top = saved_top;
        }
    }

    pub fn insert_chars(&mut self, count: usize) {
        let count = count.min(self.columns - self.cursor.column);
        if count == 0 {
            return;
        }
        let start = self.cursor.row * self.columns + self.cursor.column;
        let end = (self.cursor.row + 1) * self.columns;
        let blank = self.blank_cell();
        self.cells.copy_within(start..end - count, start + count);
        self.cells[start..start + count].fill(blank);
        self.normalize_row_glyphs(self.cursor.row);
        self.wrap_pending = false;
    }

    pub fn delete_chars(&mut self, count: usize) {
        let count = count.min(self.columns - self.cursor.column);
        if count == 0 {
            return;
        }
        let start = self.cursor.row * self.columns + self.cursor.column;
        let end = (self.cursor.row + 1) * self.columns;
        let blank = self.blank_cell();
        self.cells.copy_within(start + count..end, start);
        self.cells[end - count..end].fill(blank);
        self.normalize_row_glyphs(self.cursor.row);
        self.wrap_pending = false;
    }

    pub fn erase_chars(&mut self, count: usize) {
        let count = count.min(self.columns - self.cursor.column);
        let start = self.cursor.row * self.columns + self.cursor.column;
        let blank = self.blank_cell();
        self.cells[start..start + count].fill(blank);
        self.normalize_row_glyphs(self.cursor.row);
        self.wrap_pending = false;
    }

    /// Remove malformed wide-character fragments after row edits.
    fn normalize_row_glyphs(&mut self, row: usize) {
        let start = row * self.columns;
        let mut column = 0;

        while column < self.columns {
            let index = start + column;
            if self.cells[index].continuation {
                self.cells[index] = self.blank_cell();
                column += 1;
                continue;
            }

            let width = usize::from(self.cells[index].width.max(1));
            if width > 1 {
                let glyph_end = column.saturating_add(width);
                let valid = glyph_end <= self.columns
                    && (column + 1..glyph_end).all(|next| self.cells[start + next].continuation);
                if valid {
                    column = glyph_end;
                    continue;
                }

                self.cells[index] = self.blank_cell();
                for next in column + 1..glyph_end.min(self.columns) {
                    if self.cells[start + next].continuation {
                        self.cells[start + next] = self.blank_cell();
                    }
                }
            }
            column += 1;
        }
    }

    /// Write one Unicode scalar value into the grid.
    ///
    /// The right margin uses DEC-style delayed wrapping: writing the last
    /// column leaves the cursor there and marks wrap pending. The next
    /// printable character performs the line wrap.
    pub fn put_char(&mut self, character: char) {
        match character {
            '\n' => {
                self.wrap_pending = false;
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
                self.wrap_pending = false;
                let next_tab = ((self.cursor.column / 8) + 1) * 8;
                self.cursor.column = next_tab.min(self.columns - 1);
                return;
            }
            c if c.is_control() => return,
            _ => {}
        }

        let width = UnicodeWidthChar::width(character).unwrap_or(1).max(1);
        let width = width.min(self.columns);

        if self.wrap_pending || self.cursor.column + width > self.columns {
            if self.wraparound {
                self.cursor.column = 0;
                self.line_feed();
            } else {
                self.cursor.column = self.columns - width;
            }
            self.wrap_pending = false;
        }

        self.clear_glyph_at(self.cursor.column, self.cursor.row);
        for offset in 1..width {
            self.clear_glyph_at(self.cursor.column + offset, self.cursor.row);
        }

        let index = self.cursor.row * self.columns + self.cursor.column;
        self.cells[index] = Cell {
            character,
            width: width as u8,
            foreground: self.foreground,
            background: self.background,
            attributes: self.attributes,
            hyperlink: self.hyperlink,
            ..Cell::default()
        };

        for offset in 1..width {
            self.cells[index + offset] = Cell {
                character: ' ',
                width: 0,
                continuation: true,
                hyperlink: self.hyperlink,
                ..Cell::default()
            };
        }

        let last_column = self.cursor.column + width >= self.columns;
        if last_column {
            self.cursor.column = self.columns - 1;
            self.wrap_pending = self.wraparound;
        } else {
            self.cursor.column += width;
        }
    }

    fn clear_glyph_at(&mut self, column: usize, row: usize) {
        if column >= self.columns || row >= self.rows {
            return;
        }

        let index = row * self.columns + column;
        let blank = self.blank_cell();
        if self.cells[index].continuation {
            let mut leading = column;
            while leading > 0 && self.cells[row * self.columns + leading].continuation {
                leading -= 1;
            }
            self.cells[row * self.columns + leading] = blank;
            for cell_column in leading + 1..=column {
                self.cells[row * self.columns + cell_column] = blank;
            }
        } else {
            let width = usize::from(self.cells[index].width.max(1));
            let end = (column + width).min(self.columns);
            self.cells[index..row * self.columns + end].fill(blank);
        }
    }

    pub fn clear(&mut self) {
        self.cells.fill(Cell::default());
        self.scroll_top = 0;
        self.scroll_bottom = self.rows - 1;
        self.cursor = Cursor::default();
        self.saved_cursor = Cursor::default();
        self.wraparound = true;
        self.wrap_pending = false;
        self.hyperlink = None;
        self.reset_rendition();
    }

    /// Scroll the visible grid upward, discarding the requested number of rows.
    pub fn scroll_up(&mut self, count: usize) {
        let count = count.min(self.rows);
        if count == 0 {
            return;
        }

        self.wrap_pending = false;
        let remaining = self.rows - count;
        let blank = self.blank_cell();
        self.cells.copy_within(count * self.columns.., 0);
        self.cells[remaining * self.columns..].fill(blank);
        self.cursor.row = self.cursor.row.saturating_sub(count);
    }

    /// Resize the grid while preserving the top-left portion that still fits.
    pub fn resize(&mut self, columns: usize, rows: usize) -> Result<(), ScreenError> {
        if columns == 0 || rows == 0 {
            return Err(ScreenError::ZeroDimensions);
        }

        let new_len = columns
            .checked_mul(rows)
            .ok_or(ScreenError::DimensionsTooLarge)?;
        let mut resized = Vec::new();
        resized
            .try_reserve_exact(new_len)
            .map_err(|_| ScreenError::AllocationFailed)?;
        resized.resize(new_len, Cell::default());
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
        self.scroll_top = 0;
        self.scroll_bottom = rows - 1;
        self.cells = resized;
        self.set_cursor(self.cursor.column, self.cursor.row);
        for row in 0..self.rows {
            self.normalize_row_glyphs(row);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_dimension_overflow_and_unallocatable_grids() {
        assert_eq!(
            Screen::new(usize::MAX, 2).unwrap_err(),
            ScreenError::DimensionsTooLarge
        );
        assert_eq!(
            Screen::new(usize::MAX, 1).unwrap_err(),
            ScreenError::AllocationFailed
        );
    }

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
    fn right_margin_wrap_is_delayed_until_next_printable_character() {
        let mut screen = Screen::new(3, 2).unwrap();
        screen.put_char('A');
        screen.put_char('B');
        screen.put_char('C');

        assert_eq!(screen.cursor(), Cursor { column: 2, row: 0 });
        assert_eq!(screen.cell(2, 0).unwrap().character, 'C');

        screen.put_char('D');
        assert_eq!(screen.cell(0, 1).unwrap().character, 'D');
        assert_eq!(screen.cursor(), Cursor { column: 1, row: 1 });
    }

    #[test]
    fn overwriting_wide_character_continuation_clears_leading_cell() {
        let mut screen = Screen::new(4, 1).unwrap();
        screen.put_char('界');
        screen.set_cursor(1, 0);
        screen.put_char('X');

        assert_eq!(screen.cell(0, 0).unwrap().character, ' ');
        assert_eq!(screen.cell(1, 0).unwrap().character, 'X');
        assert!(!screen.cell(1, 0).unwrap().continuation);
    }

    #[test]
    fn line_feed_scrolls_only_inside_configured_region() {
        let mut screen = Screen::new(3, 4).unwrap();
        for (row, ch) in ['A', 'B', 'C', 'D'].into_iter().enumerate() {
            screen.set_cursor(0, row);
            screen.put_char(ch);
        }
        screen.set_scroll_region(1, 2);
        screen.set_cursor(0, 2);
        screen.line_feed();

        assert_eq!(screen.cell(0, 0).unwrap().character, 'A');
        assert_eq!(screen.cell(0, 1).unwrap().character, 'C');
        assert_eq!(screen.cell(0, 2).unwrap().character, ' ');
        assert_eq!(screen.cell(0, 3).unwrap().character, 'D');
    }

    #[test]
    fn character_insert_delete_and_erase_are_bounded_to_row() {
        let mut screen = Screen::new(5, 2).unwrap();
        for ch in ['A', 'B', 'C', 'D', 'E'] {
            screen.put_char(ch);
        }
        screen.set_cursor(1, 0);
        screen.insert_chars(2);
        assert_eq!(screen.cell(1, 0).unwrap().character, ' ');
        assert_eq!(screen.cell(3, 0).unwrap().character, 'B');
        screen.delete_chars(1);
        assert_eq!(screen.cell(1, 0).unwrap().character, ' ');
        assert_eq!(screen.cell(2, 0).unwrap().character, 'B');
        screen.erase_chars(2);
        assert_eq!(screen.cell(1, 0).unwrap().character, ' ');
        assert_eq!(screen.cell(2, 0).unwrap().character, ' ');
        assert_eq!(screen.cell(0, 1).unwrap().character, ' ');
    }

    #[test]
    fn row_edits_never_leave_orphaned_wide_character_cells() {
        let mut erased = Screen::new(4, 1).unwrap();
        erased.put_char('界');
        erased.set_cursor(1, 0);
        erased.erase_chars(1);
        assert_eq!(erased.cell(0, 0).unwrap().character, ' ');
        assert!(!erased.cell(1, 0).unwrap().continuation);

        let mut inserted = Screen::new(4, 1).unwrap();
        inserted.put_char('界');
        inserted.set_cursor(1, 0);
        inserted.insert_chars(1);
        assert_eq!(inserted.cell(0, 0).unwrap().character, ' ');
        assert!(!inserted.cell(2, 0).unwrap().continuation);

        let mut deleted = Screen::new(4, 1).unwrap();
        deleted.put_char('界');
        deleted.set_cursor(0, 0);
        deleted.delete_chars(1);
        assert!(!deleted.cell(0, 0).unwrap().continuation);
        assert_eq!(deleted.cell(0, 0).unwrap().character, ' ');

        let mut resized = Screen::new(4, 1).unwrap();
        resized.set_cursor(2, 0);
        resized.put_char('界');
        resized.resize(3, 1).unwrap();
        assert_eq!(resized.cell(2, 0).unwrap().character, ' ');
        assert!(!resized.cell(2, 0).unwrap().continuation);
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
