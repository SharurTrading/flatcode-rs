//! Count bytes successfully written through a `Write` adapter.

use std::io::{self, IoSlice, Write};

/// Writer adapter that counts bytes the wrapped writer accepted.
///
/// Only the byte counts of successful `write` and `write_vectored`
/// calls are added, so partial and failed writes never inflate the
/// total. `write_all` keeps its default looping behavior over `write`.
#[derive(Debug)]
pub struct CountingWriter<W> {
    inner: W,
    bytes_written: u64,
}

impl<W> CountingWriter<W> {
    /// Wrap `inner` with a zero byte count.
    #[must_use]
    pub const fn new(inner: W) -> Self {
        Self {
            inner,
            bytes_written: 0,
        }
    }

    /// Return the number of bytes accepted by successful writes so far.
    #[must_use]
    pub const fn bytes_written(&self) -> u64 {
        self.bytes_written
    }

    /// Borrow the wrapped writer.
    #[must_use]
    pub const fn get_ref(&self) -> &W {
        &self.inner
    }

    /// Consume this adapter and recover the wrapped writer.
    #[must_use]
    pub fn into_inner(self) -> W {
        self.inner
    }

    fn count(&mut self, accepted: usize) {
        self.bytes_written = self
            .bytes_written
            .saturating_add(u64::try_from(accepted).unwrap_or(u64::MAX));
    }
}

impl<W: Write> Write for CountingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let accepted = self.inner.write(buf)?;
        if accepted > buf.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.count(accepted);
        Ok(accepted)
    }

    fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        let offered = bufs
            .iter()
            .fold(0_usize, |total, buf| total.saturating_add(buf.len()));
        let accepted = self.inner.write_vectored(bufs)?;
        if accepted > offered {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.count(accepted);
        Ok(accepted)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ShortWriter {
        data: Vec<u8>,
        per_call: usize,
    }

    impl Write for ShortWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let accepted = buf.len().min(self.per_call);
            self.data.extend_from_slice(&buf[..accepted]);
            Ok(accepted)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct AlwaysFail;

    impl Write for AlwaysFail {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("planned failure"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn write_all_over_partial_writer_counts_every_byte() {
        let mut writer = CountingWriter::new(ShortWriter {
            data: Vec::new(),
            per_call: 2,
        });
        writer.write_all(b"abcdefg").expect("write_all completes");
        assert_eq!(writer.bytes_written(), 7);
        assert_eq!(writer.get_ref().data, b"abcdefg".to_vec());
    }

    #[test]
    fn failed_write_counts_nothing() {
        let mut writer = CountingWriter::new(AlwaysFail);
        assert!(writer.write(b"nope").is_err());
        assert_eq!(writer.bytes_written(), 0);
    }

    #[test]
    fn vectored_write_counts_the_returned_total() {
        let mut writer = CountingWriter::new(Vec::new());
        let bufs = [IoSlice::new(b"ab"), IoSlice::new(b"cde")];
        let accepted = writer.write_vectored(&bufs).expect("vectored write");
        assert_eq!(accepted, 5);
        assert_eq!(writer.bytes_written(), 5);
        assert_eq!(writer.into_inner(), b"abcde".to_vec());
    }

    #[test]
    fn empty_write_and_flush_leave_the_count_at_zero() {
        let mut writer = CountingWriter::new(Vec::new());
        assert_eq!(writer.write(&[]).expect("empty write"), 0);
        writer.flush().expect("flush delegates");
        assert_eq!(writer.bytes_written(), 0);
    }

    #[test]
    fn counts_accumulate_across_calls() {
        let mut writer = CountingWriter::new(Vec::new());
        writer.write_all(b"one").expect("first write");
        writer.write_all(b"two!").expect("second write");
        assert_eq!(writer.bytes_written(), 7);
    }

    #[test]
    fn into_inner_recovers_the_wrapped_writer() {
        let mut writer = CountingWriter::new(Vec::new());
        writer.write_all(b"kept").expect("write");
        assert_eq!(writer.into_inner(), b"kept".to_vec());
    }
}
