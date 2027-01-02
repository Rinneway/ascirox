use super::*;

fn decode(bytes: &[u8]) -> Vec<KeyCode> {
    let mut parser = Parser::default();
    let now = Instant::now();
    bytes.iter().filter_map(|&b| parser.feed(b, now)).collect()
}

#[test]
fn preserves_printable_ascii_and_skips_other_bytes() {
    let ascii: Vec<_> = (b' '..=b'~').collect();
    let expected: Vec<_> = ascii.iter().map(|&b| KeyCode::Char(b.into())).collect();
    assert_eq!(decode(&ascii), expected);
    assert_eq!(decode(b"\0\n\r\t\x7f\xc3\xa9W"), [KeyCode::Char('W')]);
}

#[test]
fn arrow_prefixes_survive_split_reads_in_all_directions() {
    let start = Instant::now();
    for &prefix in b"[O" {
        for (suffix, code) in [
            (b'A', KeyCode::Up),
            (b'B', KeyCode::Down),
            (b'C', KeyCode::Right),
            (b'D', KeyCode::Left),
        ] {
            let mut parser = Parser::default();
            for (i, byte) in [ESC, prefix].into_iter().enumerate() {
                let now = start + Duration::from_millis(i as u64);
                assert_eq!(parser.feed(byte, now), None);
                assert_eq!(parser.idle(now + Duration::from_millis(1)), None);
            }
            assert_eq!(parser.feed(suffix, start + ESCAPE_TIMEOUT), Some(code));
            assert_eq!(parser.idle(start + ESCAPE_TIMEOUT), None);
        }
    }
}

#[test]
fn escape_expires_exactly_once_at_the_deadline() {
    let mut parser = Parser::default();
    let start = Instant::now();
    assert_eq!(parser.feed(ESC, start), None);
    assert_eq!(parser.idle(start + Duration::from_millis(29)), None);
    let end = start + Duration::from_millis(30);
    assert_eq!(parser.idle(end), Some(KeyCode::Escape));
    assert_eq!(parser.idle(end), None);
    assert_eq!(parser.feed(b'w', end), Some(KeyCode::Char('w')));
}

#[test]
fn consecutive_escapes_and_new_sequences_resynchronize() {
    assert_eq!(
        decode(b"\x1b\x1b[A\x1b[1;\x1bOD"),
        [KeyCode::Escape, KeyCode::Up, KeyCode::Left]
    );
}

#[test]
fn truncated_sequences_expire_without_inventing_a_key() {
    for prefix in [b"\x1b[".as_slice(), b"\x1bO", b"\x1b[1;"] {
        let mut parser = Parser::default();
        let start = Instant::now();
        for &b in prefix {
            assert_eq!(parser.feed(b, start), None);
        }
        let end = start + ESCAPE_TIMEOUT;
        assert_eq!(parser.idle(end), None);
        assert_eq!(parser.feed(b'A', end), Some(KeyCode::Char('A')));
    }
}

#[test]
fn unknown_sequences_do_not_leak_parameters_or_final_letters() {
    assert_eq!(
        decode(b"\x1b[1;5A\x1b[15~\x1bOP\x1b[Z\x1bx\x1b[\xffd"),
        [KeyCode::Char('d')]
    );
    // Linux console function keys can end in the same letters as movement keys.
    assert_eq!(decode(b"\x1b[[A\x1b[[Dw"), [KeyCode::Char('w')]);
}

#[test]
fn ctrl_c_resets_every_partial_sequence() {
    for prefix in [b"".as_slice(), b"\x1b", b"\x1b[", b"\x1bO", b"\x1b[1;"] {
        let input = [prefix, b"\x03s"].concat();
        assert_eq!(decode(&input), [KeyCode::CtrlC, KeyCode::Char('s')]);
    }
}
