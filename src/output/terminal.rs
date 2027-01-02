use std::io::{self, Write};

#[cfg(test)]
mod tests;

const ENTER_SCREEN: &[u8] = b"\x1b[?1049h";
const HIDE_CURSOR: &[u8] = b"\x1b[?25l";
const CLEAR_SCREEN: &[u8] = b"\x1b[2J";
const HOME: &[u8] = b"\x1b[H";
const SHOW_CURSOR: &[u8] = b"\x1b[?25h";
const LEAVE_SCREEN: &[u8] = b"\x1b[?1049l";

enum SessionState {
    Entering,
    Active,
    Closed,
}

/// An ANSI alternate-screen session that owns its writer.
///
/// Start on the main screen with a visible cursor. Use one session at a time
/// and give it exclusive access to an ANSI-capable destination. Pass a mutable
/// reference to keep the writer after the session ends.
///
/// Call [`finish`](Self::finish) to report cleanup errors. Dropping an open
/// session attempts the same cleanup but discards errors. Forced termination
/// can skip destructors. This type does not change input modes or handle signals.
///
/// ```rust
/// use ascirox::output::Terminal;
///
/// let mut bytes = Vec::new();
/// let session = Terminal::enter(&mut bytes)?;
/// session.finish()?;
/// assert!(bytes.ends_with(b"\x1b[?25h\x1b[?1049l"));
/// # Ok::<(), std::io::Error>(())
/// ```
#[must_use = "keep the session alive until the last frame and call finish to check cleanup"]
pub struct Terminal<W: Write> {
    output: W,
    state: SessionState,
}

impl<W: Write> Terminal<W> {
    /// Switches to the alternate screen, hides the cursor, clears the screen
    /// and moves to its top-left cell. Flushes before returning.
    ///
    /// # Errors
    ///
    /// If a write or flush fails, attempts to restore the terminal and returns
    /// the original error.
    pub fn enter(output: W) -> io::Result<Self> {
        // Install the cleanup guard before the first potentially partial write.
        let mut session = Self {
            output,
            state: SessionState::Entering,
        };
        for command in [ENTER_SCREEN, HIDE_CURSOR, CLEAR_SCREEN, HOME] {
            session.output.write_all(command)?;
        }
        session.output.flush()?;
        session.state = SessionState::Active;
        Ok(session)
    }

    /// Shows the cursor, returns to the main screen and flushes the writer.
    ///
    /// # Errors
    ///
    /// Attempts every cleanup step once and returns the first error.
    ///
    /// ```compile_fail
    /// use ascirox::output::Terminal;
    /// let session = Terminal::enter(Vec::new()).unwrap();
    /// session.finish().unwrap();
    /// session.finish().unwrap();
    /// ```
    pub fn finish(mut self) -> io::Result<()> {
        self.restore()
    }

    fn restore(&mut self) -> io::Result<()> {
        if matches!(self.state, SessionState::Closed) {
            return Ok(());
        }
        // Drop also runs after finish, even if a cleanup step fails.
        self.state = SessionState::Closed;
        let cursor = self.output.write_all(SHOW_CURSOR);
        let screen = self.output.write_all(LEAVE_SCREEN);
        let flush = self.output.flush();
        cursor.and(screen).and(flush)
    }
}

impl<W: Write> Drop for Terminal<W> {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}
