//! Signed `i128` 2D pivot matrix with checked cell sums, margins, and grand total.
//!
//! ```rust
//! use app_components::rollup_pivot_table::rollup_pivot_table;
//!
//! let records = [("east", "q1", 10_i128), ("east", "q2", -3), ("west", "q1", 5)];
//! let table = rollup_pivot_table(&records, |r| r.0, |r| r.1, |r| r.2);
//! assert!(matches!(
//!     table,
//!     Ok(matrix)
//!         if matrix.row_labels == ["east", "west"]
//!             && matrix.column_labels == ["q1", "q2"]
//!             && matrix.row_totals == [7, 5]
//!             && matrix.column_totals == [15, -3]
//!             && matrix.grand_total == 12
//! ));
//! ```

use std::collections::{BTreeMap, BTreeSet};

/// Dense signed pivot matrix ordered by ascending row and column labels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RollupPivotTable<R, C> {
    /// Distinct row labels in ascending order.
    pub row_labels: Vec<R>,
    /// Distinct column labels in ascending order.
    pub column_labels: Vec<C>,
    /// Rectangular matrix indexed `[row][column]`, with `0` for absent combinations.
    pub cells: Vec<Vec<i128>>,
    /// Sum of each row in `row_labels` order.
    pub row_totals: Vec<i128>,
    /// Sum of each column in `column_labels` order.
    pub column_totals: Vec<i128>,
    /// Sum of all row totals.
    pub grand_total: i128,
}

/// Error returned when accumulating a cell or margin overflows `i128`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollupPivotError {
    /// A cell sum, row total, column total, or grand total overflowed `i128`.
    Overflow,
}

/// Aggregates signed `i128` observations into an ordered 2D pivot matrix with checked margins.
///
/// # Errors
/// Returns [`RollupPivotError::Overflow`] if any cell sum, row total, column total,
/// or the grand total overflows `i128`.
pub fn rollup_pivot_table<T, R: Ord + Clone, C: Ord + Clone>(
    rows: &[T],
    mut row_key: impl FnMut(&T) -> R,
    mut column_key: impl FnMut(&T) -> C,
    mut value: impl FnMut(&T) -> i128,
) -> Result<RollupPivotTable<R, C>, RollupPivotError> {
    let mut sparse: BTreeMap<R, BTreeMap<C, i128>> = BTreeMap::new();
    let mut columns: BTreeSet<C> = BTreeSet::new();

    for record in rows {
        let r = row_key(record);
        let c = column_key(record);
        let v = value(record);
        columns.insert(c.clone());
        let entry = sparse.entry(r).or_default().entry(c).or_insert(0);
        *entry = entry.checked_add(v).ok_or(RollupPivotError::Overflow)?;
    }

    let column_labels: Vec<C> = columns.into_iter().collect();
    let mut row_labels = Vec::with_capacity(sparse.len());
    let mut cells = Vec::with_capacity(sparse.len());
    let mut row_totals = Vec::with_capacity(sparse.len());
    let mut column_totals = vec![0_i128; column_labels.len()];
    let mut grand_total = 0_i128;

    for (label, row_map) in sparse {
        let mut matrix_row = Vec::with_capacity(column_labels.len());
        let mut row_sum = 0_i128;
        for (col_idx, col_label) in column_labels.iter().enumerate() {
            let cell = row_map.get(col_label).copied().unwrap_or(0);
            row_sum = row_sum
                .checked_add(cell)
                .ok_or(RollupPivotError::Overflow)?;
            column_totals[col_idx] = column_totals[col_idx]
                .checked_add(cell)
                .ok_or(RollupPivotError::Overflow)?;
            matrix_row.push(cell);
        }
        grand_total = grand_total
            .checked_add(row_sum)
            .ok_or(RollupPivotError::Overflow)?;
        row_labels.push(label);
        cells.push(matrix_row);
        row_totals.push(row_sum);
    }

    Ok(RollupPivotTable {
        row_labels,
        column_labels,
        cells,
        row_totals,
        column_totals,
        grand_total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_ordered_signed_cells_and_margins() {
        let data = [
            ("b", "x", 10_i128),
            ("a", "y", -4),
            ("b", "x", -2),
            ("a", "x", 4),
            ("c", "y", 0),
        ];
        let table = rollup_pivot_table(&data, |r| r.0, |r| r.1, |r| r.2).expect("no overflow");
        assert_eq!(table.row_labels, ["a", "b", "c"]);
        assert_eq!(table.column_labels, ["x", "y"]);
        assert_eq!(table.cells, [vec![4, -4], vec![8, 0], vec![0, 0]]);
        assert_eq!(table.row_totals, [0, 8, 0]);
        assert_eq!(table.column_totals, [12, -4]);
        assert_eq!(table.grand_total, 8);
    }

    #[test]
    fn empty_input_produces_empty_zero_total_table() {
        let empty: [(&str, &str, i128); 0] = [];
        let table = rollup_pivot_table(&empty, |r| r.0, |r| r.1, |r| r.2).expect("empty succeeds");
        assert_eq!(table.row_labels, [] as [&str; 0]);
        assert_eq!(table.column_labels, [] as [&str; 0]);
        assert_eq!(table.cells, [] as [Vec<i128>; 0]);
        assert_eq!(table.row_totals, [] as [i128; 0]);
        assert_eq!(table.column_totals, [] as [i128; 0]);
        assert_eq!(table.grand_total, 0);
    }

    #[test]
    fn rejects_overflow_in_cell_and_margins() {
        let cell_overflow = [("a", "x", i128::MAX), ("a", "x", 1)];
        assert_eq!(
            rollup_pivot_table(&cell_overflow, |r| r.0, |r| r.1, |r| r.2),
            Err(RollupPivotError::Overflow)
        );
        let row_overflow = [("a", "x", i128::MIN), ("a", "y", -1)];
        assert_eq!(
            rollup_pivot_table(&row_overflow, |r| r.0, |r| r.1, |r| r.2),
            Err(RollupPivotError::Overflow)
        );
        let col_overflow = [("a", "x", i128::MAX), ("b", "x", 1)];
        assert_eq!(
            rollup_pivot_table(&col_overflow, |r| r.0, |r| r.1, |r| r.2),
            Err(RollupPivotError::Overflow)
        );
    }
}
