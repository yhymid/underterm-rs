//! Incremental VT parser backed by the well-tested `vte` state machine.
//!
//! The parser consumes arbitrary byte chunks, including chunks that split an
//! escape sequence or UTF-8 character. It intentionally dispatches into the
//! platform-independent screen model.

use std::collections::HashMap;

use underterm_core::{Attributes, Color, Screen};
use vte::{Params, Perform};

const MAX_HYPERLINKS: usize = 4096;

/// A DEC private mode transition emitted by the parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeChange {
    pub mode: u16,
    pub enabled: bool,
}

/// Stateful parser. Keep one instance per terminal session.
pub struct TerminalParser {
    parser: vte::Parser,
    saved_cursor: Option<(usize, usize)>,
    foreground: Color,
    background: Color,
    attributes: Attributes,
    hyperlinks: HashMap<u32, String>,
    active_hyperlink: Option<u32>,
    next_hyperlink_id: u32,
    scrolled_rows: Vec<(Vec<underterm_core::Cell>, bool)>,
    mode_changes: Vec<ModeChange>,
    clear_scrollback: bool,
    reset_requested: bool,
    origin_mode: bool,
}

impl Default for TerminalParser {
    fn default() -> Self {
        Self::new()
    }
}

impl TerminalParser {
    #[must_use]
    pub fn new() -> Self {
        Self {
            parser: vte::Parser::new(),
            saved_cursor: None,
            foreground: Color::Default,
            background: Color::Default,
            attributes: Attributes::empty(),
            hyperlinks: HashMap::new(),
            active_hyperlink: None,
            next_hyperlink_id: 1,
            scrolled_rows: Vec::new(),
            mode_changes: Vec::new(),
            clear_scrollback: false,
            reset_requested: false,
            origin_mode: false,
        }
    }

    /// Feed bytes received from a PTY or another terminal byte stream.
    pub fn advance(&mut self, screen: &mut Screen, bytes: &[u8]) {
        let parser = &mut self.parser;
        let mut performer = Dispatcher {
            screen,
            saved_cursor: &mut self.saved_cursor,
            foreground: &mut self.foreground,
            background: &mut self.background,
            attributes: &mut self.attributes,
            hyperlinks: &mut self.hyperlinks,
            active_hyperlink: &mut self.active_hyperlink,
            next_hyperlink_id: &mut self.next_hyperlink_id,
            scrolled_rows: &mut self.scrolled_rows,
            mode_changes: &mut self.mode_changes,
            clear_scrollback: &mut self.clear_scrollback,
            reset_requested: &mut self.reset_requested,
            origin_mode: &mut self.origin_mode,
        };
        parser.advance(&mut performer, bytes);
    }

    /// Advance until a DEC private mode transition is dispatched or the input
    /// slice is exhausted. The returned byte count lets the owner switch
    /// buffers before parsing the remaining output.
    pub fn advance_until_mode_change(&mut self, screen: &mut Screen, bytes: &[u8]) -> usize {
        let parser = &mut self.parser;
        let mut performer = Dispatcher {
            screen,
            saved_cursor: &mut self.saved_cursor,
            foreground: &mut self.foreground,
            background: &mut self.background,
            attributes: &mut self.attributes,
            hyperlinks: &mut self.hyperlinks,
            active_hyperlink: &mut self.active_hyperlink,
            next_hyperlink_id: &mut self.next_hyperlink_id,
            scrolled_rows: &mut self.scrolled_rows,
            mode_changes: &mut self.mode_changes,
            clear_scrollback: &mut self.clear_scrollback,
            reset_requested: &mut self.reset_requested,
            origin_mode: &mut self.origin_mode,
        };
        parser.advance_until_terminated(&mut performer, bytes)
    }

    /// Feed a UTF-8 string, useful for tests and text-oriented callers.
    pub fn advance_str(&mut self, screen: &mut Screen, text: &str) {
        self.advance(screen, text.as_bytes());
    }

    /// Resolve a hyperlink identifier stored in a screen cell.
    #[must_use]
    pub fn hyperlink(&self, id: u32) -> Option<&str> {
        self.hyperlinks.get(&id).map(String::as_str)
    }

