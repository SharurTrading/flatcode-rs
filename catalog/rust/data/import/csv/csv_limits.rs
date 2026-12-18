//! Shared record, field and column bounds for CSV readers and writers.

use std::num::NonZeroUsize;

/// CSV resource bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CsvLimits {
    /// Maximum encoded record bytes, including record terminator if present.
    pub record_bytes: NonZeroUsize,
    /// Maximum decoded field bytes.
    pub field_bytes: NonZeroUsize,
    /// Maximum number of fields in a record.
    pub fields: NonZeroUsize,
}

/// The limit crossed during record processing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CsvLimitError {
    /// Encoded record was too long.
    RecordBytes,
    /// A single decoded field was too long.
    FieldBytes,
    /// Record contained too many fields.
    Fields,
}

impl CsvLimits {
    /// Checks a record's wire size, field count and largest decoded field.
    ///
    /// # Errors
    ///
    /// Returns the first exceeded limit in record, count, field order.
    pub fn check(
        self,
        wire_bytes: usize,
        field_count: usize,
        largest_field: usize,
    ) -> Result<(), CsvLimitError> {
        if wire_bytes > self.record_bytes.get() {
            Err(CsvLimitError::RecordBytes)
        } else if field_count > self.fields.get() {
            Err(CsvLimitError::Fields)
        } else if largest_field > self.field_bytes.get() {
            Err(CsvLimitError::FieldBytes)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sizes_at_or_below_limits() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(8).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(3).expect("positive fixture size"),
            fields: NonZeroUsize::new(2).expect("positive fixture size"),
        };
        assert_eq!(limits.check(8, 2, 3), Ok(()));
        assert_eq!(limits.check(0, 0, 0), Ok(()));
    }

    #[test]
    fn reports_each_exceeded_limit() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(8).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(3).expect("positive fixture size"),
            fields: NonZeroUsize::new(2).expect("positive fixture size"),
        };
        assert_eq!(limits.check(9, 2, 3), Err(CsvLimitError::RecordBytes));
        assert_eq!(limits.check(8, 3, 3), Err(CsvLimitError::Fields));
        assert_eq!(limits.check(8, 2, 4), Err(CsvLimitError::FieldBytes));
    }
}
