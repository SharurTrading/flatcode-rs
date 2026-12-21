//! Validate a requested column projection once and reuse it across exact-width borrowed rows.

/// Invalid projection column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidColumn {
    /// Position within requested projection.
    pub output: usize,
    /// Column index outside configured width.
    pub column: usize,
}

/// Input row width mismatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowWidth {
    /// Configured source column count.
    pub expected: usize,
    /// Actual supplied row width.
    pub actual: usize,
}

/// Borrowed, schema-validated output column order.
pub struct ValidatedColumnProjection<'a> {
    width: usize,
    indexes: &'a [usize],
}

impl<'a> ValidatedColumnProjection<'a> {
    /// Check every requested source column against the configured row width.
    ///
    /// # Errors
    /// Reports the first invalid output position and source column.
    pub fn new(width: usize, indexes: &'a [usize]) -> Result<Self, InvalidColumn> {
        if let Some((output, &column)) = indexes
            .iter()
            .enumerate()
            .find(|(_, column)| **column >= width)
        {
            return Err(InvalidColumn { output, column });
        }
        Ok(Self { width, indexes })
    }

    /// Borrow selected source cells from a row of exactly the configured width.
    ///
    /// # Errors
    /// Reports a row shape mismatch without exposing an incomplete projection.
    pub fn project<'s, 'b, T>(
        &'s self,
        row: &'b [T],
    ) -> Result<impl Iterator<Item = &'b T> + 's, RowWidth>
    where
        'b: 's,
    {
        if row.len() != self.width {
            return Err(RowWidth {
                expected: self.width,
                actual: row.len(),
            });
        }
        Ok(self.indexes.iter().map(move |&index| &row[index]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_projection_and_retains_duplicate_requested_columns() {
        let indexes = [2, 0, 2];
        let projection = ValidatedColumnProjection::new(3, &indexes).expect("valid");
        let first = [1, 2, 3];
        let second = [4, 5, 6];
        assert_eq!(
            projection
                .project(&first)
                .expect("width")
                .copied()
                .collect::<Vec<_>>(),
            [3, 1, 3]
        );
        assert_eq!(
            projection
                .project(&second)
                .expect("width")
                .copied()
                .collect::<Vec<_>>(),
            [6, 4, 6]
        );
    }

    #[test]
    fn distinguishes_invalid_schema_projection_from_row_width_mismatch() {
        assert_eq!(
            ValidatedColumnProjection::new(2, &[0, 2]).err(),
            Some(InvalidColumn {
                output: 1,
                column: 2
            })
        );
        let indexes = [0];
        let projection = ValidatedColumnProjection::new(2, &indexes).expect("valid");
        assert_eq!(
            projection.project(&[1]).err(),
            Some(RowWidth {
                expected: 2,
                actual: 1
            })
        );
    }
}
