use std::time::{Duration, Instant};

use super::KeyCode;

#[cfg(test)]
mod tests;

const ESCAPE_TIMEOUT: Duration = Duration::from_millis(30);
const ESC: u8 = 0x1b;

/// The two supported arrow prefixes (CSI and SS3) have identical endings.
#[derive(Default)]
pub(crate) enum Parser {
    #[default]
    Ground,
    Escape(Instant),
    Arrow(Instant),
    Discard(Instant),
}

impl Parser {
    pub(crate) fn feed(&mut self, byte: u8, now: Instant) -> Option<KeyCode> {
        // Control keys can interrupt any incomplete sequence.
        if byte == 0x03 {
            *self = Self::Ground;
            return Some(KeyCode::CtrlC);
        }
        if byte == ESC {
            let previous = matches!(self, Self::Escape(_));
            *self = Self::Escape(now);
            return previous.then_some(KeyCode::Escape);
        }

        match std::mem::take(self) {
            Self::Ground => match byte {
                b' '..=b'~' => Some(KeyCode::Char(char::from(byte))),
                _ => None,
            },
            Self::Escape(_) => {
                // Ignore unsupported Alt combinations rather than firing Escape.
                if matches!(byte, b'[' | b'O') {
                    *self = Self::Arrow(now);
                }
                None
            }
            Self::Arrow(_) => match byte {
                b'A' => Some(KeyCode::Up),
                b'B' => Some(KeyCode::Down),
                b'C' => Some(KeyCode::Right),
                b'D' => Some(KeyCode::Left),
                // Linux console function keys can start with ESC [ [.
                b' '..=b'?' | b'[' => {
                    *self = Self::Discard(now);
                    None
                }
                _ => None,
            },
            Self::Discard(_) => {
                // Consume parameters and intermediates through the final byte.
                if matches!(byte, b' '..=b'?') {
                    *self = Self::Discard(now);
                }
                None
            }
        }
    }

    // Drain available bytes before considering the timeout. A slow frame
    // must not turn an already queued arrow into an isolated Escape.
    pub(crate) fn idle(&mut self, now: Instant) -> Option<KeyCode> {
        let since = match *self {
            Self::Ground => return None,
            Self::Escape(t) | Self::Arrow(t) | Self::Discard(t) => t,
        };
        if now.saturating_duration_since(since) < ESCAPE_TIMEOUT {
            return None;
        }
        let previous = std::mem::take(self);
        matches!(previous, Self::Escape(_)).then_some(KeyCode::Escape)
    }
}
