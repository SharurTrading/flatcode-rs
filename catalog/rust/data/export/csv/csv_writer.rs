//! Validated CSV writes that stop after uncertain I/O failure.

use crate::csv_dialect::CsvDialect;
use crate::csv_limits::CsvLimits;
use crate::encode_csv_record::{CsvEncodeError, encode_csv_record};
use std::io::{self, Write};

/// Failure to emit a CSV record or flush data.
#[derive(Debug)]
pub enum CsvWriteError {
    /// Input failed encoding before any write.
    Encode(CsvEncodeError),
    /// Some bytes may already have reached the destination.
    Io(io::Error),
    /// Writer stopped after an earlier I/O failure.
    Stopped,
}

/// CSV output over a caller-owned destination.
#[derive(Debug)]
pub struct CsvWriter<W> {
    writer: W,
    dialect: CsvDialect,
    limits: CsvLimits,
    stopped: bool,
}

impl<W: Write> CsvWriter<W> {
    /// Creates a writer with fixed dialect and bounds.
    pub const fn new(writer: W, dialect: CsvDialect, limits: CsvLimits) -> Self {
        Self {
            writer,
            dialect,
            limits,
            stopped: false,
        }
    }

    /// Encodes and writes an entire record.
    ///
    /// # Errors
    ///
    /// Encoding errors write nothing and permit retry. I/O errors stop the writer.
    pub fn write_record(&mut self, fields: &[impl AsRef<[u8]>]) -> Result<(), CsvWriteError> {
        if self.stopped {
            return Err(CsvWriteError::Stopped);
        }
        let bytes =
            encode_csv_record(fields, self.dialect, self.limits).map_err(CsvWriteError::Encode)?;
        if let Err(error) = self.writer.write_all(&bytes) {
            self.stopped = true;
            return Err(CsvWriteError::Io(error));
        }
        Ok(())
    }

    /// Flushes the underlying writer. Does not guarantee filesystem durability.
    ///
    /// # Errors
    ///
    /// Stops the writer on a flush failure; returns an error if already stopped.
    pub fn flush(&mut self) -> Result<(), CsvWriteError> {
        if self.stopped {
            return Err(CsvWriteError::Stopped);
        }
        if let Err(error) = self.writer.flush() {
            self.stopped = true;
            return Err(CsvWriteError::Io(error));
        }
        Ok(())
    }

    /// Returns the underlying destination without an implicit flush.
    #[must_use]
    pub fn into_inner(self) -> W {
        self.writer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroUsize;

    #[test]
    fn encoding_failure_leaves_writer_usable() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(8).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(3).expect("positive fixture size"),
            fields: NonZeroUsize::MIN,
        };
        let mut writer = CsvWriter::new(Vec::new(), CsvDialect::default(), limits);
        assert!(matches!(
            writer.write_record(&["long"]),
            Err(CsvWriteError::Encode(_))
        ));
        writer
            .write_record(&["a"])
            .expect("short field fits within limits");
        writer.flush().expect("vector-backed writer can flush");
        assert_eq!(writer.into_inner(), b"a\r\n");
    }

    #[test]
    fn io_failure_stops_subsequent_writes_and_flush() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("write failure"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Err(io::Error::other("flush failure"))
            }
        }
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(8).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(3).expect("positive fixture size"),
            fields: NonZeroUsize::MIN,
        };
        let mut broken = CsvWriter::new(Broken, CsvDialect::default(), limits);
        assert!(matches!(
            broken.write_record(&["a"]),
            Err(CsvWriteError::Io(_))
        ));
        assert!(matches!(
            broken.write_record(&["b"]),
            Err(CsvWriteError::Stopped)
        ));
        assert!(matches!(broken.flush(), Err(CsvWriteError::Stopped)));
    }
}
