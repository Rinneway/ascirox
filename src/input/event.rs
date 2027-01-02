use std::num::NonZeroU16;

/// A logical key delivered by the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum KeyCode {
    /// A printable ASCII character, including space. Letter case is preserved.
    Char(char),
    /// The up arrow.
    Up,
    /// The down arrow.
    Down,
    /// The left arrow.
    Left,
    /// The right arrow.
    Right,
    /// The Escape key.
    Escape,
    /// Ctrl+C received as keyboard input.
    CtrlC,
}

/// One key press, possibly including repeats grouped by the terminal.
///
/// This is not a record of which keys are currently held down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct KeyEvent {
    /// The key reported by the terminal.
    pub code: KeyCode,
    /// Number of presses represented by this event. Linux reports one per event.
    pub repeat_count: NonZeroU16,
}
