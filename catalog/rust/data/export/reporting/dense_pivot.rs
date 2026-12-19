//! Convert a sparse count pivot into a bounded rectangular table.

use std::collections::{BTreeMap, BTreeSet};
/// Invalid dense layout.
#[derive(Debug, PartialEq, Eq)]
pub enum DensePivotError {
    /// A column is repeated.
    DuplicateColumn,
    /// Sparse input has a column omitted by the layout.
    MissingColumn,
    /// Layout exceeds its maximum cell count.
    CellLimit,
}
/// Densifies a pivot with zero counts for absent combinations.
///
/// # Errors
/// Rejects duplicate or missing columns and cells beyond the budget.
pub fn dense_pivot<'a, R: Ord, C: Ord>(
    pivot: &'a BTreeMap<R, BTreeMap<C, usize>>,
    columns: &[C],
    max_cells: usize,
) -> Result<Vec<(&'a R, Vec<usize>)>, DensePivotError> {
    let declared: BTreeSet<_> = columns.iter().collect();
    if declared.len() != columns.len() {
        return Err(DensePivotError::DuplicateColumn);
    }
    let cells = pivot
        .len()
        .checked_mul(columns.len())
        .ok_or(DensePivotError::CellLimit)?;
    if cells > max_cells {
        return Err(DensePivotError::CellLimit);
    }
    let mut dense = Vec::new();
    for (row, counts) in pivot {
        if counts.keys().any(|key| !declared.contains(key)) {
            return Err(DensePivotError::MissingColumn);
        }
        dense.push((
            row,
            columns
                .iter()
                .map(|key| counts.get(key).copied().unwrap_or(0))
                .collect(),
        ));
    }
    Ok(dense)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pivot_counts::pivot_counts;

    #[test]
    fn aligns_sparse_counts_to_explicit_order() {
        let pivot = pivot_counts(&[(1, 3), (2, 4), (1, 3)], |r| r.0, |r| r.1);
        assert_eq!(
            dense_pivot(&pivot, &[4, 3], 4),
            Ok(vec![(&1, vec![0, 2]), (&2, vec![1, 0])])
        );
    }

    #[test]
    fn rejects_missing_and_repeated_columns() {
        let pivot = BTreeMap::from([(1, BTreeMap::from([(2, 1)]))]);
        assert_eq!(
            dense_pivot(&pivot, &[1], 1),
            Err(DensePivotError::MissingColumn)
        );
        assert_eq!(
            dense_pivot(&pivot, &[2, 2], 2),
            Err(DensePivotError::DuplicateColumn)
        );
    }

    #[test]
    fn enforces_cell_limit_before_materializing() {
        let pivot = BTreeMap::from([(1, BTreeMap::from([(2, 1)]))]);
        assert_eq!(
            dense_pivot(&pivot, &[2, 3], 1),
            Err(DensePivotError::CellLimit)
        );
    }
}
