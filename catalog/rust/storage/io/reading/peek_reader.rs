//! Peek at the next byte of a reader without consuming it.

use std::io::{self, Read};

/// Reader adapter that caches one peeked byte.
///
/// The cached byte is returned by the next `read` before any bytes from
/// the wrapped reader, so peeking never reorders the stream.
#[derive(Debug)]
pub struct PeekReader<R> {
    inner: R,
    peeked: Option<u8>,
}

impl<R> PeekReader<R> {
    /// Wrap `inner` with no byte peeked.
    #[must_use]
    pub const fn new(inner: R) -> Self {
        Self {
            inner,
            peeked: None,
        }
    }

    /// Borrow the wrapped reader.
    #[must_use]
    pub const fn get_ref(&self) -> &R {
        &self.inner
    }

    /// Consume this adapter, returning any peeked byte and the reader.
    ///
    /// The peeked byte, when present, precedes all bytes still in the
    /// returned reader, so no byte is lost.
    #[must_use]
    pub fn into_inner(self) -> (Option<u8>, R) {
        (self.peeked, self.inner)
    }
}

impl<R: Read> PeekReader<R> {
    /// Return the next byte without consuming it, or `None` at EOF.
    ///
    /// Repeated calls return the same byte until a `read` consumes it.
    ///
    /// # Errors
    /// Propagates any I/O error from the wrapped reader; nothing is
    /// cached in that case.
    pub fn peek_byte(&mut self) -> io::Result<Option<u8>> {
        if let Some(byte) = self.peeked {
            return Ok(Some(byte));
        }
        let mut one = [0_u8; 1];
        loop {
            match self.inner.read(&mut one) {
                Ok(0) => return Ok(None),
                Ok(_) => {
                    self.peeked = Some(one[0]);
                    return Ok(Some(one[0]));
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }
}

impl<R: Read> Read for PeekReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let Some(byte) = self.peeked.take() else {
            return self.inner.read(buf);
        };
        buf[0] = byte;
        if buf.len() == 1 {
            return Ok(1);
        }
        match self.inner.read(&mut buf[1..]) {
            Ok(count) => Ok(count.saturating_add(1)),
            // The cached byte is already in `buf`; report it as read
            // rather than losing it behind the error.
            Err(_) => Ok(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct FailingReader;

    impl Read for FailingReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("planned failure"))
        }
    }

    #[test]
    fn peek_then_read_returns_same_byte_first() {
        let mut reader = PeekReader::new(&b"abc"[..]);
        assert_eq!(reader.peek_byte().expect("peek"), Some(b'a'));
        let mut buf = [0_u8; 3];
        assert_eq!(reader.read(&mut buf).expect("read"), 3);
        assert_eq!(buf, *b"abc");
    }

    #[test]
    fn repeated_peeks_return_same_byte_without_consuming() {
        let mut reader = PeekReader::new(Cursor::new(vec![7_u8, 8]));
        assert_eq!(reader.peek_byte().expect("first peek"), Some(7));
        assert_eq!(reader.peek_byte().expect("second peek"), Some(7));
        let mut buf = [0_u8; 2];
        assert_eq!(reader.read(&mut buf).expect("read"), 2);
        assert_eq!(buf, [7, 8]);
    }

    #[test]
    fn peek_at_eof_is_none_and_repeatable() {
        let mut reader = PeekReader::new(&[][..]);
        assert_eq!(reader.peek_byte().expect("peek empty"), None);
        assert_eq!(reader.peek_byte().expect("peek empty again"), None);
        let mut buf = [0_u8; 1];
        assert_eq!(reader.read(&mut buf).expect("read empty"), 0);
    }

    #[test]
    fn one_byte_buffers_drain_peeked_byte_then_inner() {
        let mut reader = PeekReader::new(&b"xy"[..]);
        assert_eq!(reader.peek_byte().expect("peek"), Some(b'x'));
        let mut buf = [0_u8; 1];
        assert_eq!(reader.read(&mut buf).expect("read peeked"), 1);
        assert_eq!(buf, *b"x");
        assert_eq!(reader.read(&mut buf).expect("read next"), 1);
        assert_eq!(buf, *b"y");
        assert_eq!(reader.read(&mut buf).expect("read eof"), 0);
    }

    #[test]
    fn empty_buffer_read_returns_zero_and_keeps_peeked_byte() {
        let mut reader = PeekReader::new(&b"z"[..]);
        assert_eq!(reader.peek_byte().expect("peek"), Some(b'z'));
        assert_eq!(reader.read(&mut []).expect("empty buf"), 0);
        assert_eq!(reader.peek_byte().expect("still peeked"), Some(b'z'));
        let (peeked, rest) = reader.into_inner();
        assert_eq!(peeked, Some(b'z'));
        assert_eq!(rest, &b""[..]);
    }

    #[test]
    fn peek_error_propagates_and_caches_nothing() {
        let mut reader = PeekReader::new(FailingReader);
        assert!(reader.peek_byte().is_err());
        let (peeked, _inner) = reader.into_inner();
        assert_eq!(peeked, None);
    }

    #[test]
    fn into_inner_without_peek_returns_none_and_full_reader() {
        let reader = PeekReader::new(&b"ab"[..]);
        let (peeked, inner) = reader.into_inner();
        assert_eq!(peeked, None);
        assert_eq!(inner, &b"ab"[..]);
    }
}
