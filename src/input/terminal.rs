use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use super::KeyEvent;
use crate::platform::RawMode;

static INPUT_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Temporarily disables line editing and echo on standard input.
///
/// [Self::enter] preserves the terminal's Ctrl+C policy. [Self::enter_interactive]
/// lets an application handle the keystroke and shut down normally. Neither
/// changes output settings or installs signal handlers.
///
/// Give the session exclusive access to the input mode and input queue.
/// Do not mix polling with other readers of the same terminal.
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
    /// The terminal keeps its existing Ctrl+C policy. Use [Self::enter_interactive]
    /// to receive Ctrl+C as a key under the standard terminal configuration.
    ///
    /// # Errors
    ///
    /// Returns [io::ErrorKind::AlreadyExists] for an overlapping Ascirox
    /// session, [io::ErrorKind::Unsupported] outside Windows and Linux, or
    /// an I/O error if standard input is redirected or setup fails.
    pub fn enter() -> io::Result<Self> {
        Self::open(false)
    }

    /// Opens a session for applications that poll and handle Ctrl+C themselves.
    ///
    /// Handle [crate::input::KeyCode::CtrlC] promptly to allow an orderly exit.
    /// On Windows this disables processed input. On Linux this disables the
    /// standard Ctrl+C interrupt character while preserving other signal keys.
    /// External signals and forced termination can still bypass cleanup.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [Self::enter].
    pub fn enter_interactive() -> io::Result<Self> {
        Self::open(true)
    }

    fn open(capture_ctrl_c: bool) -> io::Result<Self> {
        INPUT_ACTIVE
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .map_err(|_| io::ErrorKind::AlreadyExists)?;

        // Install the guard before any fallible work. If enabling only
        // partially succeeds, Drop already has the original settings.
        let mut session = Self { mode: None };
        let mode = session.mode.insert(RawMode::capture()?);
        mode.enable(capture_ctrl_c)?;
        Ok(session)
    }

    /// Polls for one key press without waiting for the next key.
    ///
    /// Returns `Ok(None)` if no complete event is ready. Each call examines at
    /// most 32 bytes or console records. Unsupported input and key releases
    /// are consumed and ignored. Poll again on the next frame.
    ///
    /// On Linux, poll regularly to distinguish Escape from arrow sequences.
    /// A lone Escape is returned after at least 30 ms with no continuation.
    /// Windows reports Escape directly.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the terminal cannot be queried or read.
    pub fn poll_event(&mut self) -> io::Result<Option<KeyEvent>> {
        // Only a successfully opened session can be borrowed by a caller.
        self.mode
            .as_mut()
            .expect("active input session")
            .poll_event()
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
