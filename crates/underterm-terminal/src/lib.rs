//! Terminal state orchestration.
//!
//! This crate joins the screen model, VT parser and bounded scrollback store.
//! It deliberately does not own a PTY or window; those remain independent
//! layers so frontends can control their event loops.

use underterm_core::{Screen, ScreenError};
use underterm_parser::TerminalParser;
use underterm_scrollback::{HistoryRow, Scrollback};

/// A complete in-memory terminal state with primary and alternate screens.
pub struct Terminal {
    primary: Screen,
    alternate: Screen,
    parser: TerminalParser,
    scrollback: Scrollback,
    alternate_active: bool,
}

impl Terminal {
    /// Create a terminal with identical primary/alternate screen dimensions.
    pub fn new(
        columns: usize,
        rows: usize,
        scrollback_limit: usize,
    ) -> Result<Self, ScreenError> {
        Ok(Self {
            primary: Screen::new(columns, rows)?,
            alternate: Screen::new(columns, rows)?,
            parser: TerminalParser::new(),
            scrollback: Scrollback::new(scrollback_limit),
            alternate_active: false,
        })
    }

    /// Feed bytes from the PTY into the parser and active screen.
    pub fn feed(&mut self, bytes: &[u8]) {
        if self.alternate_active {
            self.parser.advance(&mut self.alternate, bytes);
            // Alternate-screen scrolling must never pollute primary history.
            let _ = self.parser.take_scrolled_rows();
        } else {
            self.parser.advance(&mut self.primary, bytes);
            for (cells, soft_wrapped) in self.parser.take_scrolled_rows() {
                self.scrollback
                    .push(HistoryRow::new(cells, soft_wrapped));
            }
        }
    }

    /// Feed a UTF-8 string. Primarily useful for tests and scripted output.
    pub fn feed_str(&mut self, text: &str) {
        self.feed(text.as_bytes());
    }

    #[must_use]
    pub fn screen(&self) -> &Screen {
        if self.alternate_active {
            &self.alternate
        } else {
            &self.primary
        }
    }

    pub fn screen_mut(&mut self) -> &mut Screen {
        if self.alternate_active {
            &mut self.alternate
        } else {
            &mut self.primary
        }
    }

    #[must_use]
    pub const fn is_alternate_screen_active(&self) -> bool {
        self.alternate_active
    }

    /// Switch screen buffers. The alternate buffer is optionally cleared on
    /// entry; leaving it always restores the untouched primary buffer.
    pub fn set_alternate_screen(&mut self, enabled: bool, clear_on_enter: bool) {
        if enabled && !self.alternate_active && clear_on_enter {
            self.alternate.clear();
        }
        self.alternate_active = enabled;
    }

    #[must_use]
    pub const fn scrollback(&self) -> &Scrollback {
        &self.scrollback
    }

    pub fn set_scrollback_limit(&mut self, limit: usize) {
        self.scrollback.set_limit(limit);
    }

    #[must_use]
    pub fn parser(&self) -> &TerminalParser {
        &self.parser
    }

    /// Resize both buffers. Scrollback rows are retained as historical rows;
    /// logical-line reflow will be added in a later milestone.
    pub fn resize(&mut self, columns: usize, rows: usize) -> Result<(), ScreenError> {
        self.primary.resize(columns, rows)?;
        self.alternate.resize(columns, rows)?;
        Ok(())
    }

    pub fn clear(&mut self) {
        self.primary.clear();
        self.alternate.clear();
        self.scrollback.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_screen_scrolling_is_captured_in_history() {
        let mut terminal = Terminal::new(4, 2, 8).unwrap();
        terminal.feed_str("A\r\nB\r\nC\r\nD");

        assert_eq!(terminal.scrollback().len(), 2);
        assert_eq!(
            terminal.scrollback().get(0).unwrap().cells()[0].character,
            'A'
        );
        assert_eq!(
            terminal.scrollback().get(1).unwrap().cells()[0].character,
            'B'
        );
        assert!(!terminal.scrollback().get(0).unwrap().is_soft_wrapped());
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'C');
        assert_eq!(terminal.screen().cell(0, 1).unwrap().character, 'D');
    }

    #[test]
    fn automatic_wrap_is_recorded_as_soft_wrapped_history() {
        let mut terminal = Terminal::new(3, 2, 8).unwrap();
        terminal.feed_str("ABCDEFG");

        assert_eq!(terminal.scrollback().len(), 1);
        let row = terminal.scrollback().get(0).unwrap();
        assert!(row.is_soft_wrapped());
        assert_eq!(row.cells()[0].character, 'A');
        assert_eq!(row.cells()[2].character, 'C');
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'D');
        assert_eq!(terminal.screen().cell(0, 1).unwrap().character, 'G');
    }

    #[test]
    fn alternate_screen_is_isolated_from_primary_and_scrollback() {
        let mut terminal = Terminal::new(8, 2, 8).unwrap();
        terminal.feed_str("primary");
        terminal.set_alternate_screen(true, true);
        terminal.feed_str("alternate");

        assert!(terminal.is_alternate_screen_active());
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'a');
        terminal.set_alternate_screen(false, false);
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'p');
        assert_eq!(terminal.scrollback().len(), 0);
    }

    #[test]
    fn resize_updates_both_screen_buffers() {
        let mut terminal = Terminal::new(8, 2, 8).unwrap();
        terminal.resize(4, 3).unwrap();
        assert_eq!(terminal.screen().columns(), 4);
        assert_eq!(terminal.screen().rows(), 3);
        terminal.set_alternate_screen(true, false);
        assert_eq!(terminal.screen().columns(), 4);
        assert_eq!(terminal.screen().rows(), 3);
    }
}
