use std::io::ErrorKind;

#[cfg(any(target_os = "linux", target_os = "windows"))]
use ascirox::input::KeyCode;
use ascirox::input::TerminalInput;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
#[test]
fn unsupported_platforms_release_the_session_after_failure() {
    for open in [TerminalInput::enter, TerminalInput::enter_interactive] {
        assert_eq!(open().err().unwrap().kind(), ErrorKind::Unsupported);
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
fn terminal_input_lifecycle() {
    use std::process::{Command, Stdio};

    // Only the child changes its stdin. Never change the developer's terminal
    // or redirect input underneath another test in the parent process.
    const CHILD: &str = "ASCIROX_INPUT_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "terminal_input_lifecycle", "--nocapture"])
            .env(CHILD, "1")
            .stdin(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            child.creation_flags(CREATE_NO_WINDOW);
        }
        let result = child.output().unwrap();
        assert!(result.status.success(), "{result:?}");
        return;
    }

    for open in [TerminalInput::enter, TerminalInput::enter_interactive] {
        let error = open().err().unwrap();
        assert!(error.raw_os_error().is_some(), "{error}");
    }

    // A blocking read must fail the isolated test instead of hanging the suite.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(15));
        eprintln!("terminal input test timed out");
        std::process::exit(1);
    });
    let console = native::attach();
    for signals in [true, false] {
        let original = native::configure(signals);
        for interactive in [false, true] {
            let open = if interactive {
                TerminalInput::enter_interactive
            } else {
                TerminalInput::enter
            };
            let mut session = open().unwrap();
            native::check_active(&original, &console, interactive);
            check_keys(&console, &mut session);
            if interactive || !signals {
                native::send_interrupt(&console);
                assert_eq!(session.poll_event().unwrap().unwrap().code, KeyCode::CtrlC);
                assert_eq!(session.poll_event().unwrap(), None);
            }
            assert_eq!(
                TerminalInput::enter().err().unwrap().kind(),
                ErrorKind::AlreadyExists
            );
            std::thread::spawn(|| {
                assert_eq!(
                    TerminalInput::enter_interactive().err().unwrap().kind(),
                    ErrorKind::AlreadyExists
                );
            })
            .join()
            .unwrap();
            session.finish().unwrap();
            assert_eq!(native::settings(), original);

            drop(open().unwrap());
            assert_eq!(native::settings(), original);

            #[cfg(panic = "unwind")]
            {
                let session = open().unwrap();
                let result = std::panic::catch_unwind(move || {
                    let _input = session;
                    panic!("application panic");
                });
                assert!(result.is_err());
                assert_eq!(native::settings(), original);
            }
        }
    }
    #[cfg(target_os = "linux")]
    native::check_custom_interrupt_and_disconnect(console);
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn check_keys(console: &std::fs::File, session: &mut TerminalInput) {
    assert_eq!(session.poll_event().unwrap(), None);
    native::send_keys(console);
    for code in [
        KeyCode::Char('w'),
        KeyCode::Char('A'),
        KeyCode::Char('s'),
        KeyCode::Char('D'),
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Right,
        KeyCode::Left,
    ] {
        let event = session.poll_event().unwrap().unwrap();
        assert_eq!(event.code, code);
        assert_eq!(event.repeat_count.get(), 1);
    }
    assert_eq!(session.poll_event().unwrap(), None);
    native::check_queue(console, session);
}

#[cfg(target_os = "windows")]
mod native {
    use super::{KeyCode, TerminalInput};
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::{
        CONSOLE_MODE, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, GetConsoleMode,
        GetConsoleProcessList, INPUT_RECORD, INPUT_RECORD_0, KEY_EVENT, KEY_EVENT_RECORD,
        KEY_EVENT_RECORD_0, LEFT_CTRL_PRESSED, RIGHT_CTRL_PRESSED, STD_INPUT_HANDLE,
        SetConsoleMode, SetStdHandle, WriteConsoleInputW,
    };

    fn key(vk: u16, unit: u16, down: bool, repeats: u16) -> INPUT_RECORD {
        INPUT_RECORD {
            EventType: KEY_EVENT as u16,
            Event: INPUT_RECORD_0 {
                KeyEvent: KEY_EVENT_RECORD {
                    bKeyDown: down.into(),
                    wVirtualKeyCode: vk,
                    wRepeatCount: repeats,
                    uChar: KEY_EVENT_RECORD_0 { UnicodeChar: unit },
                    ..Default::default()
                },
            },
        }
    }

    fn send(console: &File, records: &[INPUT_RECORD]) {
        let count = u32::try_from(records.len()).unwrap();
        let mut written = 0;
        // SAFETY: The child owns its console. records has count initialized entries.
        assert_ne!(
            unsafe {
                WriteConsoleInputW(
                    console.as_raw_handle(),
                    records.as_ptr(),
                    count,
                    &mut written,
                )
            },
            0
        );
        assert_eq!(written, count);
    }

