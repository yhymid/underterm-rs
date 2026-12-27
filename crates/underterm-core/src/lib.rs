//! Platform-independent building blocks for the underterm terminal emulator.
//!
//! This crate deliberately contains no window-system, rendering, process, or
//! operating-system integration. Those concerns belong in separate crates.

mod cell;
mod screen;

pub use cell::{Attributes, Cell, Color};
pub use screen::{Cursor, Screen, ScreenError};
