//! Terminal input sessions for interactive applications.

mod event;
#[cfg(test)]
mod parser;
mod terminal;

pub use event::{KeyCode, KeyEvent};
pub use terminal::TerminalInput;
