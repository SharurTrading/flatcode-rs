//! Preview per-column candidate types for a rectangular table.

use crate::candidate_cell_types::{TypeCandidates, candidate_cell_types};
use crate::parse_cell::CellType;
/// Returns sample-compatible types for each declared column.
///
/// # Errors
/// Reports the position of the first malformed row.
pub fn column_type_preview(
    rows: &[Vec<Option<&str>>],
    width: usize,
    candidates: &[CellType],
) -> Result<Vec<TypeCandidates>, usize> {
    if let Some(position) = rows.iter().position(|row| row.len() != width) {
        return Err(position);
    }
    Ok((0..width)
        .map(|column| {
            let samples: Vec<_> = rows
                .iter()
                .map(|row| row.get(column).copied().flatten())
                .collect();
            candidate_cell_types(&samples, candidates)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_each_column_independently() {
        assert_eq!(
            column_type_preview(
                &[vec![Some("1"), Some("true")], vec![None, Some("false")]],
                2,
                &[CellType::Integer, CellType::Boolean]
            ),
            Ok(vec![
                TypeCandidates {
                    populated: 1,
                    missing: 1,
                    compatible: vec![CellType::Integer]
                },
                TypeCandidates {
                    populated: 2,
                    missing: 0,
                    compatible: vec![CellType::Boolean]
                }
            ])
        );
    }

    #[test]
    fn rejects_ragged_rows_before_guessing_types() {
        assert_eq!(
            column_type_preview(&[vec![Some("1")]], 2, &[CellType::Integer]),
            Err(0)
        );
    }

    #[test]
    fn empty_table_preserves_declared_columns() {
        assert_eq!(
            column_type_preview(&[], 1, &[CellType::Integer]),
            Ok(vec![TypeCandidates {
                populated: 0,
                missing: 0,
                compatible: vec![]
            }])
        );
    }
}
