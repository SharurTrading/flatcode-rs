//! Enumerate valid four-connected neighbors of a grid cell in row-major order.

/// Enumerate valid four-connected neighbors of a grid cell in row-major order.
///
/// Rows and columns are zero-based; the input cell must exist.
#[must_use]
pub fn grid_neighborhood(
    row: usize,
    column: usize,
    rows: usize,
    columns: usize,
) -> Option<Vec<(usize, usize)>> {
    if row >= rows || column >= columns {
        return None;
    }
    let mut output = Vec::with_capacity(4);
    if let Some(above) = row.checked_sub(1) {
        output.push((above, column));
    }
    if let Some(left) = column.checked_sub(1) {
        output.push((row, left));
    }
    if let Some(right) = column.checked_add(1).filter(|&right| right < columns) {
        output.push((row, right));
    }
    if let Some(below) = row.checked_add(1).filter(|&below| below < rows) {
        output.push((below, column));
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_corner_neighborhood() {
        assert_eq!(grid_neighborhood(0, 0, 4, 4), Some(vec![(0, 1), (1, 0)]));
    }

    #[test]
    fn reports_invalid_cell() {
        assert_eq!(grid_neighborhood(1, 0, 1, 1), None);
    }
}
