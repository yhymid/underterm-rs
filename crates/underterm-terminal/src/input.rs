//! Keyboard, paste and focus-event encoding for terminal input.

use crate::{MouseTracking, TerminalModes};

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

/// Mouse button codes used by xterm-compatible mouse protocols.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
    WheelUp,
    WheelDown,
    WheelLeft,
    WheelRight,
    Other(u8),
}

/// Wheel direction for a mouse-wheel event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WheelDirection {
    Up,
    Down,
    Left,
    Right,
}

/// Mouse input event in zero-based cell coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseEvent {
    Press {
        button: MouseButton,
        x: u16,
        y: u16,
        modifiers: KeyModifiers,
    },
    Release {
        button: MouseButton,
        x: u16,
        y: u16,
        modifiers: KeyModifiers,
    },
    Motion {
        button: Option<MouseButton>,
        x: u16,
        y: u16,
        modifiers: KeyModifiers,
    },
    Wheel {
        direction: WheelDirection,
        x: u16,
        y: u16,
        modifiers: KeyModifiers,
    },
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
        Key::Enter => {
            if modifiers.alt {
                output.push(0x1b);
            }
            output.push(b'\r');
        }
        Key::Tab if modifiers.shift => {
            if modifiers.alt || modifiers.control {
                output.extend_from_slice(format!("\x1b[1;{}Z", modifiers.parameter()).as_bytes());
            } else {
                output.extend_from_slice(b"\x1b[Z");
            }
        }
        Key::Tab => {
            if modifiers.alt {
                output.push(0x1b);
            }
            output.push(b'\t');
        }
        Key::Backspace => {
            if modifiers.alt {
                output.push(0x1b);
            }
            output.push(0x7f);
        }
        Key::Escape => {
            if modifiers.alt {
                output.push(0x1b);
            }
            output.push(0x1b);
        }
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

pub(super) fn encode_mouse_event(event: MouseEvent, modes: TerminalModes) -> Option<Vec<u8>> {
    if modes.mouse_tracking == MouseTracking::Disabled {
        return None;
    }

    let (mut code, x, y, modifiers, is_release, is_motion, is_wheel) = match event {
        MouseEvent::Press {
            button,
            x,
            y,
            modifiers,
        } => (
            mouse_button_code(button),
            x,
            y,
            modifiers,
            false,
            false,
            false,
        ),
        MouseEvent::Release {
            button,
            x,
            y,
            modifiers,
        } => (
            mouse_button_code(button),
            x,
            y,
            modifiers,
            true,
            false,
            false,
        ),
        MouseEvent::Motion {
            button,
            x,
            y,
            modifiers,
        } => {
            let code = button.map_or(3, mouse_button_code);
            (code, x, y, modifiers, false, true, false)
        }
        MouseEvent::Wheel {
            direction,
            x,
            y,
            modifiers,
        } => {
            let button = match direction {
                WheelDirection::Up => MouseButton::WheelUp,
                WheelDirection::Down => MouseButton::WheelDown,
                WheelDirection::Left => MouseButton::WheelLeft,
                WheelDirection::Right => MouseButton::WheelRight,
            };
            (
                mouse_button_code(button),
                x,
                y,
                modifiers,
                false,
                false,
                true,
            )
        }
    };

    if is_motion {
        match modes.mouse_tracking {
            MouseTracking::Disabled | MouseTracking::Basic => return None,
            MouseTracking::ButtonMotion if code == 3 => return None,
            MouseTracking::ButtonMotion | MouseTracking::AnyMotion => {}
        }
        code |= 32;
    }
    if is_release && !modes.sgr_mouse {
        code = 3;
    }
    if modifiers.shift {
        code |= 4;
    }
    if modifiers.alt {
        code |= 8;
    }
    if modifiers.control {
        code |= 16;
    }

    let x = x.saturating_add(1);
    let y = y.saturating_add(1);
    if modes.sgr_mouse {
        let suffix = if is_release { 'm' } else { 'M' };
        Some(format!("\\x1b[<{};{};{}{}", code, x, y, suffix).into_bytes())
    } else {
        if is_wheel {
            code = code.max(64);
        }
        Some(vec![
            0x1b,
            b'[',
            b'M',
            code.saturating_add(32),
            x.min(223).saturating_add(32) as u8,
            y.min(223).saturating_add(32) as u8,
        ])
    }
}

