use std::ffi::OsString;
use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

const EXPECTED_PATH_MARKERS: [&str; 2] = [" ", "音"];

fn next_argument<I>(arguments: &mut I) -> Result<Option<String>, ()>
where
    I: Iterator<Item = OsString>,
{
    arguments
        .next()
        .map(|arg| arg.into_string().map_err(|_| ()))
        .transpose()
}

fn parse_arguments<I>(mut arguments: I) -> Result<(String, String), ()>
where
    I: Iterator<Item = OsString>,
{
    // Unlike `std::env::args()`, a non-Unicode argument is a clean
    // validation failure instead of a panic.
    if next_argument(&mut arguments)?.as_deref() != Some("--mode") {
        return Err(());
    }
    let mode = next_argument(&mut arguments)?.ok_or(())?;
    if next_argument(&mut arguments)?.as_deref() != Some("--probe-path") {
        return Err(());
    }
    let probe_path = next_argument(&mut arguments)?.ok_or(())?;
    if next_argument(&mut arguments)?.is_some()
        || !EXPECTED_PATH_MARKERS
            .iter()
            .all(|marker| probe_path.contains(marker))
    {
        return Err(());
    }
    Ok((mode, probe_path))
}

fn arguments() -> Result<(String, String), ()> {
    parse_arguments(std::env::args_os().skip(1))
}

const MAX_RESPOND_INPUT_BYTES: u64 = 1024;

fn respond_from<R: Read>(mut reader: R) -> Result<(), ()> {
    let mut input = String::new();
    // Read one bounded line, stopping at the newline: the harness writes
    // `ping\n` and waits for `pong` without closing stdin, so reading to
    // EOF would block until timeout. The `take` cap keeps an oversized
    // line from buffering without bound.
    io::BufReader::new(reader.by_ref().take(MAX_RESPOND_INPUT_BYTES + 1))
        .read_line(&mut input)
        .map_err(|_| ())?;
    // Only ASCII spacing/crlf may trail the fixed ping token. Unicode
    // whitespace and line separators (for example U+0085, U+00A0, U+2028,
    // U+2029, or U+3000) are malformed protocol input and must fail closed.
    let trimmed = input.trim_end_matches([' ', '\t', '\r', '\n']);
    if u64::try_from(input.len()).unwrap_or(u64::MAX) > MAX_RESPOND_INPUT_BYTES || trimmed != "ping"
    {
        return Err(());
    }
    Ok(())
}

fn respond() -> Result<(), ()> {
    respond_from(io::stdin().lock())?;
    println!("pong:path-accepted");
    Ok(())
}

fn wait_for_termination() -> ! {
    println!("ready:path-accepted");
    io::stdout().flush().ok();
    loop {
        thread::sleep(Duration::from_secs(60));
    }
}

