//! Mirror every accepted byte to two writers.

use std::io::{self, Write};

/// Writer adapter that copies accepted bytes to a second sink.
///
/// `write` writes to the first sink, then writes all bytes the first
/// accepted to the second. If the second sink fails, the first already
/// holds those bytes and the caller sees `Err`; retrying the same buffer
/// would duplicate bytes in the first sink, so this suits mirror and
/// audit sinks where the caller abandons or reconciles after an error.
#[derive(Debug)]
pub struct TeeWriter<A, B> {
    first: A,
    second: B,
}

impl<A, B> TeeWriter<A, B> {
    /// Wrap `first` and `second` sinks.
    #[must_use]
    pub const fn new(first: A, second: B) -> Self {
        Self { first, second }
    }

    /// Borrow both wrapped writers as `(first, second)`.
    #[must_use]
    pub const fn get_refs(&self) -> (&A, &B) {
        (&self.first, &self.second)
    }

    /// Consume this adapter and recover `(first, second)`.
    #[must_use]
    pub fn into_inner(self) -> (A, B) {
        (self.first, self.second)
    }
}

impl<A: Write, B: Write> Write for TeeWriter<A, B> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let count = self.first.write(buf)?;
        if count > buf.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if count > 0 {
            self.second.write_all(&buf[..count])?;
        }
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        let first_result = self.first.flush();
        let second_result = self.second.flush();
        first_result.and(second_result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ShortWriter {
        output: Vec<u8>,
        per_call: usize,
    }

    impl Write for ShortWriter {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            let count = input.len().min(self.per_call);
            self.output.extend_from_slice(&input[..count]);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct FailingWriter {
        flushed: bool,
    }

    impl Write for FailingWriter {
        fn write(&mut self, _input: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("planned failure"))
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushed = true;
            Err(io::Error::other("planned flush failure"))
        }
    }

    #[test]
    fn both_sinks_receive_identical_bytes_via_write_all() {
        let mut writer = TeeWriter::new(Vec::new(), Vec::new());
        writer.write_all(b"hello").expect("tee write");
        let (first, second) = writer.into_inner();
        assert_eq!(first, b"hello");
        assert_eq!(second, b"hello");
    }

    #[test]
    fn empty_write_writes_nothing_to_either_sink() {
        let mut writer = TeeWriter::new(Vec::new(), Vec::new());
        assert_eq!(writer.write(b"").expect("empty write"), 0);
        writer.write_all(b"").expect("empty write_all");
        let (first, second) = writer.get_refs();
        assert_eq!(first.as_slice(), b"");
        assert_eq!(second.as_slice(), b"");
    }

    #[test]
    fn partial_first_writer_mirrors_only_accepted_bytes() {
        let first = ShortWriter {
            output: Vec::new(),
            per_call: 2,
        };
        let mut writer = TeeWriter::new(first, Vec::new());
        assert_eq!(writer.write(b"abcde").expect("short write"), 2);
        let (first, second) = writer.get_refs();
        assert_eq!(first.output, b"ab");
        assert_eq!(second, b"ab");
        writer.write_all(b"cde").expect("complete rest");
        let (first, second) = writer.into_inner();
        assert_eq!(first.output, b"abcde");
        assert_eq!(second, b"abcde");
    }

    #[test]
    fn partial_second_writer_is_driven_to_completion() {
        let second = ShortWriter {
            output: Vec::new(),
            per_call: 1,
        };
        let mut writer = TeeWriter::new(Vec::new(), second);
        writer.write_all(b"abcd").expect("tee write_all");
        let (first, second) = writer.into_inner();
        assert_eq!(first, b"abcd");
        assert_eq!(second.output, b"abcd");
    }

    #[test]
    fn second_sink_failure_surfaces_after_first_holds_bytes() {
        let mut writer = TeeWriter::new(Vec::new(), FailingWriter { flushed: false });
        assert!(writer.write(b"xy").is_err());
        let (first, _second) = writer.get_refs();
        assert_eq!(first, b"xy");
    }

    #[test]
    fn first_sink_failure_writes_nothing_to_second() {
        let mut writer = TeeWriter::new(FailingWriter { flushed: false }, Vec::new());
        assert!(writer.write(b"xy").is_err());
        let (_first, second) = writer.get_refs();
        assert_eq!(second.as_slice(), b"");
    }

    #[test]
    fn flush_attempts_both_and_returns_first_error() {
        let mut writer = TeeWriter::new(
            FailingWriter { flushed: false },
            FailingWriter { flushed: false },
        );
        assert!(writer.flush().is_err());
        let (first, second) = writer.get_refs();
        assert!(first.flushed);
        assert!(second.flushed);
    }
}
