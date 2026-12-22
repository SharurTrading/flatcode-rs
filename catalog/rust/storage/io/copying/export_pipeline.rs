//! Export records as length-prefixed frames with a checksum receipt.

use crate::checksum_writer::ChecksumWriter;
pub use crate::length_prefixed_writer::FrameWriteError;
use crate::length_prefixed_writer::write_length_prefixed_frame;
use std::error::Error;
use std::fmt;
use std::io::Write;

/// What a completed export wrote.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExportReceipt {
    /// Records written as frames.
    pub records: u64,
    /// Total bytes written, including the 4-byte frame headers.
    pub bytes_written: u64,
    /// CRC-32 (IEEE) of every byte written.
    pub checksum: u32,
}

/// A failed export; frames for earlier records may already be in the stream.
#[derive(Debug)]
pub enum ExportError {
    /// Writing one record's frame, or the final flush, failed.
    Frame(FrameWriteError),
}

impl fmt::Display for ExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(error) => write!(formatter, "export failed: {error}"),
        }
    }
}

impl Error for ExportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Frame(error) => Some(error),
        }
    }
}

impl From<FrameWriteError> for ExportError {
    fn from(error: FrameWriteError) -> Self {
        Self::Frame(error)
    }
}

/// Writes each record as a little-endian `u32` length-prefixed frame and flushes.
///
/// The writer is consumed; the receipt's checksum and byte count let the
/// caller verify what landed without rereading the stream. A record above
/// `max_payload` bytes aborts the export at that record: frames for earlier
/// records are already written and are not rolled back, so the caller must
/// discard or truncate the stream after any error. The offending record
/// itself writes nothing.
///
/// ```
/// use app_components::export_pipeline::export_framed_records;
/// let receipt = export_framed_records(Vec::new(), [b"ab".to_vec(), Vec::new()], 8)?;
/// assert_eq!(receipt.records, 2);
/// assert_eq!(receipt.bytes_written, 10);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`ExportError::Frame`] wrapping [`FrameWriteError::PayloadTooLarge`]
/// for an oversized record and [`FrameWriteError::Io`] for writer or flush
/// failures.
pub fn export_framed_records<W: Write>(
    writer: W,
    records: impl IntoIterator<Item = Vec<u8>>,
    max_payload: usize,
) -> Result<ExportReceipt, ExportError> {
    let mut checksum_writer = ChecksumWriter::new(writer);
    let mut count = 0_u64;
    for record in records {
        write_length_prefixed_frame(&mut checksum_writer, &record, max_payload)?;
        count = count.saturating_add(1);
    }
    checksum_writer.flush().map_err(FrameWriteError::from)?;
    Ok(ExportReceipt {
        records: count,
        bytes_written: checksum_writer.bytes_written(),
        checksum: checksum_writer.checksum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::io;
    use std::rc::Rc;

    #[test]
    fn writes_exact_frame_bytes_for_two_records() {
        let writer = SharedWriter::default();
        let receipt = export_framed_records(writer.clone(), [b"ab".to_vec(), Vec::new()], 8)
            .expect("export two records");
        let expected: Vec<u8> = vec![2, 0, 0, 0, b'a', b'b', 0, 0, 0, 0];
        assert_eq!(*writer.bytes.borrow(), expected);
        assert_eq!(receipt.records, 2);
        assert_eq!(receipt.bytes_written, 10);
        let mut checker = ChecksumWriter::new(Vec::new());
        checker
            .write_all(&expected)
            .expect("checksum expected bytes");
        assert_eq!(receipt.checksum, checker.checksum());
    }

    #[test]
    fn empty_input_writes_nothing_with_zero_checksum() {
        let writer = SharedWriter::default();
        let receipt = export_framed_records(writer.clone(), Vec::<Vec<u8>>::new(), 8)
            .expect("export no records");
        assert_eq!(
            receipt,
            ExportReceipt {
                records: 0,
                bytes_written: 0,
                checksum: 0
            }
        );
        assert!(writer.bytes.borrow().is_empty());
    }

    #[test]
    fn records_at_the_payload_limit_are_accepted() {
        let writer = SharedWriter::default();
        let receipt = export_framed_records(writer.clone(), [vec![7_u8; 4]], 4)
            .expect("export at-limit record");
        assert_eq!(receipt.records, 1);
        assert_eq!(receipt.bytes_written, 8);
        assert_eq!(*writer.bytes.borrow(), [4, 0, 0, 0, 7, 7, 7, 7]);
    }

    #[test]
    fn oversized_record_aborts_after_earlier_frames_were_written() {
        let writer = SharedWriter::default();
        let error = export_framed_records(writer.clone(), [b"ok".to_vec(), b"toolong".to_vec()], 3)
            .expect_err("oversized second record");
        assert!(matches!(
            error,
            ExportError::Frame(FrameWriteError::PayloadTooLarge { len: 7, max: 3 })
        ));
        assert_eq!(*writer.bytes.borrow(), [2, 0, 0, 0, b'o', b'k']);
        assert!(
            error
                .to_string()
                .contains("payload of 7 bytes exceeds limit of 3")
        );
    }

    #[test]
    fn writer_failure_surfaces_as_a_frame_io_error_with_source() {
        let error =
            export_framed_records(BrokenWriter, [b"a".to_vec()], 8).expect_err("broken writer");
        match &error {
            ExportError::Frame(FrameWriteError::Io(inner)) => {
                assert_eq!(inner.kind(), io::ErrorKind::StorageFull);
            }
            ExportError::Frame(other @ FrameWriteError::PayloadTooLarge { .. }) => {
                panic!("unexpected error: {other:?}")
            }
        }
        assert!(error.source().is_some());
    }

    #[test]
    fn separate_records_are_not_merged_into_one_frame() {
        let writer = SharedWriter::default();
        let receipt = export_framed_records(writer.clone(), [vec![1], vec![2], vec![3]], 8)
            .expect("export three one-byte records");
        assert_eq!(receipt.records, 3);
        assert_eq!(receipt.bytes_written, 15);
        assert_eq!(
            *writer.bytes.borrow(),
            [1, 0, 0, 0, 1, 1, 0, 0, 0, 2, 1, 0, 0, 0, 3]
        );
    }

    #[derive(Clone, Debug, Default)]
    struct SharedWriter {
        bytes: Rc<RefCell<Vec<u8>>>,
    }

    impl Write for SharedWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.bytes.borrow_mut().extend_from_slice(buffer);
            Ok(buffer.len())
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
}
