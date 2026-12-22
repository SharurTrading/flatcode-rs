//! Histogram bucketing of ordered `i64` values across validated split boundaries.
//!
//! ```rust
//! use app_components::facet_range_buckets::facet_range_buckets;
//! use app_components::facet_range_buckets::RangeBucket;
//!
//! let counts =
//!     facet_range_buckets([-5, 0, 9, 10, 24, 25, 100], &[0, 10, 25]).map_err(|_| "bounds")?;
//! assert_eq!(counts.underflow, 1);
//! assert_eq!(
//!     counts.buckets,
//!     vec![
//!         RangeBucket {
//!             lower: 0,
//!             upper: 10,
//!             count: 2,
//!         },
//!         RangeBucket {
//!             lower: 10,
//!             upper: 25,
//!             count: 2,
//!         },
//!     ]
//! );
//! assert_eq!(counts.overflow, 2);
//! assert_eq!(counts.total, 7);
//! Ok::<(), &str>(())
//! ```

use std::{error::Error, fmt};

/// Validation failure returned by [`facet_range_buckets`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeBucketError {
    /// At least one split boundary is required.
    EmptyBoundaries,
    /// Boundaries were not strictly ascending (`current <= previous`).
    UnsortedBoundaries {
        /// Index of the offending boundary.
        index: usize,
        /// Immediately preceding boundary value.
        previous: i64,
        /// Offending boundary value.
        current: i64,
    },
}

impl fmt::Display for RangeBucketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBoundaries => write!(f, "at least one split boundary is required"),
            Self::UnsortedBoundaries {
                index,
                previous,
                current,
            } => write!(
                f,
                "boundary at index {index} ({current}) must exceed previous boundary ({previous})"
            ),
        }
    }
}

impl Error for RangeBucketError {}

/// One half-open `[lower, upper)` bucket and its matched value count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RangeBucket {
    /// Inclusive lower boundary.
    pub lower: i64,
    /// Exclusive upper boundary.
    pub upper: i64,
    /// Number of values in `[lower, upper)`.
    pub count: usize,
}

/// Complete histogram counts across `underflow`, half-open bins, and `overflow`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeBucketCounts {
    /// Count of values strictly below `boundaries[0]`.
    pub underflow: usize,
    /// Half-open `[boundaries[i], boundaries[i + 1])` buckets in ascending order.
    pub buckets: Vec<RangeBucket>,
    /// Count of values greater than or equal to the final boundary.
    pub overflow: usize,
    /// Exact total number of processed values.
    pub total: usize,
}

/// Buckets ordered `i64` values across strictly ascending split `boundaries`.
///
/// # Errors
/// Returns [`RangeBucketError::EmptyBoundaries`] if `boundaries` is empty or
/// [`RangeBucketError::UnsortedBoundaries`] if any boundary is not strictly
/// greater than the previous one.
pub fn facet_range_buckets(
    values: impl IntoIterator<Item = i64>,
    boundaries: &[i64],
) -> Result<RangeBucketCounts, RangeBucketError> {
    if boundaries.is_empty() {
        return Err(RangeBucketError::EmptyBoundaries);
    }
    for (idx, pair) in boundaries.windows(2).enumerate() {
        if pair[1] <= pair[0] {
            return Err(RangeBucketError::UnsortedBoundaries {
                index: idx.saturating_add(1),
                previous: pair[0],
                current: pair[1],
            });
        }
    }

    let mut buckets: Vec<RangeBucket> = boundaries
        .windows(2)
        .map(|pair| RangeBucket {
            lower: pair[0],
            upper: pair[1],
            count: 0,
        })
        .collect();
    let mut underflow: usize = 0;
    let mut overflow: usize = 0;
    let mut total: usize = 0;

    for value in values {
        total = total.saturating_add(1);
        let pos = boundaries.partition_point(|&boundary| boundary <= value);
        if pos == 0 {
            underflow = underflow.saturating_add(1);
        } else if pos == boundaries.len() {
            overflow = overflow.saturating_add(1);
        } else {
            let bucket_idx = pos.saturating_sub(1);
            buckets[bucket_idx].count = buckets[bucket_idx].count.saturating_add(1);
        }
    }

    Ok(RangeBucketCounts {
        underflow,
        buckets,
        overflow,
        total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_duplicate_and_descending_boundaries() {
        assert_eq!(
            facet_range_buckets([1, 2], &[]),
            Err(RangeBucketError::EmptyBoundaries)
        );
        assert_eq!(
            facet_range_buckets([1], &[5, 5]),
            Err(RangeBucketError::UnsortedBoundaries {
                index: 1,
                previous: 5,
                current: 5
            })
        );
        assert_eq!(
            facet_range_buckets([1], &[1, 10, 8]),
            Err(RangeBucketError::UnsortedBoundaries {
                index: 2,
                previous: 10,
                current: 8
            })
        );
    }

    #[test]
    fn supports_single_boundary_empty_values_and_extreme_i64_endpoints() {
        let single = facet_range_buckets([i64::MIN, -1, 0, i64::MAX], &[0]).unwrap();
        assert_eq!(single.underflow, 2);
        assert_eq!(single.buckets, []);
        assert_eq!(single.overflow, 2);
        assert_eq!(single.total, 4);

        let extremes = facet_range_buckets([i64::MIN, 0, i64::MAX], &[i64::MIN, i64::MAX]).unwrap();
        assert_eq!(extremes.underflow, 0);
        assert_eq!(
            extremes.buckets,
            vec![RangeBucket {
                lower: i64::MIN,
                upper: i64::MAX,
                count: 2
            }]
        );
        assert_eq!(extremes.overflow, 1);
        assert_eq!(extremes.total, 3);

        let empty = facet_range_buckets([], &[10, 20]).unwrap();
        assert_eq!(empty.underflow, 0);
        assert_eq!(empty.overflow, 0);
        assert_eq!(empty.total, 0);
        assert_eq!(empty.buckets[0].count, 0);
    }

    #[test]
    fn preserves_half_open_boundaries_and_exact_totals() {
        let result =
            facet_range_buckets([-100, -10, -1, 0, 9, 10, 19, 20, 999], &[-10, 0, 10, 20]).unwrap();
        assert_eq!(result.underflow, 1);
        assert_eq!(
            result.buckets.iter().map(|b| b.count).collect::<Vec<_>>(),
            vec![2, 2, 2]
        );
        assert_eq!(result.overflow, 2);
        let sum = result
            .underflow
            .saturating_add(result.overflow)
            .saturating_add(result.buckets.iter().map(|b| b.count).sum());
        assert_eq!(sum, result.total);
        assert_eq!(result.total, 9);
    }
}
