use std::io::ErrorKind;

use ascirox::input::TerminalInput;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
#[test]
fn unsupported_platforms_release_the_session_after_failure() {
    for _ in 0..2 {
        assert_eq!(
            TerminalInput::enter().err().unwrap().kind(),
            ErrorKind::Unsupported
        );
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

    for _ in 0..2 {
        let error = TerminalInput::enter().err().unwrap();
        assert!(error.raw_os_error().is_some(), "{error}");
    }

    let console = native::attach();
    for signals in [true, false] {
        let original = native::configure(signals);
        let session = TerminalInput::enter().unwrap();
        native::check_active(&original, &console);
        assert_eq!(
            TerminalInput::enter().err().unwrap().kind(),
            ErrorKind::AlreadyExists
        );
        std::thread::spawn(|| {
            assert_eq!(
                TerminalInput::enter().err().unwrap().kind(),
                ErrorKind::AlreadyExists
            );
        })
        .join()
        .unwrap();
        session.finish().unwrap();
        assert_eq!(native::settings(), original);

        drop(TerminalInput::enter().unwrap());
        assert_eq!(native::settings(), original);

        #[cfg(panic = "unwind")]
        {
            let session = TerminalInput::enter().unwrap();
            let result = std::panic::catch_unwind(move || {
                let _input = session;
                panic!("application panic");
            });
            assert!(result.is_err());
            assert_eq!(native::settings(), original);
        }
    }
}

#[cfg(target_os = "windows")]
mod native {
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::{
        CONSOLE_MODE, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, GetConsoleMode,
        GetConsoleProcessList, STD_INPUT_HANDLE, SetConsoleMode, SetStdHandle,
    };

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

    pub fn check_active(original: &CONSOLE_MODE, _console: &File) {
        assert_eq!(
            settings(),
            original & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT)
        );
    }
}

#[cfg(target_os = "linux")]
mod native {
    use std::fs::File;
    use std::io::Write;
    use std::mem::MaybeUninit;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::ptr;

    const STDIN: i32 = libc::STDIN_FILENO;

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

    pub fn check_active(original: &Settings, mut master: &File) {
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
}
