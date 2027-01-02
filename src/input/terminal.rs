use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::platform::RawMode;

static INPUT_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Temporarily disables line editing and echo on standard input.
///
/// This session preserves the terminal's existing Ctrl+C handling and output
/// settings. It does not read keys or install signal handlers. Give it
/// exclusive access to the input mode until it ends.
///
/// Call [Self::finish] to report restoration errors. Dropping an open session
/// also attempts restoration. Abrupt termination, including an unhandled
/// interrupt, can skip destructors.
#[must_use = "keep the input session alive and call finish to check restoration"]
pub struct TerminalInput {
    mode: Option<RawMode>,
}

impl TerminalInput {
    /// Saves the current mode and enables immediate input without echo.
    ///
    /// On Linux, an empty terminal read can return zero bytes. On Windows,
    /// console reads can still wait for input.
    ///
    /// # Errors
    ///
    /// Returns [io::ErrorKind::AlreadyExists] for an overlapping Ascirox
    /// session, [io::ErrorKind::Unsupported] outside Windows and Linux, or
    /// an I/O error if standard input is redirected or setup fails.
    pub fn enter() -> io::Result<Self> {
        INPUT_ACTIVE
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .map_err(|_| io::ErrorKind::AlreadyExists)?;

        // Install the guard before any fallible work. If enabling only
        // partially succeeds, Drop already has the original settings.
        let mut session = Self { mode: None };
        let mode = session.mode.insert(RawMode::capture()?);
        mode.enable()?;
        Ok(session)
    }

    /// Restores the saved mode and releases the session.
    ///
    /// # Errors
    ///
    /// Reports a restoration error. The session ends even on failure.
    ///
    /// ```compile_fail
    /// use ascirox::input::TerminalInput;
    /// let input = TerminalInput::enter().unwrap();
    /// input.finish().unwrap();
    /// input.finish().unwrap();
    /// ```
    pub fn finish(mut self) -> io::Result<()> {
        self.restore()
    }

    fn restore(&mut self) -> io::Result<()> {
        if let Some(mode) = self.mode.take() {
            mode.restore()?;
        }
        Ok(())
    }
}

impl Drop for TerminalInput {
    fn drop(&mut self) {
        let _ = self.restore();
        INPUT_ACTIVE.store(false, Ordering::Release);
    }
}