    /// Drain rows displaced by primary-screen scrolling since the last call.
    pub fn take_scrolled_rows(&mut self) -> Vec<(Vec<underterm_core::Cell>, bool)> {
        std::mem::take(&mut self.scrolled_rows)
    }

    pub fn take_mode_changes(&mut self) -> Vec<ModeChange> {
        std::mem::take(&mut self.mode_changes)
    }

    /// Return and clear the pending request to erase saved scrollback rows.
    pub fn take_clear_scrollback(&mut self) -> bool {
        std::mem::take(&mut self.clear_scrollback)
    }

    /// Return and clear a pending full terminal reset request (RIS).
    pub fn take_reset_request(&mut self) -> bool {
        std::mem::take(&mut self.reset_requested)
    }

    /// Reset parser state after the owning terminal applies RIS semantics.
    pub fn reset(&mut self) {
        self.parser = vte::Parser::new();
        self.saved_cursor = None;
        self.foreground = Color::Default;
        self.background = Color::Default;
        self.attributes = Attributes::empty();
        self.hyperlinks.clear();
        self.active_hyperlink = None;
        self.next_hyperlink_id = 1;
        self.scrolled_rows.clear();
        self.mode_changes.clear();
        self.clear_scrollback = false;
        self.reset_requested = false;
        self.origin_mode = false;
    }
}

struct Dispatcher<'a> {
    screen: &'a mut Screen,
    saved_cursor: &'a mut Option<(usize, usize)>,
    foreground: &'a mut Color,
    background: &'a mut Color,
    attributes: &'a mut Attributes,
    hyperlinks: &'a mut HashMap<u32, String>,
    active_hyperlink: &'a mut Option<u32>,
    next_hyperlink_id: &'a mut u32,
    scrolled_rows: &'a mut Vec<(Vec<underterm_core::Cell>, bool)>,
    mode_changes: &'a mut Vec<ModeChange>,
    clear_scrollback: &'a mut bool,
    reset_requested: &'a mut bool,
    origin_mode: &'a mut bool,
}

