//! Distinguish present, missing and invalid cells across rows and columns.
//!
//! ```rust
//! use app_components::missingness_matrix::missingness_summary;
//!
//! let rows = vec![
//!     vec![
//!         app_components::missingness_matrix::CellState::Present,
//!         app_components::missingness_matrix::CellState::Missing,
//!     ],
//!     vec![
//!         app_components::missingness_matrix::CellState::Present,
//!         app_components::missingness_matrix::CellState::Invalid,
//!     ],
//! ];
//! assert!(matches!(
//!     missingness_summary(&rows, 2),
//!     Ok(summary)
//!         if summary.columns[0].present == 2
//!         && summary.columns[1].missing == 1
//!         && summary.columns[1].invalid == 1
//!         && summary.columns[1].completeness_bps == 0
//!         && summary.overall.completeness_bps == 5_000
//! ));
//! ```

use std::{error::Error, fmt};

/// Explicit three-state cell quality so missing data is never confused with
/// invalid values or silently coerced to zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellState {
    /// Cell contained a valid parsed value.
    Present,
    /// Cell was intentionally absent or blank.
    Missing,
    /// Cell was populated but failed validation or parsing.
    Invalid,
}

/// Counts and valid-coverage basis points for one row or column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoverageCounts {
    /// Valid populated cells.
    pub present: usize,
    /// Absent or blank cells.
    pub missing: usize,
    /// Populated cells failing validation.
    pub invalid: usize,
    /// `floor(present * 10_000 / total)` (`0` when `total == 0`).
    pub completeness_bps: u16,
}

impl CoverageCounts {
    fn record(&mut self, state: CellState) {
        match state {
            CellState::Present => self.present = self.present.saturating_add(1),
            CellState::Missing => self.missing = self.missing.saturating_add(1),
            CellState::Invalid => self.invalid = self.invalid.saturating_add(1),
        }
    }

    fn finalize(&mut self) {
        let total = (self.present as u128)
            .saturating_add(self.missing as u128)
            .saturating_add(self.invalid as u128);
        let Some(bps) = (self.present as u128)
            .saturating_mul(10_000)
            .checked_div(total)
        else {
            self.completeness_bps = 0;
            return;
        };
        self.completeness_bps = u16::try_from(bps).unwrap_or(10_000);
    }
}

/// Error returned when a row does not match the declared column count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixShapeError {
    /// Zero-based offending row index.
    pub row: usize,
    /// Expected number of columns.
    pub expected: usize,
    /// Observed row width.
    pub actual: usize,
}

impl fmt::Display for MatrixShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "row {} has width {}, expected {}",
            self.row, self.actual, self.expected
        )
    }
}

impl Error for MatrixShapeError {}

/// Per-row, per-column and overall completeness summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingnessSummary {
    /// Completeness per input row.
    pub rows: Vec<CoverageCounts>,
    /// Completeness per declared column.
    pub columns: Vec<CoverageCounts>,
    /// Aggregate counts across every cell in the matrix.
    pub overall: CoverageCounts,
}

/// Summarizes cell quality across a rectangular matrix of [`CellState`] values.
///
/// # Errors
/// Returns [`MatrixShapeError`] if any row width differs from `width`.
pub fn missingness_summary(
    matrix: &[Vec<CellState>],
    width: usize,
) -> Result<MissingnessSummary, MatrixShapeError> {
    let mut rows = Vec::with_capacity(matrix.len());
    let mut columns = vec![CoverageCounts::default(); width];
    let mut overall = CoverageCounts::default();

    for (row_idx, row) in matrix.iter().enumerate() {
        if row.len() != width {
            return Err(MatrixShapeError {
                row: row_idx,
                expected: width,
                actual: row.len(),
            });
        }
        let mut row_counts = CoverageCounts::default();
        for (col_idx, &state) in row.iter().enumerate() {
            row_counts.record(state);
            columns[col_idx].record(state);
            overall.record(state);
        }
        row_counts.finalize();
        rows.push(row_counts);
    }
    for col in &mut columns {
        col.finalize();
    }
    overall.finalize();

    Ok(MissingnessSummary {
        rows,
        columns,
        overall,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_present_missing_and_invalid_separately_across_rows_and_columns() {
        let matrix = vec![
            vec![CellState::Present, CellState::Missing, CellState::Present],
            vec![CellState::Present, CellState::Invalid, CellState::Missing],
            vec![CellState::Present, CellState::Present, CellState::Present],
        ];
        let summary = missingness_summary(&matrix, 3).unwrap();
        assert_eq!(summary.columns[0].completeness_bps, 10_000);
        assert_eq!(summary.columns[1].present, 1);
        assert_eq!(summary.columns[1].missing, 1);
        assert_eq!(summary.columns[1].invalid, 1);
        assert_eq!(summary.columns[1].completeness_bps, 3_333);
        assert_eq!(summary.rows[0].completeness_bps, 6_666);
        assert_eq!(summary.overall.present, 6);
        assert_eq!(summary.overall.missing, 2);
        assert_eq!(summary.overall.invalid, 1);
        assert_eq!(summary.overall.completeness_bps, 6_666);
    }

    #[test]
    fn rejects_short_or_wide_ragged_rows_and_handles_zero_width() {
        assert_eq!(
            missingness_summary(&[vec![CellState::Present]], 2),
            Err(MatrixShapeError {
                row: 0,
                expected: 2,
                actual: 1
            })
        );
        assert_eq!(
            missingness_summary(&[vec![CellState::Present, CellState::Missing]], 1),
            Err(MatrixShapeError {
                row: 0,
                expected: 1,
                actual: 2
            })
        );
        let zero_wide = missingness_summary(&[vec![]], 0).unwrap();
        assert_eq!(zero_wide.rows[0].completeness_bps, 0);
        assert_eq!(zero_wide.columns, []);
        let empty = missingness_summary(&[], 2).unwrap();
        assert_eq!(empty.rows, []);
        assert_eq!(empty.columns[0].completeness_bps, 0);
        assert_eq!(empty.overall.completeness_bps, 0);
    }
}
