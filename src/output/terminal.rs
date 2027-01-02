use std::io::{self, Write};

use super::{CellPosition, ansi, diff};
use crate::renderer::{Frame, Glyph};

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
    NeedsClear,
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
    buffer: Vec<u8>,
    previous: Vec<Glyph>,
    last_size: Option<(usize, usize)>,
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
            buffer: Vec::new(),
            previous: Vec::new(),
            last_size: None,
            state: SessionState::Entering,
        };
        for command in [ENTER_SCREEN, HIDE_CURSOR, CLEAR_SCREEN, HOME] {
            session.output.write_all(command)?;
        }
        session.output.flush()?;
        session.state = SessionState::Active;
        Ok(session)
    }

    /// Marks the screen for clearing before the next valid frame.
    ///
    /// Call this when a resize prevents drawing, even if the terminal later
    /// returns to its previous size. Repeated calls schedule a single clear
    /// and perform no I/O.
    pub fn invalidate(&mut self) {
        self.state = SessionState::NeedsClear;
    }

    /// Presents a frame at the top left, flushing only when bytes are sent.
    ///
    /// The first frame is written in full. Subsequent frames update changed
    /// spans, including spaces that erase old glyphs. An identical frame
    /// skips both the write and the flush. A resize or [Self::invalidate]
    /// forces a clear and a full redraw, even if the glyphs match.
    ///
    /// Use [`available_frame_size`](super::available_frame_size) to check
    /// the fit. If there is no space, call [Self::invalidate] and skip the frame.
    ///
    /// # Errors
    ///
    /// Invalid ANSI dimensions and buffer allocation failures are reported
    /// before writing. A failed write or flush leaves the previous frame
    /// unchanged and forces a full redraw on the next valid call.
    pub fn present(&mut self, frame: Frame<'_>) -> io::Result<()> {
        let size = (frame.width(), frame.height());
        self.buffer.clear();
        let clear = matches!(self.state, SessionState::NeedsClear)
            || self.last_size.is_some_and(|last| last != size);
        if clear || self.last_size.is_none() {
            self.encode_full(frame, clear)?;
        } else {
            diff::write_changes(&mut self.buffer, &self.previous, frame)?;
            if self.buffer.is_empty() {
                return Ok(());
            }
        }

        // Once output starts, the screen is uncertain until the flush succeeds.
        self.invalidate();
        self.output.write_all(&self.buffer)?;
        self.output.flush()?;
        self.previous.clear();
        self.previous.extend_from_slice(frame.glyphs());
        self.last_size = Some(size);
        self.state = SessionState::Active;
        Ok(())
    }

    fn encode_full(&mut self, frame: Frame<'_>, clear: bool) -> io::Result<()> {
        let origin = CellPosition::new(0, 0);
        ansi::validate_frame(frame, origin)?;

        // Reserve before writing so committing the new snapshot cannot allocate.
        // Merging short gaps keeps each later update within the full row budget.
        let cells = frame.glyphs().len();
        self.previous
            .try_reserve(cells.saturating_sub(self.previous.len()))
            .map_err(|_| io::ErrorKind::OutOfMemory)?;
        self.buffer
            .try_reserve(cells + frame.height() * ansi::MAX_CURSOR_LEN + CLEAR_SCREEN.len())
            .map_err(|_| io::ErrorKind::OutOfMemory)?;
        if clear {
            self.buffer.extend_from_slice(CLEAR_SCREEN);
        }
        ansi::write_rows(&mut self.buffer, frame, origin)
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
