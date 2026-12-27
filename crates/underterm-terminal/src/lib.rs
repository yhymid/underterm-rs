//! Terminal state orchestration.
//!
//! This crate joins the screen model, VT parser and bounded scrollback store.
//! It deliberately does not own a PTY or window; those remain independent
//! layers so frontends can control their event loops.

use underterm_core::{Screen, ScreenError};
use underterm_parser::{ModeChange, TerminalParser};
use underterm_scrollback::{HistoryRow, Scrollback};

mod input;
pub use input::{Key, KeyModifiers, MouseButton, MouseEvent, WheelDirection};

/// Mouse tracking protocol currently selected by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MouseTracking {
    #[default]
    Disabled,
    Basic,
    ButtonMotion,
    AnyMotion,
}

/// DEC/xterm modes exposed to input and window-system frontends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalModes {
    pub application_cursor_keys: bool,
    pub wraparound: bool,
    pub origin_mode: bool,
    pub cursor_visible: bool,
    pub bracketed_paste: bool,
    pub focus_reporting: bool,
    pub sgr_mouse: bool,
    pub mouse_tracking: MouseTracking,
}

impl Default for TerminalModes {
    fn default() -> Self {
        Self {
            application_cursor_keys: false,
            wraparound: true,
            origin_mode: false,
            cursor_visible: true,
            bracketed_paste: false,
            focus_reporting: false,
            sgr_mouse: false,
            mouse_tracking: MouseTracking::Disabled,
        }
    }
}

/// A complete in-memory terminal state with primary and alternate screens.
pub struct Terminal {
    primary: Screen,
    alternate: Screen,
    parser: TerminalParser,
    scrollback: Scrollback,
    alternate_active: bool,
    modes: TerminalModes,
}

impl Terminal {
    /// Create a terminal with identical primary/alternate screen dimensions.
    pub fn new(columns: usize, rows: usize, scrollback_limit: usize) -> Result<Self, ScreenError> {
        Ok(Self {
            primary: Screen::new(columns, rows)?,
            alternate: Screen::new(columns, rows)?,
            parser: TerminalParser::new(),
            scrollback: Scrollback::new(scrollback_limit),
            alternate_active: false,
            modes: TerminalModes::default(),
        })
    }

    /// Feed bytes from the PTY into the parser and active screen.
    pub fn feed(&mut self, bytes: &[u8]) {
        let mut offset = 0;
        while offset < bytes.len() {
            let was_alternate = self.alternate_active;
            let consumed = if was_alternate {
                self.parser
                    .advance_until_mode_change(&mut self.alternate, &bytes[offset..])
            } else {
                self.parser
                    .advance_until_mode_change(&mut self.primary, &bytes[offset..])
            };
            if consumed == 0 {
                break;
            }
            offset += consumed;

            if self.parser.take_reset_request() {
                self.primary.clear();
                self.alternate.clear();
                self.scrollback.clear();
                self.alternate_active = false;
                self.modes = TerminalModes::default();
                self.parser.reset();
                continue;
            }

            let scrolled = self.parser.take_scrolled_rows();
            if !was_alternate {
                for (cells, soft_wrapped) in scrolled {
                    self.scrollback.push(HistoryRow::new(cells, soft_wrapped));
                }
            }
            if self.parser.take_clear_scrollback() {
                self.scrollback.clear();
            }

            for change in self.parser.take_mode_changes() {
                self.apply_mode_change(change);
            }
        }
    }

