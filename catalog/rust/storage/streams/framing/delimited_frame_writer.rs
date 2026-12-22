//! Write one single-byte-delimited frame, validating before any output.

use core::fmt;
use std::io::{self, Write};

/// Why writing a delimited frame failed.
#[derive(Debug)]
pub enum DelimitedWriteError {
    /// The payload itself contains the delimiter byte.
    ContainsDelimiter {
        /// Index of the first delimiter byte inside the payload.
        position: usize,
    },
    /// The payload exceeds the size limit.
    PayloadTooLarge {
        /// Payload length in bytes.
        len: usize,
        /// The limit that was exceeded.
        max: usize,
    },
    /// The underlying writer failed; some bytes may already be written.
    Io(io::Error),
}

impl fmt::Display for DelimitedWriteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContainsDelimiter { position } => {
                write!(
                    formatter,
                    "payload contains the delimiter at byte {position}"
                )
            }
            Self::PayloadTooLarge { len, max } => {
                write!(
                    formatter,
                    "payload of {len} bytes exceeds the {max}-byte limit"
                )
            }
            Self::Io(error) => write!(formatter, "delimited frame write failed: {error}"),
        }
    }
}

impl std::error::Error for DelimitedWriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::ContainsDelimiter { .. } | Self::PayloadTooLarge { .. } => None,
        }
    }
}

impl From<io::Error> for DelimitedWriteError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Write `payload` followed by one `delimiter` byte.
///
/// This matches the `delimiter_accumulator` convention: the delimiter
/// is excluded from the payload a reader recovers, and an empty payload
/// is a valid frame written as just the delimiter byte. Validation
/// (delimiter scan, then the `max_payload` limit) runs completely
/// before the first write, so a validation error leaves `writer`
/// untouched; an I/O error may leave a partial frame behind.
///
/// # Errors
/// Returns [`DelimitedWriteError::ContainsDelimiter`] or
/// [`DelimitedWriteError::PayloadTooLarge`] without writing anything,
/// or [`DelimitedWriteError::Io`] when the writer fails.
pub fn write_delimited_frame<W: Write>(
    writer: &mut W,
    payload: &[u8],
    delimiter: u8,
    max_payload: usize,
) -> Result<(), DelimitedWriteError> {
    if let Some(position) = payload.iter().position(|byte| *byte == delimiter) {
        return Err(DelimitedWriteError::ContainsDelimiter { position });
    }
    if payload.len() > max_payload {
        return Err(DelimitedWriteError::PayloadTooLarge {
            len: payload.len(),
            max: max_payload,
        });
    }
    writer.write_all(payload)?;
    writer.write_all(&[delimiter])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_payload_then_one_delimiter_byte() {
        let mut out = Vec::new();
        write_delimited_frame(&mut out, b"abc", b'\n', 16).expect("frame writes");
        assert_eq!(out, b"abc\n".to_vec());
    }

    #[test]
    fn empty_payload_writes_just_the_delimiter() {
        let mut out = Vec::new();
        write_delimited_frame(&mut out, &[], 0, 16).expect("empty frame writes");
        assert_eq!(out, [0_u8]);
    }

    #[test]
    fn delimiter_inside_payload_is_rejected_and_writes_nothing() {
        let mut out = b"prior".to_vec();
        let rejected = write_delimited_frame(&mut out, b"a\nb", b'\n', 16)
            .expect_err("embedded delimiter rejected");
        assert!(matches!(
            rejected,
            DelimitedWriteError::ContainsDelimiter { position: 1 }
        ));
        assert_eq!(out, b"prior".to_vec());
    }

    #[test]
    fn oversize_payload_is_rejected_and_writes_nothing() {
        let mut out = Vec::new();
        let rejected = write_delimited_frame(&mut out, b"toolong", b'\n', 3)
            .expect_err("oversize payload rejected");
        assert!(matches!(
            rejected,
            DelimitedWriteError::PayloadTooLarge { len: 7, max: 3 }
        ));
        assert_eq!(out, Vec::<u8>::new());
    }

    #[test]
    fn payload_at_exactly_max_payload_writes() {
        let mut out = Vec::new();
        write_delimited_frame(&mut out, b"abc", b';', 3).expect("boundary payload writes");
        assert_eq!(out, b"abc;".to_vec());
    }

    #[test]
    fn successive_frames_concatenate_without_extra_bytes() {
        let mut out = Vec::new();
        write_delimited_frame(&mut out, b"one", b'\n', 8).expect("first frame");
        write_delimited_frame(&mut out, &[], b'\n', 8).expect("empty frame");
        write_delimited_frame(&mut out, b"two", b'\n', 8).expect("third frame");
        assert_eq!(out, b"one\n\ntwo\n".to_vec());
    }

    #[test]
    fn writer_failure_surfaces_as_the_io_variant() {
        struct AlwaysFail;

        impl Write for AlwaysFail {
            fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("planned failure"))
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut failing = AlwaysFail;
        let rejected =
            write_delimited_frame(&mut failing, b"abc", b'\n', 8).expect_err("writer fails");
        assert!(matches!(rejected, DelimitedWriteError::Io(_)));
    }
}
