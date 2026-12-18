//! Inspecting column completeness and size before committing imported data.

/// Observed statistics for one text column.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ColumnProfile {
    /// Rows containing a nonempty cell.
    pub populated: usize,
    /// Rows containing an empty cell.
    pub empty: usize,
    /// Rows that have no field at this position.
    pub absent: usize,
    /// Largest observed field byte length.
    pub max_bytes: usize,
}

/// Shape error encountered while profiling declared columns.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProfileWidthError {
    /// Zero-based row containing undeclared columns.
    pub row: usize,
    /// Actual row width.
    pub actual: usize,
}

/// Profiles a table with a declared column count, distinguishing missing and
/// explicitly empty cells and tracking maximum UTF-8 byte length.
///
/// # Errors
///
/// Rejects any row exceeding the declared width.
pub fn column_profile(
    rows: &[Vec<String>],
    width: usize,
) -> Result<Vec<ColumnProfile>, ProfileWidthError> {
    let mut profiles = vec![ColumnProfile::default(); width];
    for (row_index, row) in rows.iter().enumerate() {
        if row.len() > width {
            return Err(ProfileWidthError {
                row: row_index,
                actual: row.len(),
            });
        }
        for (column, profile) in profiles.iter_mut().enumerate() {
            match row.get(column) {
                Some(value) if value.is_empty() => profile.empty = profile.empty.saturating_add(1),
                Some(value) => {
                    profile.populated = profile.populated.saturating_add(1);
                    profile.max_bytes = profile.max_bytes.max(value.len());
                }
                None => profile.absent = profile.absent.saturating_add(1),
            }
        }
    }
    Ok(profiles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_populated_empty_absent_and_maximum_byte_length_per_column() {
        let rows = [
            vec!["é".to_owned(), String::new()],
            vec!["x".to_owned()],
            vec![],
        ];
        assert_eq!(
            column_profile(&rows, 2),
            Ok(vec![
                ColumnProfile {
                    populated: 2,
                    empty: 0,
                    absent: 1,
                    max_bytes: 2
                },
                ColumnProfile {
                    populated: 0,
                    empty: 1,
                    absent: 2,
                    max_bytes: 0
                },
            ])
        );
    }

    #[test]
    fn rejects_rows_wider_than_requested_columns() {
        let rows = [
            vec!["é".to_owned(), String::new()],
            vec!["x".to_owned()],
            vec![],
        ];
        assert_eq!(
            column_profile(&rows, 1),
            Err(ProfileWidthError { row: 0, actual: 2 })
        );
    }

    #[test]
    fn empty_rows_produce_default_profiles_for_requested_width() {
        assert_eq!(
            column_profile(&[], 2),
            Ok(vec![ColumnProfile::default(); 2])
        );
        assert_eq!(column_profile(&[], 0), Ok(vec![]));
    }
}
