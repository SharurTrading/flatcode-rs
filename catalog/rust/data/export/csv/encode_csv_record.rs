//! Dialect-aware CSV record encoding with wire and decoded-size bounds.

use crate::csv_dialect::CsvDialect;
use crate::csv_limits::{CsvLimitError, CsvLimits};

/// CSV record encoding failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CsvEncodeError {
    /// Zero fields cannot be represented as a CSV record.
    EmptyRecord,
    /// A configured size bound was exceeded.
    Limit(CsvLimitError),
}

fn append(output: &mut Vec<u8>, bytes: &[u8], limits: CsvLimits) -> Result<(), CsvEncodeError> {
    let size = output
        .len()
        .checked_add(bytes.len())
        .ok_or(CsvEncodeError::Limit(CsvLimitError::RecordBytes))?;
    limits.check(size, 0, 0).map_err(CsvEncodeError::Limit)?;
    output.extend_from_slice(bytes);
    Ok(())
}

/// Encodes one complete delimited record, doubling quotes and quoting fields
/// containing the delimiter, quotes or carriage return/line feed.
///
/// # Errors
///
/// Rejects empty records and records exceeding any configured limit.
pub fn encode_csv_record(
    fields: &[impl AsRef<[u8]>],
    dialect: CsvDialect,
    limits: CsvLimits,
) -> Result<Vec<u8>, CsvEncodeError> {
    if fields.is_empty() {
        return Err(CsvEncodeError::EmptyRecord);
    }
    let largest = fields
        .iter()
        .map(|field| field.as_ref().len())
        .max()
        .unwrap_or(0);
    limits
        .check(0, fields.len(), largest)
        .map_err(CsvEncodeError::Limit)?;
    let mut output = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
            append(&mut output, &[dialect.delimiter()], limits)?;
        }
        let field = field.as_ref();
        let quoted = field
            .iter()
            .any(|&byte| matches!(byte, b'"' | b'\r' | b'\n') || byte == dialect.delimiter());
        if quoted {
            append(&mut output, b"\"", limits)?;
            for &byte in field {
                if byte == b'"' {
                    append(&mut output, b"\"\"", limits)?;
                } else {
                    append(&mut output, &[byte], limits)?;
                }
            }
            append(&mut output, b"\"", limits)?;
        } else {
            append(&mut output, field, limits)?;
        }
    }
    append(&mut output, dialect.terminator(), limits)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv_dialect::CsvLineEnding;
    use crate::csv_reader::CsvReader;
    use std::num::NonZeroUsize;

    #[test]
    fn quotes_delimiters_and_quotes_and_preserves_empty_fields() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(8).expect("positive fixture size"),
            fields: NonZeroUsize::new(3).expect("positive fixture size"),
        };
        let dialect =
            CsvDialect::new(b';', CsvLineEnding::Lf).expect("semicolon is a valid delimiter");
        assert_eq!(
            encode_csv_record(&["a;b", "x\"y", ""], dialect, limits),
            Ok(b"\"a;b\";\"x\"\"y\";\n".to_vec())
        );
        assert_eq!(
            encode_csv_record(&[""], dialect, limits),
            Ok(b"\n".to_vec())
        );
    }

    #[test]
    fn rejects_empty_and_over_limit_records() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(8).expect("positive fixture size"),
            fields: NonZeroUsize::new(3).expect("positive fixture size"),
        };
        let dialect =
            CsvDialect::new(b';', CsvLineEnding::Lf).expect("semicolon is a valid delimiter");
        assert_eq!(
            encode_csv_record(&[] as &[&str], dialect, limits),
            Err(CsvEncodeError::EmptyRecord)
        );
        assert_eq!(
            encode_csv_record(&["123456789"], dialect, limits),
            Err(CsvEncodeError::Limit(CsvLimitError::FieldBytes))
        );
        let short = CsvLimits {
            record_bytes: NonZeroUsize::MIN,
            ..limits
        };
        assert_eq!(
            encode_csv_record(&["a"], dialect, short),
            Err(CsvEncodeError::Limit(CsvLimitError::RecordBytes))
        );
    }

    #[test]
    fn encoded_records_round_trip_through_reader() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(8).expect("positive fixture size"),
            fields: NonZeroUsize::new(3).expect("positive fixture size"),
        };
        let dialect =
            CsvDialect::new(b';', CsvLineEnding::Lf).expect("semicolon is a valid delimiter");
        for fields in [["", "", ""], ["a", "b;c", "d"], ["a\nb", "x\"y", "\r"]] {
            let bytes =
                encode_csv_record(&fields, dialect, limits).expect("fields fit within CSV limits");
            let mut reader = CsvReader::new(bytes.as_slice(), dialect, limits);
            assert_eq!(
                reader.read_record().expect("encoded record can be read"),
                Some(
                    fields
                        .iter()
                        .map(|value| value.as_bytes().to_vec())
                        .collect()
                )
            );
            assert_eq!(
                reader.read_record().expect("encoded record can be read"),
                None
            );
        }
    }
}