impl Dispatcher<'_> {
    fn line_feed(&mut self) {
        let (top, bottom) = self.screen.scroll_region();
        if top == 0 && self.screen.cursor().row == bottom {
            if let Some(row) = self.screen.row_cells(0) {
                self.scrolled_rows.push((row.to_vec(), false));
            }
        }
        self.screen.line_feed();
    }

    fn scroll_up(&mut self, count: usize) {
        let (top, bottom) = self.screen.scroll_region();
        let count = count.min(bottom - top + 1);
        for _ in 0..count {
            if top == 0 {
                if let Some(row) = self.screen.row_cells(0) {
                    self.scrolled_rows.push((row.to_vec(), false));
                }
            }
            self.screen.scroll_region_up(1);
        }
    }

    fn parameter(params: &Params, index: usize, default: u16) -> u16 {
        params
            .iter()
            .nth(index)
            .and_then(|values| values.first())
            .copied()
            .unwrap_or(default)
    }

    fn sgr(&mut self, params: &Params) {
        let groups: Vec<Vec<u16>> = params.iter().map(|group| group.to_vec()).collect();
        let groups = if groups.is_empty() {
            vec![vec![0]]
        } else {
            groups
        };
        let mut foreground = *self.foreground;
        let mut background = *self.background;
        let mut attributes = *self.attributes;
        let mut index = 0;

        // SGR parameters may be semicolon-separated or grouped with colons.
        while index < groups.len() {
            let group = &groups[index];
            let code = group.first().copied().unwrap_or(0);

            if code == 38 || code == 48 {
                let color = if group.len() > 1 {
                    match group[1] {
                        5 if group.len() >= 3 => Some(Color::Indexed(group[2].min(255) as u8)),
                        2 => {
                            let component_start = if group.len() >= 6 && group[2] == 0 {
                                3
                            } else {
                                2
                            };
                            (group.len() >= component_start + 3).then(|| Color::Rgb {
                                r: group[component_start].min(255) as u8,
                                g: group[component_start + 1].min(255) as u8,
                                b: group[component_start + 2].min(255) as u8,
                            })
                        }
                        _ => None,
                    }
                } else if index + 2 < groups.len() && groups[index + 1].first().copied() == Some(5)
                {
                    index += 2;
                    Some(Color::Indexed(
                        groups[index].first().copied().unwrap_or(0).min(255) as u8,
                    ))
                } else if index + 4 < groups.len() && groups[index + 1].first().copied() == Some(2)
                {
                    let red = groups[index + 2].first().copied().unwrap_or(0);
                    let green = groups[index + 3].first().copied().unwrap_or(0);
                    let blue = groups[index + 4].first().copied().unwrap_or(0);
                    index += 4;
                    Some(Color::Rgb {
                        r: red.min(255) as u8,
                        g: green.min(255) as u8,
                        b: blue.min(255) as u8,
                    })
                } else {
                    None
                };

                if let Some(color) = color {
                    if code == 38 {
                        foreground = color;
                    } else {
                        background = color;
                    }
                }
                index += 1;
                continue;
            }

            match code {
                0 => {
                    foreground = Color::Default;
                    background = Color::Default;
                    attributes = Attributes::empty();
                }
                1 => attributes.insert(Attributes::BOLD),
                2 => attributes.insert(Attributes::FAINT),
                3 => attributes.insert(Attributes::ITALIC),
                4 => attributes.insert(Attributes::UNDERLINE),
                5 | 6 => attributes.insert(Attributes::BLINK),
                7 => attributes.insert(Attributes::INVERSE),
                8 => attributes.insert(Attributes::HIDDEN),
                9 => attributes.insert(Attributes::STRIKETHROUGH),
                22 => {
                    attributes.remove(Attributes::BOLD);
                    attributes.remove(Attributes::FAINT);
                }
                23 => attributes.remove(Attributes::ITALIC),
                24 => attributes.remove(Attributes::UNDERLINE),
                25 => attributes.remove(Attributes::BLINK),
                27 => attributes.remove(Attributes::INVERSE),
                28 => attributes.remove(Attributes::HIDDEN),
                29 => attributes.remove(Attributes::STRIKETHROUGH),
                30..=37 => foreground = Color::Indexed((code - 30) as u8),
                39 => foreground = Color::Default,
                40..=47 => background = Color::Indexed((code - 40) as u8),
                49 => background = Color::Default,
                90..=97 => foreground = Color::Indexed((code - 90 + 8) as u8),
                100..=107 => background = Color::Indexed((code - 100 + 8) as u8),
                _ => {}
            }
            index += 1;
        }

        *self.foreground = foreground;
        *self.background = background;
        *self.attributes = attributes;
        self.screen.set_foreground(foreground);
        self.screen.set_background(background);
        self.screen.set_attributes(attributes);
    }
}

