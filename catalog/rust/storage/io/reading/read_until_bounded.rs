//! Read one delimited record from a buffered reader with a strict payload byte limit.
//!
//! ```rust
//! use app_components::read_until_bounded::{DelimitedRecord, read_until_bounded};
//! use std::io::Cursor;
//! let mut input = Cursor::new(b"alpha\nbeta");
//! let first = read_until_bounded(&mut input, b'\n', 8);
//! assert!(matches!(
//!     first,
//!     Ok(Some(DelimitedRecord { ref bytes, terminated: true })) if bytes == b"alpha"
//! ));
//! let second = read_until_bounded(&mut input, b'\n', 8);
//! assert!(matches!(
//!     second,
//!     Ok(Some(DelimitedRecord { ref bytes, terminated: false })) if bytes == b"beta"
//! ));
//! ```

use std::{
    fmt,
    io::{self, BufRead},
};

/// One complete record read before a delimiter or clean end-of-input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelimitedRecord {
    /// Record payload bytes excluding the terminating delimiter.
    pub bytes: Vec<u8>,
    /// `true` when the delimiter was observed and consumed; `false` at clean EOF.
    pub terminated: bool,
}

/// Why a bounded delimited read stopped before completing a record.
#[derive(Debug)]
pub enum ReadUntilStop {
    /// Record payload exceeded `limit`; the excess byte remains unread in the source.
    Limit,
    /// Output buffer reservation failed; unread source bytes remain intact.
    Capacity,
    /// Underlying reader returned a non-interrupted I/O error.
    Io(io::Error),
}

/// Bounded delimited read failure retaining all accepted prefix bytes.
#[derive(Debug)]
pub struct ReadUntilError {
    /// Bytes copied before the failure, excluding any delimiter.
    pub prefix: Vec<u8>,
    /// Reason reading stopped.
    pub reason: ReadUntilStop,
}

impl fmt::Display for ReadUntilError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.reason {
            ReadUntilStop::Limit => {
                write!(
                    formatter,
                    "record exceeded {} byte limit",
                    self.prefix.len()
                )
            }
            ReadUntilStop::Capacity => formatter.write_str("record buffer allocation failed"),
            ReadUntilStop::Io(cause) => write!(
                formatter,
                "record read failed after {} bytes: {cause}",
                self.prefix.len()
            ),
        }
    }
}

impl std::error::Error for ReadUntilError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.reason {
            ReadUntilStop::Io(cause) => Some(cause),
            ReadUntilStop::Limit | ReadUntilStop::Capacity => None,
        }
    }
}