fn mouse_button_code(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
        MouseButton::WheelUp => 64,
        MouseButton::WheelDown => 65,
        MouseButton::WheelLeft => 66,
        MouseButton::WheelRight => 67,
        MouseButton::Other(code) => code.min(127),
    }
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
    modes.focus_reporting.then(|| {
        if focused {
            b"\x1b[I".to_vec()
        } else {
            b"\x1b[O".to_vec()
        }
    })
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
        assert_eq!(encode_key(Key::Left, modifiers, modes()), b"\x1b[1;6D");
    }

    #[test]
    fn bracketed_paste_wraps_payload_only_when_enabled() {
        assert_eq!(encode_paste("hello", modes()), b"hello");
        let mut bracketed = modes();
        bracketed.bracketed_paste = true;
        assert_eq!(encode_paste("hello", bracketed), b"\x1b[200~hello\x1b[201~");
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
    fn sgr_mouse_encodes_press_release_and_motion() {
        let mut mouse = modes();
        mouse.mouse_tracking = MouseTracking::AnyMotion;
        mouse.sgr_mouse = true;
        let modifiers = KeyModifiers::default();
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Press {
                    button: MouseButton::Left,
                    x: 0,
                    y: 1,
                    modifiers,
                },
                mouse
            ),
            Some(b"\\x1b[<0;1;2M".to_vec())
        );
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Release {
                    button: MouseButton::Left,
                    x: 0,
                    y: 1,
                    modifiers,
                },
                mouse
            ),
            Some(b"\\x1b[<0;1;2m".to_vec())
        );
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Motion {
                    button: Some(MouseButton::Left),
                    x: 2,
                    y: 3,
                    modifiers,
                },
                mouse
            ),
            Some(b"\\x1b[<32;3;4M".to_vec())
        );
    }

    #[test]
    fn legacy_mouse_protocol_encodes_release_and_wheel_codes() {
        let mut mouse = modes();
        mouse.mouse_tracking = MouseTracking::Basic;
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Press {
                    button: MouseButton::Left,
                    x: 0,
                    y: 0,
                    modifiers: KeyModifiers::default()
                },
                mouse
            ),
            Some(vec![0x1b, b'[', b'M', 32, 33, 33])
        );
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Release {
                    button: MouseButton::Left,
                    x: 0,
                    y: 0,
                    modifiers: KeyModifiers::default()
                },
                mouse
            ),
            Some(vec![0x1b, b'[', b'M', 35, 33, 33])
        );
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Wheel {
                    direction: WheelDirection::Up,
                    x: 0,
                    y: 0,
                    modifiers: KeyModifiers::default()
                },
                mouse
            ),
            Some(vec![0x1b, b'[', b'M', 96, 33, 33])
        );
    }

    #[test]
    fn mouse_tracking_mode_filters_motion_events() {
        let mut mouse = modes();
        mouse.mouse_tracking = MouseTracking::Basic;
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Motion {
                    button: None,
                    x: 0,
                    y: 0,
                    modifiers: KeyModifiers::default()
                },
                mouse
            ),
            None
        );
        mouse.mouse_tracking = MouseTracking::ButtonMotion;
        assert_eq!(
            encode_mouse_event(
                MouseEvent::Motion {
                    button: None,
                    x: 0,
                    y: 0,
                    modifiers: KeyModifiers::default()
                },
                mouse
            ),
            None
        );
        mouse.mouse_tracking = MouseTracking::AnyMotion;
        assert!(
            encode_mouse_event(
                MouseEvent::Motion {
                    button: None,
                    x: 0,
                    y: 0,
                    modifiers: KeyModifiers::default()
                },
                mouse
            )
            .is_some()
        );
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
