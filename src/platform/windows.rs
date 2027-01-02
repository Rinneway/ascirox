use std::io;
use std::num::NonZeroU16;
use std::os::windows::io::{AsHandle, AsRawHandle, OwnedHandle};

use windows_sys::Win32::System::Console::{
    CONSOLE_MODE, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, GetConsoleMode,
    GetNumberOfConsoleInputEvents, INPUT_RECORD, KEY_EVENT, LEFT_CTRL_PRESSED, RIGHT_CTRL_PRESSED,
    ReadConsoleInputW, SetConsoleMode,
};

use crate::input::{KeyCode, KeyEvent};

pub(crate) struct RawMode {
    input: OwnedHandle,
    original: CONSOLE_MODE,
}

impl RawMode {
    pub(crate) fn capture() -> io::Result<Self> {
        let input = io::stdin().as_handle().try_clone_to_owned()?;
        let handle = input.as_raw_handle();
        let mut count = 0;
        let mut original = 0;
        // GetConsoleMode also accepts output handles. Check for a console
        // input buffer first, without consuming any queued events.
        // SAFETY: The handle stays open and both output pointers are writable.
        if unsafe {
            GetNumberOfConsoleInputEvents(handle, &mut count) == 0
                || GetConsoleMode(handle, &mut original) == 0
        } {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { input, original })
    }

    pub(crate) fn enable(&self, capture_ctrl_c: bool) -> io::Result<()> {
        let mut mode = self.original & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT);
        if capture_ctrl_c {
            mode &= !ENABLE_PROCESSED_INPUT;
        }
        self.apply(mode)
    }

    pub(crate) fn poll_event(&mut self) -> io::Result<Option<KeyEvent>> {
        let handle = self.input.as_raw_handle();
        let mut available = 0;
        // SAFETY: The handle is owned by this session and available is writable.
        if unsafe { GetNumberOfConsoleInputEvents(handle, &mut available) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // ReadConsoleInputW waits on an empty queue. As the sole reader, only
        // consume records counted above, stopping as soon as a key is ready.
        for _ in 0..available.min(super::POLL_LIMIT) {
            let mut record = INPUT_RECORD::default();
            let mut count = 0;
            // SAFETY: Both destinations are writable and the buffer holds one record.
            if unsafe { ReadConsoleInputW(handle, &mut record, 1, &mut count) } == 0 {
                return Err(io::Error::last_os_error());
            }
            if count == 0 {
                break;
            }
            if let Some(event) = decode(&record) {
                return Ok(Some(event));
            }
        }
        Ok(None)
    }

    pub(crate) fn restore(self) -> io::Result<()> {
        self.apply(self.original)
    }

    fn apply(&self, mode: CONSOLE_MODE) -> io::Result<()> {
        // SAFETY: The owned handle keeps the original input buffer alive.
        if unsafe { SetConsoleMode(self.input.as_raw_handle(), mode) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

fn decode(record: &INPUT_RECORD) -> Option<KeyEvent> {
    if u32::from(record.EventType) != KEY_EVENT {
        return None;
    }
    // SAFETY: The record came from ReadConsoleInputW and its tag is KEY_EVENT.
    let key = unsafe { record.Event.KeyEvent };
    if key.bKeyDown == 0 {
        return None;
    }
    // SAFETY: The wide console API supplies the UnicodeChar member.
    let unit = unsafe { key.uChar.UnicodeChar };
    let ctrl = key.dwControlKeyState & (LEFT_CTRL_PRESSED | RIGHT_CTRL_PRESSED) != 0;
    // Win32 virtual-key codes identify keys that produce no printable character.
    let code = match key.wVirtualKeyCode {
        0x1b => KeyCode::Escape,
        0x25 => KeyCode::Left,
        0x26 => KeyCode::Up,
        0x27 => KeyCode::Right,
        0x28 => KeyCode::Down,
        0x43 if ctrl && matches!(unit, 0 | 0x43 | 0x63) => KeyCode::CtrlC,
        _ => match unit {
            0x03 => KeyCode::CtrlC,
            0x1b => KeyCode::Escape,
            0x20..=0x7e => KeyCode::Char(char::from(unit as u8)),
            _ => return None,
        },
    };
    Some(KeyEvent {
        code,
        repeat_count: NonZeroU16::new(key.wRepeatCount)?,
    })
}