/// Read bytes up to `delimiter` or clean EOF without exceeding `limit` payload bytes.
///
/// The delimiter is excluded from both `limit` and the returned payload.
/// Returns `Ok(None)` when already at clean EOF before reading any byte.
/// `ErrorKind::Interrupted` is retried transparently.
///
/// # Errors
/// Returns all bytes accepted so far when the record exceeds `limit`, allocation fails,
/// or the reader returns an error. On `Limit` and `Capacity`, unaccepted bytes stay
/// unread in `reader`.
pub fn read_until_bounded(
    reader: &mut impl BufRead,
    delimiter: u8,
    limit: usize,
) -> Result<Option<DelimitedRecord>, ReadUntilError> {
    let mut bytes = Vec::new();

    loop {
        let available = match reader.fill_buf() {
            Ok(buffer) => buffer,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(cause) => {
                return Err(ReadUntilError {
                    prefix: bytes,
                    reason: ReadUntilStop::Io(cause),
                });
            }
        };

        if available.is_empty() {
            return if bytes.is_empty() {
                Ok(None)
            } else {
                Ok(Some(DelimitedRecord {
                    bytes,
                    terminated: false,
                }))
            };
        }

        let remaining = limit.saturating_sub(bytes.len());
        let scan_len = available.len().min(remaining.saturating_add(1));
        if let Some(pos) = available[..scan_len].iter().position(|&b| b == delimiter) {
            if bytes.try_reserve(pos).is_err() {
                return Err(ReadUntilError {
                    prefix: bytes,
                    reason: ReadUntilStop::Capacity,
                });
            }
            bytes.extend_from_slice(&available[..pos]);
            reader.consume(pos.saturating_add(1));
            return Ok(Some(DelimitedRecord {
                bytes,
                terminated: true,
            }));
        }

        if available.len() > remaining {
            if bytes.try_reserve(remaining).is_err() {
                return Err(ReadUntilError {
                    prefix: bytes,
                    reason: ReadUntilStop::Capacity,
                });
            }
            bytes.extend_from_slice(&available[..remaining]);
            reader.consume(remaining);
            return Err(ReadUntilError {
                prefix: bytes,
                reason: ReadUntilStop::Limit,
            });
        }

        let take = available.len();
        if bytes.try_reserve(take).is_err() {
            return Err(ReadUntilError {
                prefix: bytes,
                reason: ReadUntilStop::Capacity,
            });
        }
        bytes.extend_from_slice(&available[..take]);
        reader.consume(take);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Read};

    #[test]
    fn empty_source_returns_none() {
        let mut reader = Cursor::new(b"");
        assert_eq!(read_until_bounded(&mut reader, b'\n', 4).unwrap(), None);
    }

    #[test]
    fn reads_exact_limit_record_with_delimiter_and_distinguishes_unterminated_eof() {
        let mut reader = Cursor::new(b"abc\nxyz");
        assert_eq!(
            read_until_bounded(&mut reader, b'\n', 3).unwrap(),
            Some(DelimitedRecord {
                bytes: b"abc".to_vec(),
                terminated: true,
            })
        );
        assert_eq!(
            read_until_bounded(&mut reader, b'\n', 3).unwrap(),
            Some(DelimitedRecord {
                bytes: b"xyz".to_vec(),
                terminated: false,
            })
        );
        assert_eq!(read_until_bounded(&mut reader, b'\n', 3).unwrap(), None);
    }

    #[test]
    fn rejects_oversized_record_preserving_prefix_and_leaving_excess_unread() {
        let mut reader = Cursor::new(b"abcdef\nnext");
        let err = read_until_bounded(&mut reader, b'\n', 4).unwrap_err();
        assert!(matches!(err.reason, ReadUntilStop::Limit));
        assert_eq!(err.prefix, b"abcd");

        let mut rest = String::new();
        reader.read_to_string(&mut rest).unwrap();
        assert_eq!(rest, "ef\nnext");
    }

    #[test]
    fn handles_zero_limit_for_empty_record_eof_and_nonempty_rejection() {
        let mut empty_line = Cursor::new(b"\n");
        assert_eq!(
            read_until_bounded(&mut empty_line, b'\n', 0).unwrap(),
            Some(DelimitedRecord {
                bytes: Vec::new(),
                terminated: true,
            })
        );
        assert_eq!(read_until_bounded(&mut empty_line, b'\n', 0).unwrap(), None);

        let mut nonempty = Cursor::new(b"x");
        let err = read_until_bounded(&mut nonempty, b'\n', 0).unwrap_err();
        assert!(matches!(err.reason, ReadUntilStop::Limit));
        assert_eq!(err.prefix, []);
        let mut left = Vec::new();
        nonempty.read_to_end(&mut left).unwrap();
        assert_eq!(left, b"x");
    }

    #[test]
    fn retries_interrupted_chunks_and_retains_prefix_on_io_error() {
        let mut reader = ChunkedBufReader {
            chunks: vec![
                Err(io::ErrorKind::Interrupted),
                Ok(b"he"),
                Err(io::ErrorKind::Interrupted),
                Ok(b"llo"),
                Err(io::ErrorKind::BrokenPipe),
            ],
            index: 0,
            pos: 0,
        };
        let err = read_until_bounded(&mut reader, b'\n', 16).unwrap_err();
        assert_eq!(err.prefix, b"hello");
        assert!(matches!(
            err.reason,
            ReadUntilStop::Io(ref cause) if cause.kind() == io::ErrorKind::BrokenPipe
        ));
    }

    #[test]
    fn rejects_oversized_record_split_across_multiple_buffer_fills() {
        let mut reader = ChunkedBufReader {
            chunks: vec![Ok(b"ab"), Ok(b"cd"), Ok(b"ef\n")],
            index: 0,
            pos: 0,
        };
        let err = read_until_bounded(&mut reader, b'\n', 4).unwrap_err();
        assert!(matches!(err.reason, ReadUntilStop::Limit));
        assert_eq!(err.prefix, b"abcd");
        let mut rest = Vec::new();
        reader.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, b"ef\n");
    }

    #[test]
    fn handles_delimiter_and_eof_at_exact_limit_on_next_fill() {
        let mut delimited = ChunkedBufReader {
            chunks: vec![Ok(b"ab"), Ok(b"cd"), Ok(b"\nnext")],
            index: 0,
            pos: 0,
        };
        assert_eq!(
            read_until_bounded(&mut delimited, b'\n', 4).unwrap(),
            Some(DelimitedRecord {
                bytes: b"abcd".to_vec(),
                terminated: true,
            })
        );
        let mut rest = Vec::new();
        delimited.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, b"next");

        let mut eof = ChunkedBufReader {
            chunks: vec![Ok(b"ab"), Ok(b"cd")],
            index: 0,
            pos: 0,
        };
        assert_eq!(
            read_until_bounded(&mut eof, b'\n', 4).unwrap(),
            Some(DelimitedRecord {
                bytes: b"abcd".to_vec(),
                terminated: false,
            })
        );
    }

    #[test]
    fn handles_zero_limit_empty_and_delimited_excess_and_max_limit() {
        let mut empty = Cursor::new(b"");
        assert_eq!(read_until_bounded(&mut empty, b'\n', 0).unwrap(), None);

        let mut excess = Cursor::new(b"x\n");
        let err = read_until_bounded(&mut excess, b'\n', 0).unwrap_err();
        assert!(matches!(err.reason, ReadUntilStop::Limit));
        assert_eq!(err.prefix, []);
        assert!(std::error::Error::source(&err).is_none());
        assert!(err.to_string().contains("0 byte limit"));
        let mut unread = Vec::new();
        excess.read_to_end(&mut unread).unwrap();
        assert_eq!(unread, b"x\n");

        let mut huge_limit = Cursor::new(b"ok\n");
        assert_eq!(
            read_until_bounded(&mut huge_limit, b'\n', usize::MAX).unwrap(),
            Some(DelimitedRecord {
                bytes: b"ok".to_vec(),
                terminated: true,
            })
        );
    }

    #[test]
    fn capacity_error_reports_allocation_failure_without_an_io_cause() {
        let error = ReadUntilError {
            prefix: b"partial".to_vec(),
            reason: ReadUntilStop::Capacity,
        };
        assert_eq!(error.to_string(), "record buffer allocation failed");
        assert!(std::error::Error::source(&error).is_none());
    }

    #[test]
    fn io_error_exposes_display_and_error_source() {
        let mut reader = ChunkedBufReader {
            chunks: vec![Ok(b"hi"), Err(io::ErrorKind::TimedOut)],
            index: 0,
            pos: 0,
        };
        let err = read_until_bounded(&mut reader, b'\n', 8).unwrap_err();
        assert!(std::error::Error::source(&err).is_some());
        assert!(err.to_string().contains("2 bytes"));
    }

    struct ChunkedBufReader<'a> {
        chunks: Vec<Result<&'a [u8], io::ErrorKind>>,
        index: usize,
        pos: usize,
    }

    impl Read for ChunkedBufReader<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let available = self.fill_buf()?;
            let take = available.len().min(buf.len());
            buf[..take].copy_from_slice(&available[..take]);
            self.consume(take);
            Ok(take)
        }
    }

    impl BufRead for ChunkedBufReader<'_> {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            let Some(chunk) = self.chunks.get(self.index) else {
                return Ok(&[]);
            };
            match chunk {
                Ok(bytes) => Ok(&bytes[self.pos..]),
                Err(kind) => {
                    self.index = self.index.saturating_add(1);
                    Err((*kind).into())
                }
            }
        }

        fn consume(&mut self, amt: usize) {
            if let Some(Ok(bytes)) = self.chunks.get(self.index) {
                self.pos = self.pos.saturating_add(amt);
                if self.pos >= bytes.len() {
                    self.index = self.index.saturating_add(1);
                    self.pos = 0;
                }
            }
        }
    }
}