    pub fn send_keys(console: &File) {
        send(
            console,
            &b"wAsD".map(|c| key(c.to_ascii_uppercase().into(), c.into(), true, 1)),
        );
        send(
            console,
            &[0x26, 0x28, 0x27, 0x25].map(|vk| key(vk, 0, true, 1)),
        );
    }

    pub fn send_interrupt(console: &File) {
        send(console, &[key(0x43, 3, true, 1)]);
    }

    pub fn check_queue(console: &File, session: &mut TerminalInput) {
        send(console, &[key(0x57, b'w'.into(), false, 1); 32]);
        send(
            console,
            &[
                key(0, 0x263a, true, 1),
                key(0x1b, 0x1b, true, 1),
                key(0x57, b'w'.into(), true, 5),
            ],
        );
        assert_eq!(session.poll_event().unwrap(), None);
        assert_eq!(session.poll_event().unwrap().unwrap().code, KeyCode::Escape);
        let event = session.poll_event().unwrap().unwrap();
        assert_eq!(event.code, KeyCode::Char('w'));
        assert_eq!(event.repeat_count.get(), 5);
        assert_eq!(session.poll_event().unwrap(), None);

        for ctrl in [LEFT_CTRL_PRESSED, RIGHT_CTRL_PRESSED] {
            let mut shortcut = key(0x43, 0, true, 1);
            shortcut.Event.KeyEvent.dwControlKeyState = ctrl;
            send(console, &[shortcut]);
            assert_eq!(session.poll_event().unwrap().unwrap().code, KeyCode::CtrlC);
        }
    }

    pub fn attach() -> File {
        let mut pid = 0;
        // SAFETY: The one-element output buffer is writable. Check isolation
        // before opening the input buffer of the child's hidden console.
        assert_eq!(unsafe { GetConsoleProcessList(&mut pid, 1) }, 1);
        assert_eq!(pid, std::process::id());
        let input = OpenOptions::new()
            .read(true)
            .write(true)
            .open("CONIN$")
            .unwrap();
        // SAFETY: The test owns this process's input and retains the File.
        assert_ne!(
            unsafe { SetStdHandle(STD_INPUT_HANDLE, input.as_raw_handle()) },
            0
        );
        input
    }

    pub fn settings() -> CONSOLE_MODE {
        let mut mode = 0;
        // SAFETY: The input handle is live and mode is writable.
        assert_ne!(
            unsafe { GetConsoleMode(io::stdin().as_raw_handle(), &mut mode) },
            0
        );
        mode
    }

    pub fn configure(signals: bool) -> CONSOLE_MODE {
        let mut mode = settings() | ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT;
        if signals {
            mode |= ENABLE_PROCESSED_INPUT;
        } else {
            mode &= !ENABLE_PROCESSED_INPUT;
        }
        // SAFETY: Only this child process uses the hidden console.
        assert_ne!(
            unsafe { SetConsoleMode(io::stdin().as_raw_handle(), mode) },
            0
        );
        assert_eq!(settings(), mode);
        mode
    }

    pub fn check_active(original: &CONSOLE_MODE, _console: &File, interactive: bool) {
        let mut expected = original & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT);
        if interactive {
            expected &= !ENABLE_PROCESSED_INPUT;
        }
        assert_eq!(settings(), expected);
    }
}

#[cfg(target_os = "linux")]
mod native {
    use super::{KeyCode, TerminalInput};
    use std::fs::File;
    use std::io::Write;
    use std::mem::MaybeUninit;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::ptr;

    const STDIN: i32 = libc::STDIN_FILENO;

