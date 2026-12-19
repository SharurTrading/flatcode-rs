//! Quantile bucket of combined compatible histograms.

use crate::histogram_quantile_bin::{QuantileBin, QuantileError, histogram_quantile_bin};
use crate::merge_histograms::{HistogramMergeError, merge_histograms};
/// Invalid counts or quantile request.
#[derive(Debug, PartialEq, Eq)]
pub enum MergedQuantileError {
    /// Histogram merge failed.
    Merge(HistogramMergeError),
    /// Quantile selection failed.
    Quantile(QuantileError),
}
/// Locates the combined quantile from two compatible count sets.
///
/// # Errors
/// Propagates incompatible or overflowing bins and invalid rank.
pub fn merged_histogram_quantile(
    bounds: &[u64],
    left: &[u64],
    right: &[u64],
    basis_points: u16,
) -> Result<Option<QuantileBin>, MergedQuantileError> {
    let combined =
        merge_histograms(bounds, left, bounds, right).map_err(MergedQuantileError::Merge)?;
    histogram_quantile_bin(bounds, &combined, basis_points).map_err(MergedQuantileError::Quantile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_combined_count_distribution() {
        assert_eq!(
            merged_histogram_quantile(&[5, 10], &[1, 0, 0], &[0, 0, 3], 5000),
            Ok(Some(QuantileBin::Overflow))
        );
    }

    #[test]
    fn empty_combined_distribution_is_absent() {
        assert_eq!(merged_histogram_quantile(&[], &[0], &[0], 1), Ok(None));
    }

    #[test]
    fn refuses_overflow_even_when_rank_invalid() {
        assert_eq!(
            merged_histogram_quantile(&[], &[u64::MAX], &[1], 0),
            Err(MergedQuantileError::Merge(HistogramMergeError::Overflow(0)))
        );
    }
}
