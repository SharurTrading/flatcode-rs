//! Strict, bounded streaming parsing of quoted byte-oriented CSV records.

use crate::csv_dialect::CsvDialect;
use crate::csv_limits::{CsvLimitError, CsvLimits};
use std::io::{self, BufRead};

/// Failure while decoding a CSV record.
#[derive(Debug)]
pub enum CsvReadError {
    /// The underlying reader failed.
    Io(io::Error),
    /// CSV syntax was invalid.
    Syntax,
    /// A configured size bound was exceeded.
    Limit(CsvLimitError),
    /// The reader was already stopped after an error.
    Stopped,
}

impl std::fmt::Display for CsvReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Syntax => f.write_str("invalid CSV record"),
            Self::Limit(limit) => write!(f, "CSV limit exceeded: {limit:?}"),
            Self::Stopped => f.write_str("CSV reader stopped"),
        }
    }
}

impl std::error::Error for CsvReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Syntax | Self::Limit(_) | Self::Stopped => None,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Mode {
    Start,
    Bare,
    Quoted,
    Closed,
}

/// A CSV reader that retains only one bounded record and stops on any error.
#[derive(Debug)]
pub struct CsvReader<R> {
    reader: R,
    dialect: CsvDialect,
    limits: CsvLimits,
    stopped: bool,
}

impl<R: BufRead> CsvReader<R> {
    /// Constructs a reader with a dialect and explicit size bounds.
    pub const fn new(reader: R, dialect: CsvDialect, limits: CsvLimits) -> Self {
        Self {
            reader,
            dialect,
            limits,
            stopped: false,
        }
    }

    /// Reads a complete logical record, preserving quoted line breaks.
    ///
    /// Empty input yields no records; an empty physical line yields one empty
    /// field. Accepts LF and CRLF outside quotes and an unterminated final line.
    ///
    /// # Errors
    ///
    /// Reports I/O, size and syntax errors. Stops permanently on the first error.
    pub fn read_record(&mut self) -> Result<Option<Vec<Vec<u8>>>, CsvReadError> {
        if self.stopped {
            return Err(CsvReadError::Stopped);
        }
        let result = self.next_record();
        if result.is_err() {
            self.stopped = true;
        }
        result
    }

    fn next_byte(&mut self, wire_bytes: &mut usize) -> Result<Option<u8>, CsvReadError> {
        let mut byte = [0];
        loop {
            match self.reader.read(&mut byte) {
                Ok(0) => return Ok(None),
                Ok(_) => break,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
                Err(error) => return Err(CsvReadError::Io(error)),
            }
        }
        *wire_bytes = wire_bytes
            .checked_add(1)
            .ok_or(CsvReadError::Limit(CsvLimitError::RecordBytes))?;
        self.limits
            .check(*wire_bytes, 0, 0)
            .map_err(CsvReadError::Limit)?;
        Ok(Some(byte[0]))
    }

    fn push_byte(&self, field: &mut Vec<u8>, byte: u8) -> Result<(), CsvReadError> {
        let length = field
            .len()
            .checked_add(1)
            .ok_or(CsvReadError::Limit(CsvLimitError::FieldBytes))?;
        self.limits
            .check(0, 0, length)
            .map_err(CsvReadError::Limit)?;
        field.push(byte);
        Ok(())
    }

    fn push_field(&self, row: &mut Vec<Vec<u8>>, field: &mut Vec<u8>) -> Result<(), CsvReadError> {
        let count = row
            .len()
            .checked_add(1)
            .ok_or(CsvReadError::Limit(CsvLimitError::Fields))?;
        self.limits
            .check(0, count, 0)
            .map_err(CsvReadError::Limit)?;
        row.push(std::mem::take(field));
        Ok(())
    }

    fn next_record(&mut self) -> Result<Option<Vec<Vec<u8>>>, CsvReadError> {
        let mut row = Vec::new();
        let mut field = Vec::new();
        let mut mode = Mode::Start;
        let mut wire_bytes = 0;
        while let Some(byte) = self.next_byte(&mut wire_bytes)? {
            match (mode, byte) {
                (Mode::Quoted, b'"') => mode = Mode::Closed,
                (Mode::Quoted, byte) => self.push_byte(&mut field, byte)?,
                (Mode::Closed, b'"') => {
                    self.push_byte(&mut field, b'"')?;
                    mode = Mode::Quoted;
                }
                (_, byte) if byte == self.dialect.delimiter() => {
                    self.push_field(&mut row, &mut field)?;
                    mode = Mode::Start;
                }
                (_, b'\n' | b'\r') => {
                    if byte == b'\r' && self.next_byte(&mut wire_bytes)? != Some(b'\n') {
                        return Err(CsvReadError::Syntax);
                    }
                    self.push_field(&mut row, &mut field)?;
                    return Ok(Some(row));
                }
                (Mode::Start, b'"') => mode = Mode::Quoted,
                (Mode::Bare, b'"') | (Mode::Closed, _) => return Err(CsvReadError::Syntax),
                (Mode::Start | Mode::Bare, byte) => {
                    self.push_byte(&mut field, byte)?;
                    mode = Mode::Bare;
                }
            }
        }
        if mode == Mode::Quoted {
            return Err(CsvReadError::Syntax);
        }
        if wire_bytes == 0 {
            return Ok(None);
        }
        self.push_field(&mut row, &mut field)?;
        Ok(Some(row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroUsize;

    #[test]
    fn reads_quoted_multiline_and_empty_fields_through_end_of_file() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(40).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::new(4).expect("positive fixture size"),
        };
        let mut reader = CsvReader::new(
            b"a,\"b,c\",\"x\"\"y\"\r\n\n\"a\nb\",z,".as_slice(),
            CsvDialect::default(),
            limits,
        );
        assert_eq!(
            reader
                .read_record()
                .expect("CSV input is syntactically valid"),
            Some(vec![b"a".to_vec(), b"b,c".to_vec(), b"x\"y".to_vec()])
        );
        assert_eq!(
            reader
                .read_record()
                .expect("CSV input is syntactically valid"),
            Some(vec![vec![]])
        );
        assert_eq!(
            reader
                .read_record()
                .expect("CSV input is syntactically valid"),
            Some(vec![b"a\nb".to_vec(), b"z".to_vec(), vec![]])
        );
        assert_eq!(
            reader
                .read_record()
                .expect("CSV input is syntactically valid"),
            None
        );
    }

    #[test]
    fn malformed_records_stop_subsequent_reads() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(40).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::new(4).expect("positive fixture size"),
        };
        for bad in [b"\"a".as_slice(), b"\"a\"x", b"a\"b", b"a\rb"] {
            let mut reader = CsvReader::new(bad, CsvDialect::default(), limits);
            assert!(matches!(reader.read_record(), Err(CsvReadError::Syntax)));
            assert!(matches!(reader.read_record(), Err(CsvReadError::Stopped)));
        }
    }

    #[test]
    fn reports_field_byte_and_field_count_limits() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(40).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::new(4).expect("positive fixture size"),
        };
        let mut long = CsvReader::new(b"01234567890".as_slice(), CsvDialect::default(), limits);
        assert!(matches!(
            long.read_record(),
            Err(CsvReadError::Limit(CsvLimitError::FieldBytes))
        ));
        let mut wide = CsvReader::new(b",,,,".as_slice(), CsvDialect::default(), limits);
        assert!(matches!(
            wide.read_record(),
            Err(CsvReadError::Limit(CsvLimitError::Fields))
        ));
    }
}