fn main() -> ExitCode {
    let Ok((mode, _probe_path)) = arguments() else {
        eprintln!("invalid_arguments");
        return ExitCode::from(2);
    };

    match mode.as_str() {
        "respond" => match respond() {
            Ok(()) => ExitCode::SUCCESS,
            Err(()) => {
                eprintln!("invalid_input");
                ExitCode::from(3)
            }
        },
        "fail" => {
            eprintln!("controlled_failure");
            ExitCode::from(17)
        }
        "wait" => wait_for_termination(),
        _ => {
            eprintln!("invalid_mode");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const VALID_PROBE_PATH: &str = "C:\\My Music\\音.flp";

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    fn parse(values: &[&str]) -> Result<(String, String), ()> {
        parse_arguments(args(values).into_iter())
    }

    fn non_unicode_component() -> OsString {
        #[cfg(windows)]
        return std::os::windows::ffi::OsStringExt::from_wide(&[0xD800]);
        #[cfg(unix)]
        return std::os::unix::ffi::OsStringExt::from_vec(vec![0xFF]);
        #[cfg(not(any(windows, unix)))]
        panic!("test helper needs a Unix or Windows target")
    }

    struct CountingReader {
        inner: Cursor<Vec<u8>>,
        bytes_read: usize,
    }

    impl Read for CountingReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let read = self.inner.read(buffer)?;
            self.bytes_read += read;
            Ok(read)
        }
    }

    #[test]
    fn accepts_the_exact_argument_sequence() {
        assert_eq!(
            parse(&["--mode", "respond", "--probe-path", VALID_PROBE_PATH]),
            Ok(("respond".to_owned(), VALID_PROBE_PATH.to_owned()))
        );
    }

    #[test]
    fn rejects_incomplete_or_extra_arguments() {
        for values in [
            &["respond", VALID_PROBE_PATH][..],
            &["--mode"][..],
            &["--mode", "respond"][..],
            &["--mode", "respond", "--probe-path"][..],
            &[
                "--mode",
                "respond",
                "--probe-path",
                VALID_PROBE_PATH,
                "extra",
            ][..],
            &["--mode", "respond", "--probe-path", "C:\\Music\\音.flp"][..],
            &[
                "--mode",
                "respond",
                "--probe-path",
                "C:\\My Music\\plain.flp",
            ][..],
        ] {
            assert_eq!(parse(values), Err(()), "accepted {values:?}");
        }
    }

    #[test]
    fn rejects_a_non_unicode_argument_without_panicking() {
        let mut values = args(&["--mode", "respond", "--probe-path"]);
        values.push(non_unicode_component());
        assert_eq!(parse_arguments(values.into_iter()), Err(()));
    }

    #[test]
    fn accepts_only_the_ping_line() {
        for input in [
            b"ping\n".as_slice(),
            b"ping".as_slice(),
            b"ping  \n".as_slice(),
        ] {
            assert_eq!(
                respond_from(Cursor::new(input)),
                Ok(()),
                "rejected {input:?}"
            );
        }
        for input in [
            b"pong\n".as_slice(),
            b"ping extra\n".as_slice(),
            b"".as_slice(),
            b"\xff\n".as_slice(),
        ] {
            assert_eq!(
                respond_from(Cursor::new(input)),
                Err(()),
                "accepted {input:?}"
            );
        }
    }

    #[test]
    fn rejects_non_ascii_and_control_line_trailing_whitespace() {
        for input in [
            "ping\u{000b}",
            "ping\u{000c}",
            "ping\u{0085}",
            "ping\u{00a0}",
            "ping\u{2028}",
            "ping\u{2029}",
            "ping\u{3000}",
            "ping\u{2028}\n",
        ] {
            assert_eq!(
                respond_from(Cursor::new(input.as_bytes())),
                Err(()),
                "accepted non-ASCII/control trailing whitespace {input:?}"
            );
        }
    }

    #[test]
    fn answers_ping_without_waiting_for_stdin_eof() {
        use std::io::Write as _;
        use std::sync::mpsc;
        use std::time::Duration;

        let (reader, mut writer) = io::pipe().expect("pipe should be created");
        writer.write_all(b"ping\n").expect("ping should be written");
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(respond_from(reader));
        });

        // The writer is deliberately still open: the packaging harness
        // writes `ping\n` and waits for `pong` without closing stdin.
        let result = receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("respond should answer ping without waiting for EOF");
        assert_eq!(result, Ok(()));
        drop(writer);
    }

    #[test]
    fn accepts_ping_as_first_line_and_ignores_what_follows() {
        assert_eq!(
            respond_from(Cursor::new(b"ping\nextra data\n".as_slice())),
            Ok(())
        );
    }

    #[test]
    fn stops_reading_oversized_input_instead_of_buffering_it_all() {
        let mut payload = b"ping".to_vec();
        payload.resize(1024 * 1024, b'x');
        let mut reader = CountingReader {
            inner: Cursor::new(payload),
            bytes_read: 0,
        };

        assert_eq!(respond_from(&mut reader), Err(()));
        assert!(
            reader.bytes_read <= 1025,
            "buffered {} bytes of oversized input",
            reader.bytes_read
        );

        let mut terminated = b"ping".to_vec();
        terminated.resize(1024 * 1024, b'x');
        terminated.push(b'\n');
        let mut terminated_reader = CountingReader {
            inner: Cursor::new(terminated),
            bytes_read: 0,
        };
        assert_eq!(respond_from(&mut terminated_reader), Err(()));
        assert!(
            terminated_reader.bytes_read <= 1025,
            "buffered {} bytes of oversized line",
            terminated_reader.bytes_read
        );
    }
}
