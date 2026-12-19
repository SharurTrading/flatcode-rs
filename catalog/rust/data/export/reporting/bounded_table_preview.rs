//! Shape-checked table preview with truncation counts.

/// Borrowed preview of a table.
#[derive(Debug, PartialEq, Eq)]
pub struct TablePreview<'a, T> {
    /// Visible rows.
    pub rows: &'a [Vec<T>],
    /// Number of source rows outside the preview.
    pub omitted: usize,
}
/// Retains a prefix under both configured budgets.
///
/// # Errors
/// Returns the first malformed row position, including outside the preview.
pub fn bounded_table_preview<T>(
    rows: &[Vec<T>],
    width: usize,
    row_limit: usize,
    cell_limit: usize,
) -> Result<TablePreview<'_, T>, usize> {
    if let Some(position) = rows.iter().position(|row| row.len() != width) {
        return Err(position);
    }
    let cells_allow = cell_limit.checked_div(width).unwrap_or(row_limit);
    let take = rows.len().min(row_limit).min(cells_allow);
    let (preview, rest) = rows.split_at(take);
    Ok(TablePreview {
        rows: preview,
        omitted: rest.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_tighter_budget() {
        let rows = [vec![1, 2], vec![3, 4], vec![5, 6]];
        assert_eq!(
            bounded_table_preview(&rows, 2, 3, 5),
            Ok(TablePreview {
                rows: &rows[..2],
                omitted: 1
            })
        );
    }

    #[test]
    fn validates_rows_beyond_preview() {
        assert_eq!(
            bounded_table_preview(&[vec![1, 2], vec![3]], 2, 1, 2),
            Err(1)
        );
    }

    #[test]
    fn zero_width_rows_obey_row_limit() {
        let rows = [Vec::<u8>::new(), vec![]];
        assert_eq!(
            bounded_table_preview(&rows, 0, 1, 0),
            Ok(TablePreview {
                rows: &rows[..1],
                omitted: 1
            })
        );
    }
}
