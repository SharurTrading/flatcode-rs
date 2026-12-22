//! Count bytes successfully read through a `Read` adapter.

use std::io::{self, Read};

/// Reader adapter that counts bytes returned by successful reads.
///
/// Wrap the raw reader in `CountingReader` before any `BufReader` if the
/// count should reflect bytes consumed from the underlying source; a
/// `BufReader` outside it may read ahead of what its caller has consumed.
#[derive(Debug)]
pub struct CountingReader<R> {
    inner: R,
    bytes_read: u64,
}

impl<R> CountingReader<R> {
    /// Wrap `inner` with a zero byte count.
    #[must_use]
    pub const fn new(inner: R) -> Self {
        Self {
            inner,
            bytes_read: 0,
        }
    }

    /// Return the number of bytes returned by successful reads so far.
    #[must_use]
    pub const fn bytes_read(&self) -> u64 {
        self.bytes_read
    }

    /// Borrow the wrapped reader.
    #[must_use]
    pub const fn get_ref(&self) -> &R {
        &self.inner
    }

    /// Consume this adapter and recover the wrapped reader.
    #[must_use]
    pub fn into_inner(self) -> R {
        self.inner
    }
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let count = self.inner.read(buf)?;
        if count > buf.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.bytes_read = self
            .bytes_read
            .saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct FailAfterFirst {
        data: Cursor<Vec<u8>>,
        failed: bool,
    }

    impl Read for FailAfterFirst {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.failed {
                return Err(io::Error::other("planned failure"));
            }
            self.failed = true;
            self.data.read(buf)
        }
    }

    struct ShortReader {
        data: Vec<u8>,
        position: usize,
    }

    impl Read for ShortReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let available = &self.data[self.position..];
            let count = available.len().min(buf.len()).min(2);
            buf[..count].copy_from_slice(&available[..count]);
            self.position = self.position.saturating_add(count);
            Ok(count)
        }
    }

    #[test]
    fn empty_source_reads_zero_and_counts_zero() {
        let mut reader = CountingReader::new(&[][..]);
        let mut buf = [0_u8; 4];
        assert_eq!(reader.read(&mut buf).expect("empty read"), 0);
        assert_eq!(reader.bytes_read(), 0);
    }

    #[test]
    fn counts_bytes_across_multiple_reads() {
        let mut reader = CountingReader::new(Cursor::new(vec![1_u8, 2, 3, 4, 5]));
        let mut buf = [0_u8; 2];
        assert_eq!(reader.read(&mut buf).expect("first read"), 2);
        assert_eq!(buf, [1, 2]);
        assert_eq!(reader.bytes_read(), 2);
        let mut rest = Vec::new();
        reader.read_to_end(&mut rest).expect("read rest");
        assert_eq!(rest, [3, 4, 5]);
        assert_eq!(reader.bytes_read(), 5);
    }

    #[test]
    fn partial_reads_from_short_reader_accumulate_exactly() {
        let mut reader = CountingReader::new(ShortReader {
            data: b"abcde".to_vec(),
            position: 0,
        });
        let mut out = Vec::new();
        reader.read_to_end(&mut out).expect("short reads");
        assert_eq!(out, b"abcde");
        assert_eq!(reader.bytes_read(), 5);
    }

    #[test]
    fn read_error_propagates_without_counting() {
        let mut reader = CountingReader::new(FailAfterFirst {
            data: Cursor::new(vec![9_u8, 8, 7]),
            failed: false,
        });
        let mut buf = [0_u8; 2];
        assert_eq!(reader.read(&mut buf).expect("first read ok"), 2);
        assert_eq!(reader.bytes_read(), 2);
        assert!(reader.read(&mut buf).is_err());
        assert_eq!(reader.bytes_read(), 2);
    }

    #[test]
    fn into_inner_and_get_ref_expose_wrapped_reader() {
        let mut reader = CountingReader::new(Cursor::new(vec![1_u8, 2, 3]));
        let mut buf = [0_u8; 1];
        assert_eq!(reader.read(&mut buf).expect("one byte"), 1);
        assert_eq!(reader.get_ref().position(), 1);
        let inner = reader.into_inner();
        assert_eq!(inner.into_inner(), [1, 2, 3]);
    }

    #[test]
    fn zero_length_buffer_counts_nothing() {
        let mut reader = CountingReader::new(&b"ab"[..]);
        assert_eq!(reader.read(&mut []).expect("empty buf"), 0);
        assert_eq!(reader.bytes_read(), 0);
        let mut buf = [0_u8; 2];
        assert_eq!(reader.read(&mut buf).expect("real read"), 2);
        assert_eq!(reader.bytes_read(), 2);
    }
}
