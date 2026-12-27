//! Keyboard, paste and focus-event encoding for terminal input.

use crate::TerminalModes;

/// Logical key events understood by the terminal input encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Character(char),
    Enter,
    Tab,
    Backspace,
    Escape,
    Up,
    Down,
    Right,
    Left,
    Home,
    End,
    Insert,
    Delete,
    PageUp,
    PageDown,
}

/// Xterm modifier state. The encoded parameter is 1 + Shift + 2*Alt + 4*Ctrl.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    pub shift: bool,
    pub alt: bool,
    pub control: bool,
}

impl KeyModifiers {
    fn parameter(self) -> u8 {
        1 + u8::from(self.shift) + 2 * u8::from(self.alt) + 4 * u8::from(self.control)
    }

    fn any(self) -> bool {
        self.shift || self.alt || self.control
    }
}

pub(super) fn encode_key(key: Key, modifiers: KeyModifiers, modes: TerminalModes) -> Vec<u8> {
    let mut output = Vec::with_capacity(16);
    match key {
        Key::Character(character) => {
            if modifiers.alt {
                output.push(0x1b);
            }
            if modifiers.control {
                if let Some(byte) = control_byte(character) {
                    output.push(byte);
                    return output;
                }
            }
            let mut buffer = [0; 4];
            output.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
        }
        Key::Enter => output.extend_from_slice(b"\r"),
        Key::Tab if modifiers.shift && !modifiers.alt && !modifiers.control => {
            output.extend_from_slice(b"\x1b[Z");
        }
        Key::Tab => {
            if modifiers.alt {
                output.push(0x1b);
            }
            output.push(b'\t');
        }
        Key::Backspace => output.push(0x7f),
        Key::Escape => output.push(0x1b),
        Key::Up | Key::Down | Key::Right | Key::Left => {
            let final_byte = match key {
                Key::Up => b'A',
                Key::Down => b'B',
                Key::Right => b'C',
                Key::Left => b'D',
                _ => unreachable!(),
            };
            if modifiers.any() {
                output.extend_from_slice(
                    format!("\x1b[1;{}{}", modifiers.parameter(), final_byte as char).as_bytes(),
                );
            } else if modes.application_cursor_keys {
                output.extend_from_slice(&[0x1b, b'O', final_byte]);
            } else {
                output.extend_from_slice(&[0x1b, b'[', final_byte]);
            }
        }
        Key::Home | Key::End => {
            let final_byte = if key == Key::Home { b'H' } else { b'F' };
            if modifiers.any() {
                output.extend_from_slice(
                    format!("\x1b[1;{}{}", modifiers.parameter(), final_byte as char).as_bytes(),
                );
            } else {
                output.extend_from_slice(&[0x1b, b'[', final_byte]);
            }
        }
        Key::Insert | Key::Delete | Key::PageUp | Key::PageDown => {
            let code = match key {
                Key::Insert => 2,
                Key::Delete => 3,
                Key::PageUp => 5,
                Key::PageDown => 6,
                _ => unreachable!(),
            };
            let sequence = if modifiers.any() {
                format!("\x1b[{code};{}~", modifiers.parameter())
            } else {
                format!("\x1b[{code}~")
            };
            output.extend_from_slice(sequence.as_bytes());
        }
    }
    output
}

pub(super) fn encode_paste(text: &str, modes: TerminalModes) -> Vec<u8> {
    let mut output = Vec::with_capacity(text.len() + 16);
    if modes.bracketed_paste {
        output.extend_from_slice(b"\x1b[200~");
    }
    output.extend_from_slice(text.as_bytes());
    if modes.bracketed_paste {
        output.extend_from_slice(b"\x1b[201~");
    }
    output
}

pub(super) fn encode_focus_event(focused: bool, modes: TerminalModes) -> Option<Vec<u8>> {
    modes
        .focus_reporting
        .then(|| if focused { b"\x1b[I".to_vec() } else { b"\x1b[O".to_vec() })
}

fn control_byte(character: char) -> Option<u8> {
    if character == ' ' || character == '@' {
        return Some(0);
    }
    if character == '?' {
        return Some(0x7f);
    }

    let upper = character.to_ascii_uppercase();
    if upper.is_ascii_uppercase() || ('['..='_').contains(&upper) {
        return Some((upper as u8) & 0x1f);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modes() -> TerminalModes {
        TerminalModes::default()
    }

    #[test]
    fn cursor_keys_follow_application_mode() {
        assert_eq!(
            encode_key(Key::Up, KeyModifiers::default(), modes()),
            b"\x1b[A"
        );
        let mut application = modes();
        application.application_cursor_keys = true;
        assert_eq!(
            encode_key(Key::Up, KeyModifiers::default(), application),
            b"\x1bOA"
        );
    }

    #[test]
    fn modified_cursor_keys_use_xterm_modifier_parameter() {
        let modifiers = KeyModifiers {
            shift: true,
            alt: false,
            control: true,
        };
        assert_eq!(
            encode_key(Key::Left, modifiers, modes()),
            b"\x1b[1;6D"
        );
    }

    #[test]
    fn bracketed_paste_wraps_payload_only_when_enabled() {
        assert_eq!(encode_paste("hello", modes()), b"hello");
        let mut bracketed = modes();
        bracketed.bracketed_paste = true;
        assert_eq!(
            encode_paste("hello", bracketed),
            b"\x1b[200~hello\x1b[201~"
        );
    }

    #[test]
    fn focus_events_respect_focus_reporting_mode() {
        assert_eq!(encode_focus_event(true, modes()), None);
        let mut focus = modes();
        focus.focus_reporting = true;
        assert_eq!(encode_focus_event(true, focus), Some(b"\x1b[I".to_vec()));
        assert_eq!(encode_focus_event(false, focus), Some(b"\x1b[O".to_vec()));
    }

    #[test]
    fn control_character_encoding_maps_ascii_letters() {
        assert_eq!(
            encode_key(
                Key::Character('c'),
                KeyModifiers {
                    control: true,
                    ..KeyModifiers::default()
                },
                modes()
            ),
            vec![3]
        );
    }
}