impl Perform for Dispatcher<'_> {
    fn print(&mut self, character: char) {
        let (top, bottom) = self.screen.scroll_region();
        if self.screen.will_wrap(character) && top == 0 && self.screen.cursor().row == bottom {
            if let Some(row) = self.screen.row_cells(0) {
                self.scrolled_rows.push((row.to_vec(), true));
            }
        }
        self.screen.set_hyperlink(*self.active_hyperlink);
        self.screen.put_char(character);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\x08' => self.screen.backspace(),
            b'\x09' => self.screen.put_char('\t'),
            b'\x0a' | b'\x0b' | b'\x0c' => self.line_feed(),
            b'\x0d' => self.screen.carriage_return(),
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], ignore: bool, byte: u8) {
        if ignore || !intermediates.is_empty() {
            return;
        }

        match byte {
            // DECSC / DECRC: save and restore cursor position.
            b'7' => {
                let position = self.screen.cursor();
                *self.saved_cursor = Some((position.column, position.row));
                self.screen.save_cursor();
            }
            b'8' => {
                if let Some((column, row)) = *self.saved_cursor {
                    self.screen.set_cursor(column, row);
                } else {
                    self.screen.restore_cursor();
                }
            }
            // IND / NEL / RI.
            b'D' => self.line_feed(),
            b'E' => {
                self.screen.carriage_return();
                self.line_feed();
            }
            b'M' => {
                let (top, _) = self.screen.scroll_region();
                let cursor = self.screen.cursor();
                if cursor.row == top {
                    self.screen.scroll_region_down(1);
                } else {
                    self.screen
                        .set_cursor(cursor.column, cursor.row.saturating_sub(1));
                }
            }
            // RIS: the owner resets both screen buffers and session modes.
            b'c' => *self.reset_requested = true,
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignore: bool, action: char) {
        if ignore {
            return;
        }

        if intermediates == b"?" && matches!(action, 'h' | 'l') {
            for group in params.iter() {
                if let Some(&mode) = group.first() {
                    let enabled = action == 'h';
                    self.mode_changes.push(ModeChange { mode, enabled });
                    if mode == 6 {
                        *self.origin_mode = enabled;
                        let (top, _) = self.screen.scroll_region();
                        self.screen.set_cursor(0, if enabled { top } else { 0 });
                    }
                }
            }
            return;
        }

        if !intermediates.is_empty() {
            return;
        }

        let first = Self::parameter(params, 0, 1).max(1) as usize;
        let cursor = self.screen.cursor();

        let (scroll_top, scroll_bottom) = self.screen.scroll_region();
        let vertical_min = if *self.origin_mode { scroll_top } else { 0 };
        let vertical_max = if *self.origin_mode {
            scroll_bottom
        } else {
            self.screen.rows() - 1
        };

        match action {
            'A' => self.screen.set_cursor(
                cursor.column,
                cursor.row.saturating_sub(first).max(vertical_min),
            ),
            'B' => self.screen.set_cursor(
                cursor.column,
                cursor.row.saturating_add(first).min(vertical_max),
            ),
            'C' => self
                .screen
                .set_cursor(cursor.column.saturating_add(first), cursor.row),
            'D' => self
                .screen
                .set_cursor(cursor.column.saturating_sub(first), cursor.row),
            'E' => self
                .screen
                .set_cursor(0, cursor.row.saturating_add(first).min(vertical_max)),
            'F' => self
                .screen
                .set_cursor(0, cursor.row.saturating_sub(first).max(vertical_min)),
            'G' => self.screen.set_cursor(first.saturating_sub(1), cursor.row),
            'd' => {
                let row = Self::parameter(params, 0, 1).max(1) as usize - 1;
                let row = if *self.origin_mode {
                    scroll_top + row
                } else {
                    row
                };
                self.screen.set_cursor(cursor.column, row.min(vertical_max));
            }
            'H' | 'f' => {
                let row = Self::parameter(params, 0, 1).max(1) as usize - 1;
                let row = if *self.origin_mode {
                    scroll_top + row
                } else {
                    row
                };
                let column = Self::parameter(params, 1, 1).max(1) as usize - 1;
                self.screen.set_cursor(column, row.min(vertical_max));
            }
            'J' => {
                let mode = Self::parameter(params, 0, 0);
                if mode == 3 {
                    *self.clear_scrollback = true;
                } else {
                    self.screen.erase_display(mode);
                }
            }
            'K' => self.screen.erase_line(Self::parameter(params, 0, 0)),
            '@' => self.screen.insert_chars(first),
            'P' => self.screen.delete_chars(first),
            'X' => self.screen.erase_chars(first),
            'L' => self.screen.insert_lines(first),
            'M' => self.screen.delete_lines(first),
            'S' => self.scroll_up(first),
            'T' => self.screen.scroll_region_down(first),
            'r' => {
                let top = Self::parameter(params, 0, 1).max(1) as usize - 1;
                let bottom =
                    Self::parameter(params, 1, self.screen.rows() as u16).max(1) as usize - 1;
                self.screen.set_scroll_region(top, bottom);
                if *self.origin_mode {
                    self.screen.set_cursor(0, top);
                }
            }
            'm' => self.sgr(params),
            's' => {
                let position = self.screen.cursor();
                *self.saved_cursor = Some((position.column, position.row));
                self.screen.save_cursor();
            }
            'u' => {
                if let Some((column, row)) = *self.saved_cursor {
                    self.screen.set_cursor(column, row);
                } else {
                    self.screen.restore_cursor();
                }
            }
            _ => {}
        }
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], _bell_terminated: bool) {
        // OSC 8 ; parameters ; URI. Empty URI closes the active hyperlink.
        if params.first().copied() != Some(&b"8"[..]) || params.len() < 3 {
            return;
        }

        let Ok(uri) = std::str::from_utf8(params[2]) else {
            return;
        };
        if uri.is_empty() {
            *self.active_hyperlink = None;
            self.screen.set_hyperlink(None);
            return;
        }
        if uri.len() > 2048 || uri.chars().any(char::is_control) {
            return;
        }

        let existing = self
            .hyperlinks
            .iter()
            .find_map(|(id, stored_uri)| (stored_uri == uri).then_some(*id));
        let id = if let Some(id) = existing {
            id
        } else {
            if self.hyperlinks.len() >= MAX_HYPERLINKS {
                *self.active_hyperlink = None;
                self.screen.set_hyperlink(None);
                return;
            }
            let id = *self.next_hyperlink_id;
            *self.next_hyperlink_id = self.next_hyperlink_id.wrapping_add(1).max(1);
            self.hyperlinks.insert(id, uri.to_owned());
            id
        };
        *self.active_hyperlink = Some(id);
        self.screen.set_hyperlink(Some(id));
    }

    fn hook(&mut self, _params: &Params, _intermediates: &[u8], _ignore: bool, _action: char) {}
    fn put(&mut self, _byte: u8) {}
    fn unhook(&mut self) {}

    fn terminated(&self) -> bool {
        !self.mode_changes.is_empty() || *self.reset_requested
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_text_and_control_characters() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(8, 2).unwrap();
        parser.advance_str(&mut screen, "hello\rX");
        assert_eq!(screen.cell(0, 0).unwrap().character, 'X');
        assert_eq!(screen.cell(1, 0).unwrap().character, 'e');
        assert_eq!(screen.cell(4, 0).unwrap().character, 'o');
    }

    #[test]
    fn dec_origin_mode_offsets_and_clamps_cursor_to_scroll_region() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(8, 5).unwrap();
        parser.advance_str(&mut screen, "\x1b[2;4r\x1b[?6h\x1b[1;1HX");
        assert_eq!(screen.cell(0, 1).unwrap().character, 'X');
        parser.advance_str(&mut screen, "\x1b[99B");
        assert_eq!(screen.cursor().row, 3);
        parser.advance_str(&mut screen, "\x1b[99A");
        assert_eq!(screen.cursor().row, 1);
        parser.advance_str(&mut screen, "\x1b[?6l\x1b[1;1HY");
        assert_eq!(screen.cell(0, 0).unwrap().character, 'Y');
    }

    #[test]
    fn esc_save_restore_preserves_cursor_position() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(4, 3).unwrap();
        parser.advance_str(&mut screen, "\x1b[2;3H\x1b7\x1b[1;1HX\x1b8Y");

        assert_eq!(screen.cell(0, 0).unwrap().character, 'X');
        assert_eq!(screen.cell(2, 1).unwrap().character, 'Y');
        assert_eq!(
            screen.cursor(),
            underterm_core::Cursor { column: 3, row: 1 }
        );
    }

    #[test]
    fn index_next_line_and_reverse_index_obey_scroll_region() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(3, 3).unwrap();
        parser.advance_str(&mut screen, "A\r\nB\r\nC");
        parser.advance_str(&mut screen, "\x1b[2;3r\x1b[2;1H\x1bM");

        assert_eq!(screen.cell(0, 0).unwrap().character, 'A');
        assert_eq!(screen.cell(0, 1).unwrap().character, ' ');
        assert_eq!(screen.cell(0, 2).unwrap().character, 'B');

        parser.advance_str(&mut screen, "\x1b[3;1H\x1bD");
        assert_eq!(screen.cell(0, 1).unwrap().character, 'B');
        assert_eq!(screen.cell(0, 2).unwrap().character, ' ');
    }

    #[test]
    fn parses_cursor_position_and_erase_line() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(8, 2).unwrap();
        parser.advance_str(&mut screen, "abcdef\x1b[3;2H\x1b[K");
        assert_eq!(screen.cell(0, 0).unwrap().character, 'a');
        assert_eq!(screen.cell(1, 0).unwrap().character, 'b');
        assert_eq!(screen.cell(1, 2), None);
        assert_eq!(screen.cell(1, 1).unwrap().character, ' ');
    }

    #[test]
    fn parses_insert_delete_and_erase_character_sequences() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(8, 2).unwrap();
        parser.advance_str(&mut screen, "ABCDE\x1b[2G\x1b[2@");
        assert_eq!(screen.cell(1, 0).unwrap().character, ' ');
        assert_eq!(screen.cell(3, 0).unwrap().character, 'B');
        parser.advance_str(&mut screen, "\x1b[2P");
        assert_eq!(screen.cell(1, 0).unwrap().character, 'B');
        parser.advance_str(&mut screen, "\x1b[2X");
        assert_eq!(screen.cell(1, 0).unwrap().character, ' ');
        assert_eq!(screen.cell(2, 0).unwrap().character, ' ');
    }

    #[test]
    fn parses_scrolling_region_and_scroll_commands() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(4, 4).unwrap();
        parser.advance_str(&mut screen, "A\r\nB\r\nC\r\nD");
        parser.advance_str(&mut screen, "\x1b[2;3r\x1b[3;1H\x1b[S");
        assert_eq!(screen.cell(0, 0).unwrap().character, 'A');
        assert_eq!(screen.cell(0, 1).unwrap().character, 'C');
        assert_eq!(screen.cell(0, 2).unwrap().character, ' ');
        assert_eq!(screen.cell(0, 3).unwrap().character, 'D');
    }

    #[test]
    fn parses_colon_separated_true_colour_sgr() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(4, 1).unwrap();
        parser.advance_str(&mut screen, "\x1b[38:2::12:34:56mX");
        assert_eq!(
            screen.cell(0, 0).unwrap().foreground,
            Color::Rgb {
                r: 12,
                g: 34,
                b: 56
            }
        );
    }

    #[test]
    fn parses_sgr_true_colour() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(8, 2).unwrap();
        parser.advance_str(&mut screen, "\x1b[38;2;12;34;56mR");
        assert_eq!(
            screen.cell(0, 0).unwrap().foreground,
            Color::Rgb {
                r: 12,
                g: 34,
                b: 56
            }
        );
        parser.advance_str(&mut screen, "\x1b[1mB");
        assert_eq!(
            screen.cell(1, 0).unwrap().foreground,
            Color::Rgb {
                r: 12,
                g: 34,
                b: 56
            }
        );
        assert!(
            screen
                .cell(1, 0)
                .unwrap()
                .attributes
                .contains(Attributes::BOLD)
        );
    }

    #[test]
    fn escape_sequences_can_be_split_across_chunks() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(8, 2).unwrap();
        parser.advance(&mut screen, b"\x1b[");
        parser.advance(&mut screen, b"2;3H");
        parser.advance_str(&mut screen, "X");
        assert_eq!(screen.cell(2, 1).unwrap().character, 'X');
    }

    #[test]
    fn osc8_hyperlinks_are_attached_to_cells_and_can_be_closed() {
        let mut parser = TerminalParser::new();
        let mut screen = Screen::new(12, 1).unwrap();
        parser.advance_str(
            &mut screen,
            "go \x1b]8;;https://example.com\x1b\\link\x1b]8;;\x1b\\ end",
        );

        let link_id = screen.cell(3, 0).unwrap().hyperlink.unwrap();
        assert_eq!(parser.hyperlink(link_id), Some("https://example.com"));
        assert_eq!(screen.cell(7, 0).unwrap().hyperlink, None);
    }
}