    fn apply_mode_change(&mut self, change: ModeChange) {
        match change.mode {
            1 => self.modes.application_cursor_keys = change.enabled,
            6 => self.modes.origin_mode = change.enabled,
            7 => {
                self.modes.wraparound = change.enabled;
                self.primary.set_wraparound(change.enabled);
                self.alternate.set_wraparound(change.enabled);
            }
            25 => self.modes.cursor_visible = change.enabled,
            47 => self.set_alternate_screen(change.enabled, false),
            1047 => self.set_alternate_screen(change.enabled, change.enabled),
            1049 => self.set_alternate_screen(change.enabled, change.enabled),
            1000 => {
                if change.enabled {
                    self.modes.mouse_tracking = MouseTracking::Basic;
                } else if self.modes.mouse_tracking == MouseTracking::Basic {
                    self.modes.mouse_tracking = MouseTracking::Disabled;
                }
            }
            1002 => {
                if change.enabled {
                    self.modes.mouse_tracking = MouseTracking::ButtonMotion;
                } else if self.modes.mouse_tracking == MouseTracking::ButtonMotion {
                    self.modes.mouse_tracking = MouseTracking::Disabled;
                }
            }
            1003 => {
                if change.enabled {
                    self.modes.mouse_tracking = MouseTracking::AnyMotion;
                } else if self.modes.mouse_tracking == MouseTracking::AnyMotion {
                    self.modes.mouse_tracking = MouseTracking::Disabled;
                }
            }
            1004 => self.modes.focus_reporting = change.enabled,
            1006 => self.modes.sgr_mouse = change.enabled,
            2004 => self.modes.bracketed_paste = change.enabled,
            _ => {}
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

    #[must_use]
    pub const fn modes(&self) -> TerminalModes {
        self.modes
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

    /// Encode a key event according to the active DEC input modes.
    #[must_use]
    pub fn encode_key(&self, key: Key, modifiers: KeyModifiers) -> Vec<u8> {
        input::encode_key(key, modifiers, self.modes)
    }

    /// Encode pasted text, adding bracketed-paste delimiters when enabled.
    #[must_use]
    pub fn encode_paste(&self, text: &str) -> Vec<u8> {
        input::encode_paste(text, self.modes)
    }

    /// Encode a focus-in/out event when focus reporting is enabled.
    #[must_use]
    pub fn encode_focus_event(&self, focused: bool) -> Option<Vec<u8>> {
        input::encode_focus_event(focused, self.modes)
    }

    /// Encode a mouse event if the active mouse tracking mode requests it.
    #[must_use]
    pub fn encode_mouse_event(&self, event: MouseEvent) -> Option<Vec<u8>> {
        input::encode_mouse_event(event, self.modes)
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
    fn ris_resets_screens_scrollback_and_terminal_modes() {
        let mut terminal = Terminal::new(4, 1, 8).unwrap();
        terminal.feed_str("A\\r\\nB");
        assert_eq!(terminal.scrollback().len(), 1);

        terminal.feed_str("\\x1b[?1h\\x1b[?2004h\\x1b[?1049hALT");
        assert!(terminal.is_alternate_screen_active());
        assert!(terminal.modes().application_cursor_keys);
        assert!(terminal.modes().bracketed_paste);

        terminal.feed_str("\\x1bc");

        assert!(!terminal.is_alternate_screen_active());
        assert_eq!(terminal.scrollback().len(), 0);
        assert_eq!(terminal.modes(), TerminalModes::default());
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, ' ');
        terminal.feed_str("R");
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'R');
    }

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
    fn erase_display_three_clears_history_without_erasing_visible_screen() {
        let mut terminal = Terminal::new(4, 1, 8).unwrap();
        terminal.feed_str("A\r\nB");
        assert_eq!(terminal.scrollback().len(), 1);
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'B');

        terminal.feed_str("\x1b[3J");

        assert!(terminal.scrollback().is_empty());
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'B');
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
    fn dec_private_modes_switch_alternate_screen_mid_stream() {
        let mut terminal = Terminal::new(12, 2, 8).unwrap();
        terminal.feed_str("primary");
        terminal.feed_str("\x1b[?1049halt-screen\x1b[?1049l-restored");

        assert!(!terminal.is_alternate_screen_active());
        assert_eq!(terminal.screen().cell(0, 0).unwrap().character, 'p');
        assert_eq!(terminal.screen().cell(7, 0).unwrap().character, '-');
        assert_eq!(terminal.modes().cursor_visible, true);
    }

    #[test]
    fn dec_private_input_modes_are_exposed_to_frontend() {
        let mut terminal = Terminal::new(12, 2, 8).unwrap();
        terminal.feed_str("\x1b[?1h\x1b[?2004h\x1b[?1002h\x1b[?1006h");

        let modes = terminal.modes();
        assert!(modes.application_cursor_keys);
        assert!(modes.bracketed_paste);
        assert!(modes.sgr_mouse);
        assert_eq!(modes.mouse_tracking, MouseTracking::ButtonMotion);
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
