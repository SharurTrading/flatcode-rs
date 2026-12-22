//! Copy a stream while counting it and checksumming it, optionally against an expected checksum.

use crate::checksum_writer::ChecksumWriter;
use crate::counting_reader::CountingReader;
use std::error::Error;
use std::fmt;
use std::io::{self, Read, Write};

/// What a completed copy moved and computed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CopyReceipt {
    bytes: u64,
    checksum: u32,
}

impl CopyReceipt {
    /// Returns the number of bytes copied.
    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Returns the CRC-32 checksum of the copied bytes.
    #[must_use]
    pub const fn checksum(&self) -> u32 {
        self.checksum
    }
}

/// A verified copy failed or disagreed with the expected checksum.
#[derive(Debug)]
pub enum VerifiedCopyError {
    /// The underlying reader or writer failed.
    Io(io::Error),
    /// The copy completed but its checksum differs from the expectation.
    ///
    /// The bytes were still written to the destination before the mismatch was
    /// detected: verification here is after-the-fact detection, not prevention.
    ChecksumMismatch {
        /// The checksum the caller expected.
        expected: u32,
        /// The checksum computed over the bytes actually written.
        actual: u32,
        /// The number of bytes written before the mismatch was detected.
        bytes: u64,
    },
}

impl fmt::Display for VerifiedCopyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "verified copy I/O failure: {error}"),
            Self::ChecksumMismatch {
                expected,
                actual,
                bytes,
            } => write!(
                formatter,
                "checksum mismatch after writing {bytes} bytes: expected {expected:#010x}, computed {actual:#010x}"
            ),
        }
    }
}

impl Error for VerifiedCopyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::ChecksumMismatch { .. } => None,
        }
    }
}

impl From<io::Error> for VerifiedCopyError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Copies all of `reader` into `writer`, flushing it, and returns the receipt.
///
/// The byte count comes from wrapping the reader in a [`CountingReader`] and the
/// checksum from wrapping the writer in a [`ChecksumWriter`]; the two counts are
/// cross-checked before the receipt is returned.
///
/// ```
/// use app_components::verified_copy::copy_with_checksum;
/// let receipt = copy_with_checksum(&b"123456789"[..], Vec::new())?;
/// assert_eq!(receipt.bytes(), 9);
/// assert_eq!(receipt.checksum(), 0xCBF4_3926);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns the reader's, writer's or flush I/O error, and an `InvalidData` error
/// if the reader and writer disagree on the byte count.
pub fn copy_with_checksum<R: Read, W: Write>(reader: R, writer: W) -> io::Result<CopyReceipt> {
    let mut counting = CountingReader::new(reader);
    let mut checksumming = ChecksumWriter::new(writer);
    io::copy(&mut counting, &mut checksumming)?;
    checksumming.flush()?;
    if counting.bytes_read() != checksumming.bytes_written() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "reader and writer byte counts differ",
        ));
    }
    Ok(CopyReceipt {
        bytes: counting.bytes_read(),
        checksum: checksumming.checksum(),
    })
}

/// Copies like [`copy_with_checksum`] and then compares the checksum with
/// `expected_checksum`.
///
/// On a mismatch the copied bytes remain in the destination; the caller decides
/// whether to discard them.
///
/// # Errors
///
/// Returns [`VerifiedCopyError::Io`] for copy failures and
/// [`VerifiedCopyError::ChecksumMismatch`] when the completed copy's checksum is
/// not the expected one.
pub fn verified_copy<R: Read, W: Write>(
    reader: R,
    writer: W,
    expected_checksum: u32,
) -> Result<CopyReceipt, VerifiedCopyError> {
    let receipt = copy_with_checksum(reader, writer)?;
    if receipt.checksum() != expected_checksum {
        return Err(VerifiedCopyError::ChecksumMismatch {
            expected: expected_checksum,
            actual: receipt.checksum(),
            bytes: receipt.bytes(),
        });
    }
    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_bytes_and_reports_the_known_checksum() {
        let mut output = Vec::new();
        let receipt = copy_with_checksum(&b"123456789"[..], &mut output).expect("copy succeeds");
        assert_eq!(receipt.bytes(), 9);
        assert_eq!(receipt.checksum(), 0xCBF4_3926);
        assert_eq!(output, b"123456789");
    }

    #[test]
    fn empty_input_copies_zero_bytes_with_zero_checksum() {
        let mut output = Vec::new();
        let receipt = copy_with_checksum(&[][..], &mut output).expect("copy succeeds");
        assert_eq!(receipt.bytes(), 0);
        assert_eq!(receipt.checksum(), 0);
        assert_eq!(output, [] as [u8; 0]);
    }

    #[test]
    fn verified_copy_accepts_the_expected_checksum() {
        let mut output = Vec::new();
        let receipt =
            verified_copy(&b"hello"[..], &mut output, 0x3610_A686).expect("checksum matches");
        assert_eq!(receipt.bytes(), 5);
        assert_eq!(output, b"hello");
    }

    #[test]
    fn mismatch_reports_both_checksums_and_keeps_the_written_bytes() {
        let mut output = Vec::new();
        let error = verified_copy(&b"hello"[..], &mut output, 1).expect_err("checksum differs");
        match error {
            VerifiedCopyError::ChecksumMismatch {
                expected,
                actual,
                bytes,
            } => {
                assert_eq!(expected, 1);
                assert_eq!(actual, 0x3610_A686);
                assert_eq!(bytes, 5);
            }
            other @ VerifiedCopyError::Io(_) => panic!("unexpected error: {other:?}"),
        }
        assert_eq!(output, b"hello");
    }

    #[test]
    fn reader_and_writer_failures_become_io_errors() {
        let error = verified_copy(FailingReader, Vec::new(), 0).expect_err("reader fails");
        assert!(matches!(error, VerifiedCopyError::Io(_)));
        assert!(error.source().is_some());
        let error = copy_with_checksum(&b"data"[..], FailingWriter).expect_err("writer fails");
        assert_eq!(error.kind(), io::ErrorKind::Other);
    }

    #[test]
    fn error_display_names_expected_and_actual_checksums() {
        let error = VerifiedCopyError::ChecksumMismatch {
            expected: 1,
            actual: 2,
            bytes: 3,
        };
        assert_eq!(
            error.to_string(),
            "checksum mismatch after writing 3 bytes: expected 0x00000001, computed 0x00000002"
        );
    }

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("planned write failure"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct FailingReader;

    impl Read for FailingReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("planned read failure"))
        }
    }
}
