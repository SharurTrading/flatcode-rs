//! Duplicate detection for composite typed row keys.

use crate::parse_cell::CellValue;
use std::collections::{BTreeMap, BTreeSet};

/// Policy on null components of a compound key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NullKeys {
    /// Rows with any null key component do not participate.
    Ignore,
    /// Null components compare equal to other nulls.
    Equal,
}

/// Invalid key selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompoundKeyError {
    /// Key must contain at least one column.
    Empty,
    /// Column index was selected more than once.
    RepeatedColumn,
    /// A selected column was absent from a row.
    MissingColumn {
        /// Zero-based row index.
        row: usize,
        /// Missing column index.
        column: usize,
    },
}

/// Reports repeated compound keys as groups of row positions. Key columns are
/// compared in specified order using exact typed cell equality.
///
/// # Errors
///
/// Rejects empty or repeated key columns and missing selected cells.
pub fn compound_duplicates(
    rows: &[Vec<CellValue>],
    columns: &[usize],
    nulls: NullKeys,
) -> Result<Vec<Vec<usize>>, CompoundKeyError> {
    if columns.is_empty() {
        return Err(CompoundKeyError::Empty);
    }
    let unique: BTreeSet<_> = columns.iter().collect();
    if unique.len() != columns.len() {
        return Err(CompoundKeyError::RepeatedColumn);
    }
    let mut groups: BTreeMap<Vec<&CellValue>, Vec<usize>> = BTreeMap::new();
    for (row_index, row) in rows.iter().enumerate() {
        let mut key = Vec::new();
        for &column in columns {
            key.push(row.get(column).ok_or(CompoundKeyError::MissingColumn {
                row: row_index,
                column,
            })?);
        }
        if nulls == NullKeys::Ignore && key.contains(&&CellValue::Null) {
            continue;
        }
        groups.entry(key).or_default().push(row_index);
    }
    Ok(groups.into_values().filter(|rows| rows.len() > 1).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_compound_duplicates_according_to_null_key_policy() {
        let rows = [
            vec![CellValue::Integer(1), CellValue::Null],
            vec![CellValue::Integer(1), CellValue::Null],
            vec![CellValue::Integer(2), CellValue::Boolean(true)],
            vec![CellValue::Integer(2), CellValue::Boolean(true)],
            vec![CellValue::Integer(2), CellValue::Boolean(false)],
        ];
        assert_eq!(
            compound_duplicates(&rows, &[0, 1], NullKeys::Ignore),
            Ok(vec![vec![2, 3]])
        );
        assert_eq!(
            compound_duplicates(&rows, &[0, 1], NullKeys::Equal),
            Ok(vec![vec![0, 1], vec![2, 3]])
        );
    }

    #[test]
    fn rejects_repeated_missing_or_empty_key_columns() {
        let rows = [
            vec![CellValue::Integer(1), CellValue::Null],
            vec![CellValue::Integer(1), CellValue::Null],
            vec![CellValue::Integer(2), CellValue::Boolean(true)],
            vec![CellValue::Integer(2), CellValue::Boolean(true)],
            vec![CellValue::Integer(2), CellValue::Boolean(false)],
        ];
        assert_eq!(
            compound_duplicates(&rows, &[0, 0], NullKeys::Equal),
            Err(CompoundKeyError::RepeatedColumn)
        );
        assert_eq!(
            compound_duplicates(&rows, &[2], NullKeys::Ignore),
            Err(CompoundKeyError::MissingColumn { row: 0, column: 2 })
        );
        assert_eq!(
            compound_duplicates(&rows, &[], NullKeys::Equal),
            Err(CompoundKeyError::Empty)
        );
    }
}