    fn send(mut master: &File, bytes: &[u8]) {
        master.write_all(bytes).unwrap();
        let mut fd = libc::pollfd {
            fd: STDIN,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: The test owns stdin and fd is writable. Wait for PTY delivery.
        assert_eq!(unsafe { libc::poll(&mut fd, 1, 1000) }, 1);
        assert_eq!(fd.revents, libc::POLLIN);
    }

    pub fn send_keys(master: &File) {
        send(master, b"wAsD\x1b[A\x1bOB\x1b[C\x1bOD");
    }

    pub fn send_interrupt(master: &File) {
        send(master, b"\x1b[\x03");
    }

    pub fn check_queue(master: &File, session: &mut TerminalInput) {
        send(master, &[&[b'\t'; 32][..], b"w\x1b["].concat());
        assert_eq!(session.poll_event().unwrap(), None);
        assert_eq!(
            session.poll_event().unwrap().unwrap().code,
            KeyCode::Char('w')
        );
        assert_eq!(session.poll_event().unwrap(), None);
        send(master, b"A");
        assert_eq!(session.poll_event().unwrap().unwrap().code, KeyCode::Up);
        assert_eq!(session.poll_event().unwrap(), None);
    }

    pub fn attach() -> File {
        let (mut master, mut slave) = (-1, -1);
        // SAFETY: Both descriptor slots are writable. No names or custom
        // attributes are requested.
        let result = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
            )
        };
        assert_eq!(result, 0);
        // SAFETY: openpty returned two fresh descriptors owned by the child.
        let (master, slave) = unsafe { (File::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
        // SAFETY: The child has a private stdin previously connected to /dev/null.
        assert_eq!(unsafe { libc::dup2(slave.as_raw_fd(), STDIN) }, STDIN);
        master
    }

    fn attributes() -> libc::termios {
        let mut attrs = MaybeUninit::zeroed();
        // SAFETY: tcgetattr initializes the writable structure on success.
        assert_eq!(unsafe { libc::tcgetattr(STDIN, attrs.as_mut_ptr()) }, 0);
        // SAFETY: The call succeeded.
        unsafe { attrs.assume_init() }
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct Settings {
        input: libc::tcflag_t,
        output: libc::tcflag_t,
        control: libc::tcflag_t,
        local: libc::tcflag_t,
        chars: [libc::cc_t; libc::NCCS],
    }

    pub fn settings() -> Settings {
        let attrs = attributes();
        Settings {
            input: attrs.c_iflag,
            output: attrs.c_oflag,
            control: attrs.c_cflag,
            local: attrs.c_lflag,
            chars: attrs.c_cc,
        }
    }

    pub fn configure(signals: bool) -> Settings {
        let mut mode = attributes();
        mode.c_lflag |= libc::ECHO | libc::ECHONL | libc::ICANON | libc::IEXTEN;
        mode.c_iflag |= libc::IXON | libc::ICRNL;
        if signals {
            mode.c_lflag |= libc::ISIG;
        } else {
            mode.c_lflag &= !libc::ISIG;
        }
        mode.c_cc[libc::VMIN] = 3;
        mode.c_cc[libc::VTIME] = 7;
        // SAFETY: The child owns this PTY and mode is initialized.
        assert_eq!(unsafe { libc::tcsetattr(STDIN, libc::TCSANOW, &mode) }, 0);
        settings()
    }

    pub fn check_active(original: &Settings, mut master: &File, interactive: bool) {
        let active = settings();
        assert_eq!(
            active.local & (libc::ICANON | libc::ECHO | libc::ECHONL | libc::IEXTEN),
            0
        );
        assert_eq!(
            active.input & (libc::IXON | libc::ICRNL | libc::INLCR | libc::IGNCR),
            0
        );
        assert_eq!(active.local & libc::ISIG, original.local & libc::ISIG);
        assert_eq!(active.output, original.output);
        assert_eq!(active.control, original.control);
        assert_eq!(active.chars[libc::VMIN], 0);
        assert_eq!(active.chars[libc::VTIME], 0);
        let mut expected = original.chars;
        expected[libc::VMIN] = 0;
        expected[libc::VTIME] = 0;
        if interactive {
            expected[libc::VINTR] = libc::_POSIX_VDISABLE;
        }
        assert_eq!(active.chars, expected);

        let mut key = 0_u8;
        // SAFETY: Each read writes at most one byte into key.
        let read = |key: &mut u8| unsafe { libc::read(STDIN, (key as *mut u8).cast(), 1) };
        assert_eq!(read(&mut key), 0);
        master.write_all(b"w").unwrap();
        let mut fds = [STDIN, master.as_raw_fd()].map(|fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        });
        // SAFETY: Both poll descriptors stay valid throughout the call.
        assert_eq!(unsafe { libc::poll(fds.as_mut_ptr(), 2, 1000) }, 1);
        assert_eq!(fds[0].revents, libc::POLLIN);
        assert_eq!(fds[1].revents, 0);
        assert_eq!(read(&mut key), 1);
        assert_eq!(key, b'w');
    }

    pub fn check_custom_interrupt_and_disconnect(master: File) {
        let mut custom = attributes();
        custom.c_lflag |= libc::ISIG;
        custom.c_cc[libc::VINTR] = 0x07;
        // SAFETY: stdin is the child's private PTY and custom is initialized.
        assert_eq!(unsafe { libc::tcsetattr(STDIN, libc::TCSANOW, &custom) }, 0);
        let original = settings();
        let mut session = TerminalInput::enter_interactive().unwrap();
        assert_eq!(settings().chars[libc::VINTR], 0x07);
        send_interrupt(&master);
        assert_eq!(session.poll_event().unwrap().unwrap().code, KeyCode::CtrlC);
        session.finish().unwrap();
        assert_eq!(settings(), original);

        let mut session = TerminalInput::enter_interactive().unwrap();
        drop(master);
        assert!(session.poll_event().is_err());
        assert!(session.finish().is_err());
        // Even a failed restoration must release the exclusive session.
        let _replacement = attach();
        TerminalInput::enter().unwrap().finish().unwrap();
    }
}
