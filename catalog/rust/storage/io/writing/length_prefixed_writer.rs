//! Write one little-endian u32 length-prefixed frame, matching `read_length_prefixed_frame`.

use std::error::Error;
use std::fmt;
use std::io::{self, Write};

/// A failed frame write.
#[derive(Debug)]
pub enum FrameWriteError {
    /// The payload exceeds the caller's limit or the u32 header range; nothing was written.
    PayloadTooLarge {
        /// Payload length in bytes.
        len: usize,
        /// Maximum configured payload byte count.
        max: usize,
    },
    /// The writer failed; the stream may hold a partial frame.
    Io(io::Error),
}

impl fmt::Display for FrameWriteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PayloadTooLarge { len, max } => {
                write!(formatter, "payload of {len} bytes exceeds limit of {max}")
            }
            Self::Io(error) => write!(formatter, "frame write failed: {error}"),
        }
    }
}

impl Error for FrameWriteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::PayloadTooLarge { .. } => None,
            Self::Io(error) => Some(error),
        }
    }
}

impl From<io::Error> for FrameWriteError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Writes a 4-byte little-endian length header followed by the payload.
///
/// The length is checked against `max_payload` and the u32 range before any byte is
/// written, so [`FrameWriteError::PayloadTooLarge`] leaves the writer untouched. An I/O
/// error after the check can leave a partial frame in the stream, which the matching
/// reader will reject; the caller must truncate or discard the stream in that case.
///
/// # Errors
///
/// Returns [`FrameWriteError::PayloadTooLarge`] for oversized payloads and
/// [`FrameWriteError::Io`] for writer failures.
pub fn write_length_prefixed_frame<W: Write>(
    writer: &mut W,
    payload: &[u8],
    max_payload: usize,
) -> Result<(), FrameWriteError> {
    let length = u32::try_from(payload.len())
        .ok()
        .filter(|_| payload.len() <= max_payload);
    let Some(length) = length else {
        return Err(FrameWriteError::PayloadTooLarge {
            len: payload.len(),
            max: max_payload,
        });
    };
    writer.write_all(&length.to_le_bytes())?;
    writer.write_all(payload)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct OneByteWriter {
        bytes: Vec<u8>,
    }

    impl Write for OneByteWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            let taken = buffer.len().min(1);
            self.bytes.extend_from_slice(&buffer[..taken]);
            Ok(taken)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct BrokenWriter;

    impl Write for BrokenWriter {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::StorageFull, "disk gone"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn writes_exact_little_endian_header_then_payload() {
        let mut out = Vec::new();
        write_length_prefixed_frame(&mut out, b"abc", 16).expect("write frame");
        assert_eq!(out, [3, 0, 0, 0, b'a', b'b', b'c']);
        let mut manual = 258_u32.to_le_bytes().to_vec();
        manual.extend_from_slice(&[7; 258]);
        let mut out = Vec::new();
        write_length_prefixed_frame(&mut out, &[7; 258], 258).expect("write larger frame");
        assert_eq!(out, manual);
    }

    #[test]
    fn empty_payload_writes_only_a_zero_header() {
        let mut out = Vec::new();
        write_length_prefixed_frame(&mut out, b"", 0).expect("write empty frame");
        assert_eq!(out, [0, 0, 0, 0]);
    }

    #[test]
    fn too_large_payload_writes_nothing() {
        let mut out = Vec::new();
        let error = write_length_prefixed_frame(&mut out, b"abcd", 3).expect_err("oversized");
        assert!(matches!(
            error,
            FrameWriteError::PayloadTooLarge { len: 4, max: 3 }
        ));
        assert_eq!(out, Vec::<u8>::new());
        assert_eq!(error.to_string(), "payload of 4 bytes exceeds limit of 3");
    }

    #[test]
    fn payload_at_the_limit_is_accepted() {
        let mut out = Vec::new();
        write_length_prefixed_frame(&mut out, b"abc", 3).expect("write at-limit frame");
        assert_eq!(out.len(), 7);
    }

    #[test]
    fn partial_writer_still_receives_the_whole_frame() {
        let mut writer = OneByteWriter { bytes: Vec::new() };
        write_length_prefixed_frame(&mut writer, b"hi", 8).expect("write through short writes");
        assert_eq!(writer.bytes, [2, 0, 0, 0, b'h', b'i']);
    }

    #[test]
    fn io_error_is_propagated_with_its_source() {
        let error = write_length_prefixed_frame(&mut BrokenWriter, b"hi", 8).expect_err("broken");
        match &error {
            FrameWriteError::Io(inner) => assert_eq!(inner.kind(), io::ErrorKind::StorageFull),
            FrameWriteError::PayloadTooLarge { .. } => panic!("unexpected: {error:?}"),
        }
        assert!(error.source().is_some());
    }
}
