//! Resample a series onto a bounded regular grid.

use crate::linear_samples::{InterpolationError, linear_samples};
use crate::regular_ticks::{GridError, regular_ticks};
use std::num::NonZeroU64;
/// Grid or source validation failure.
#[derive(Debug, PartialEq, Eq)]
pub enum ResampleError {
    /// Invalid requested grid.
    Grid(GridError),
    /// Invalid source observations.
    Source(InterpolationError),
}
/// Produces timestamped interpolants with explicit absent readings.
///
/// # Errors
/// Reports invalid grid or source data.
pub fn resampled_series(
    samples: &[(u64, u64)],
    start: u64,
    end: u64,
    step: NonZeroU64,
    limit: usize,
    max_gap: u64,
) -> Result<Vec<(u64, Option<u64>)>, ResampleError> {
    let ticks = regular_ticks(start, end, step, limit).map_err(ResampleError::Grid)?;
    let values = linear_samples(samples, &ticks, max_gap).map_err(ResampleError::Source)?;
    Ok(ticks.into_iter().zip(values).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_exact_interpolated_and_missing() {
        assert_eq!(
            resampled_series(&[(1, 2), (3, 6), (7, 8)], 0, 7, NonZeroU64::MIN, 8, 2),
            Ok(vec![
                (0, None),
                (1, Some(2)),
                (2, Some(4)),
                (3, Some(6)),
                (4, None),
                (5, None),
                (6, None),
                (7, Some(8))
            ])
        );
    }

    #[test]
    fn rejects_grid_over_budget() {
        assert_eq!(
            resampled_series(&[], 0, 4, NonZeroU64::MIN, 4, 2),
            Err(ResampleError::Grid(GridError::Limit))
        );
    }

    #[test]
    fn rejects_unordered_source() {
        assert_eq!(
            resampled_series(&[(2, 1), (1, 2)], 0, 0, NonZeroU64::MIN, 1, 2),
            Err(ResampleError::Source(InterpolationError::Order))
        );
    }
}
