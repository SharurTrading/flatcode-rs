//! Checked report margins for unsigned cells.

/// Report marginal totals.
#[derive(Debug, PartialEq, Eq)]
pub struct TableTotals {
    /// Total of every row in report order.
    pub rows: Vec<u64>,
    /// Total of every column in report order.
    pub columns: Vec<u64>,
    /// Total across all cells.
    pub grand: u64,
}
/// Invalid report shape or unrepresentable total.
#[derive(Debug, PartialEq, Eq)]
pub enum TableTotalError {
    /// Row width differs from the declared width.
    Width(usize),
    /// Row containing a cell that overflows a margin.
    Overflow(usize),
}
/// Computes consistent row, column and grand totals.
///
/// # Errors
/// Rejects ragged rows and arithmetic overflow.
pub fn table_totals(rows: &[Vec<u64>], width: usize) -> Result<TableTotals, TableTotalError> {
    let mut totals = TableTotals {
        rows: Vec::new(),
        columns: vec![0; width],
        grand: 0,
    };
    for (position, row) in rows.iter().enumerate() {
        if row.len() != width {
            return Err(TableTotalError::Width(position));
        }
        let mut row_total = 0_u64;
        for (column, &cell) in totals.columns.iter_mut().zip(row) {
            *column = column
                .checked_add(cell)
                .ok_or(TableTotalError::Overflow(position))?;
            row_total = row_total
                .checked_add(cell)
                .ok_or(TableTotalError::Overflow(position))?;
        }
        totals.grand = totals
            .grand
            .checked_add(row_total)
            .ok_or(TableTotalError::Overflow(position))?;
        totals.rows.push(row_total);
    }
    Ok(totals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_all_margins() {
        assert_eq!(
            table_totals(&[vec![1, 2], vec![3, 4]], 2),
            Ok(TableTotals {
                rows: vec![3, 7],
                columns: vec![4, 6],
                grand: 10
            })
        );
    }

    #[test]
    fn rejects_ragged_report() {
        assert_eq!(
            table_totals(&[vec![1, 2], vec![3]], 2),
            Err(TableTotalError::Width(1))
        );
    }

    #[test]
    fn overflow_across_columns_is_detected() {
        assert_eq!(
            table_totals(&[vec![u64::MAX, 0], vec![0, 1]], 2),
            Err(TableTotalError::Overflow(1))
        );
    }

    #[test]
    fn empty_report_retains_declared_width() {
        assert_eq!(
            table_totals(&[], 2),
            Ok(TableTotals {
                rows: vec![],
                columns: vec![0, 0],
                grand: 0
            })
        );
    }
}
