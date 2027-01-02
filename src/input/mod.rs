//! Terminal input sessions for interactive applications.

mod event;
#[cfg(any(target_os = "linux", test))]
pub(crate) mod parser;
mod terminal;

pub use event::{KeyCode, KeyEvent};
pub use terminal::TerminalInput;
