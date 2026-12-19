//! Reusable projection of exact-width table rows.

use std::collections::BTreeSet;
/// A malformed projection or row.
#[derive(Debug, PartialEq, Eq)]
pub enum ProjectionError {
    /// Selected column is out of range or repeated.
    Column(usize),
    /// Observed row width differs from declared source width.
    Width(usize),
}
/// Checked selection of unique columns.
#[derive(Debug)]
pub struct ColumnProjection {
    width: usize,
    columns: Vec<usize>,
}
impl ColumnProjection {
    /// Constructs a projection in the order of selected source columns.
    ///
    /// # Errors
    /// Rejects out-of-range or duplicate columns.
    pub fn new(width: usize, columns: Vec<usize>) -> Result<Self, ProjectionError> {
        let mut seen = BTreeSet::new();
        for &column in &columns {
            if column >= width || !seen.insert(column) {
                return Err(ProjectionError::Column(column));
            }
        }
        Ok(Self { width, columns })
    }
    /// Projects a row in the configured order.
    ///
    /// # Errors
    /// Rejects a row whose width differs from the declared width.
    pub fn project<'a, T>(&self, row: &'a [T]) -> Result<Vec<&'a T>, ProjectionError> {
        if row.len() != self.width {
            return Err(ProjectionError::Width(row.len()));
        }
        self.columns
            .iter()
            .map(|&column| row.get(column).ok_or(ProjectionError::Column(column)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_selection_order() {
        let plan = ColumnProjection::new(3, vec![2, 0]).expect("valid selection");
        assert_eq!(plan.project(&[1, 2, 3]), Ok(vec![&3, &1]));
    }

    #[test]
    fn rejects_duplicate_and_out_of_range_selection() {
        assert!(matches!(
            ColumnProjection::new(2, vec![1, 1]),
            Err(ProjectionError::Column(1))
        ));
        assert!(matches!(
            ColumnProjection::new(2, vec![2]),
            Err(ProjectionError::Column(2))
        ));
    }

    #[test]
    fn validates_width_even_with_empty_selection() {
        let plan = ColumnProjection::new(2, vec![]).expect("valid empty selection");
        assert_eq!(plan.project(&[1]), Err(ProjectionError::Width(1)));
        assert_eq!(plan.project(&[1, 2]), Ok(vec![]));
    }
}
