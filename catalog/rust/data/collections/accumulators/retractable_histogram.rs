//! Keyed retractable histogram with exact boundary counts and quantile buckets.
//!
//! ```rust
//! use app_components::retractable_histogram::RetractableHistogram;
//!
//! let mut hist = RetractableHistogram::new(vec![10, 20, 30]).map_err(|_| "boundaries")?;
//! hist.replace("a", 5);
//! hist.replace("b", 15);
//! hist.replace("c", 35);
//! hist.replace("a", 25); // moves "a" from underflow into [20, 30)
//! let snap = hist.snapshot();
//! assert_eq!(snap.underflow, 0);
//! assert_eq!(snap.buckets, vec![1, 1]);
//! assert_eq!(snap.overflow, 1);
//! assert_eq!(
//!     hist.quantile_bucket(5_000),
//!     Ok(Some(
//!         app_components::retractable_histogram::HistogramBucket::Range(1)
//!     ))
//! );
//! Ok::<(), &str>(())
//! ```

use std::{collections::BTreeMap, error::Error, fmt};

/// Bucket classification for an observation relative to ascending split boundaries.
///
/// For boundaries `[b_0, b_1, ..., b_{m-1}]`:
/// - `Underflow` holds `value < b_0`.
/// - `Range(i)` holds `b_i <= value < b_{i+1}` for `0 <= i < m - 1`.
/// - `Overflow` holds `value >= b_{m-1}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistogramBucket {
    /// Strictly below the lowest split boundary.
    Underflow,
    /// Inside half-open interval `[boundaries[i], boundaries[i + 1])`.
    Range(usize),
    /// Greater than or equal to the highest split boundary.
    Overflow,
}

/// Exact count snapshot across underflow, middle intervals, and overflow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistogramSnapshot {
    /// Count strictly below `boundaries[0]`.
    pub underflow: usize,
    /// Counts for each half-open middle interval `[b_i, b_{i+1})`.
    pub buckets: Vec<usize>,
    /// Count greater than or equal to the highest boundary.
    pub overflow: usize,
    /// Total number of live keyed observations.
    pub total: usize,
}

/// Errors returned when constructing a histogram or querying a quantile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistogramError {
    /// At least one split boundary is required to define underflow and overflow.
    EmptyBoundaries,
    /// Split boundaries were not strictly ascending.
    NonAscendingBoundaries {
        /// Index of the out-of-order or duplicate boundary.
        index: usize,
    },
    /// Quantile basis points must be in `1..=10_000`.
    InvalidQuantile {
        /// Caller-supplied basis points value.
        quantile_bps: u16,
    },
}

impl fmt::Display for HistogramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBoundaries => write!(f, "histogram requires at least one boundary"),
            Self::NonAscendingBoundaries { index } => {
                write!(f, "boundary at index {index} is not strictly ascending")
            }
            Self::InvalidQuantile { quantile_bps } => {
                write!(f, "quantile {quantile_bps} bps must be in 1..=10000")
            }
        }
    }
}

impl Error for HistogramError {}

/// Keyed online histogram supporting exact value replacement and removal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetractableHistogram<K> {
    boundaries: Vec<i64>,
    counts: Vec<usize>,
    items: BTreeMap<K, (i64, usize)>,
    total: usize,
}

impl<K: Ord> RetractableHistogram<K> {
    /// Creates an empty histogram with strictly ascending `boundaries`.
    ///
    /// # Errors
    /// Returns [`HistogramError`] if `boundaries` is empty or contains
    /// duplicate or decreasing values.
    pub fn new(boundaries: Vec<i64>) -> Result<Self, HistogramError> {
        if boundaries.is_empty() {
            return Err(HistogramError::EmptyBoundaries);
        }
        for (idx, pair) in boundaries.windows(2).enumerate() {
            if pair[0] >= pair[1] {
                return Err(HistogramError::NonAscendingBoundaries {
                    index: idx.saturating_add(1),
                });
            }
        }
        let slot_count = boundaries.len().saturating_add(1);
        Ok(Self {
            boundaries,
            counts: vec![0; slot_count],
            items: BTreeMap::new(),
            total: 0,
        })
    }

    /// Inserts or replaces `key` with `value`, retracting any prior bucket
    /// contribution cleanly. Returns the previous value if `key` existed.
    pub fn replace(&mut self, key: K, value: i64) -> Option<i64> {
        let previous = self.remove(&key);
        let slot = self
            .boundaries
            .partition_point(|&boundary| boundary <= value);
        if let Some(count) = self.counts.get_mut(slot) {
            *count = count.saturating_add(1);
        }
        self.total = self.total.saturating_add(1);
        self.items.insert(key, (value, slot));
        previous
    }

    /// Removes `key` and retracts its bucket count.
    pub fn remove(&mut self, key: &K) -> Option<i64> {
        let (prev_value, slot) = self.items.remove(key)?;
        if let Some(count) = self.counts.get_mut(slot) {
            *count = count.saturating_sub(1);
        }
        self.total = self.total.saturating_sub(1);
        Some(prev_value)
    }

    /// Returns the total number of live keyed observations.
    #[must_use]
    pub const fn total(&self) -> usize {
        self.total
    }

    /// Returns exact counts for underflow, middle intervals, and overflow.
    #[must_use]
    pub fn snapshot(&self) -> HistogramSnapshot {
        let underflow = self.counts.first().copied().unwrap_or(0);
        let overflow = self.counts.last().copied().unwrap_or(0);
        let mid_end = self.counts.len().saturating_sub(1);
        let buckets = self.counts.get(1..mid_end).unwrap_or(&[]).to_vec();
        HistogramSnapshot {
            underflow,
            buckets,
            overflow,
            total: self.total,
        }
    }

    /// Returns the bucket containing the nearest-rank quantile at
    /// `quantile_bps` (in `1..=10_000`, e.g., `5_000` for median, `9_500` for p95).
    ///
    /// # Errors
    /// Returns [`HistogramError::InvalidQuantile`] if `quantile_bps` is `0` or
    /// exceeds `10_000`.
    pub fn quantile_bucket(
        &self,
        quantile_bps: u16,
    ) -> Result<Option<HistogramBucket>, HistogramError> {
        if quantile_bps == 0 || quantile_bps > 10_000 {
            return Err(HistogramError::InvalidQuantile { quantile_bps });
        }
        if self.total == 0 {
            return Ok(None);
        }
        let target_rank = u128::try_from(self.total)
            .unwrap_or(u128::MAX)
            .saturating_mul(u128::from(quantile_bps))
            .saturating_add(9_999)
            .checked_div(10_000)
            .unwrap_or(1);
        let mut cumulative: u128 = 0;
        let last_slot = self.counts.len().saturating_sub(1);
        for (slot, &count) in self.counts.iter().enumerate() {
            cumulative = cumulative.saturating_add(u128::try_from(count).unwrap_or(u128::MAX));
            if cumulative >= target_rank {
                let bucket = if slot == 0 {
                    HistogramBucket::Underflow
                } else if slot == last_slot {
                    HistogramBucket::Overflow
                } else {
                    HistogramBucket::Range(slot.saturating_sub(1))
                };
                return Ok(Some(bucket));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_or_non_ascending_boundaries_and_invalid_quantiles() {
        assert_eq!(
            RetractableHistogram::<u64>::new(vec![]),
            Err(HistogramError::EmptyBoundaries)
        );
        assert_eq!(
            RetractableHistogram::<u64>::new(vec![10, 10]),
            Err(HistogramError::NonAscendingBoundaries { index: 1 })
        );
        assert_eq!(
            RetractableHistogram::<u64>::new(vec![5, 20, 15]),
            Err(HistogramError::NonAscendingBoundaries { index: 2 })
        );
        let hist = RetractableHistogram::<u64>::new(vec![10]).unwrap();
        assert_eq!(
            hist.quantile_bucket(0),
            Err(HistogramError::InvalidQuantile { quantile_bps: 0 })
        );
        assert_eq!(
            hist.quantile_bucket(10_001),
            Err(HistogramError::InvalidQuantile {
                quantile_bps: 10_001
            })
        );
        assert_eq!(hist.quantile_bucket(5_000), Ok(None));
    }

    #[test]
    fn tracks_boundary_edges_retractions_and_quantiles_precisely() {
        let mut hist = RetractableHistogram::new(vec![0, 10, 20]).unwrap();
        assert_eq!(hist.remove(&1), None);
        assert_eq!(hist.replace(1, -1), None);
        assert_eq!(hist.replace(2, 0), None);
        assert_eq!(hist.replace(3, 10), None);
        assert_eq!(hist.replace(4, 20), None);
        let snap = hist.snapshot();
        assert_eq!(snap.underflow, 1);
        assert_eq!(snap.buckets, vec![1, 1]);
        assert_eq!(snap.overflow, 1);
        assert_eq!(snap.total, 4);
        assert_eq!(
            hist.quantile_bucket(5_000),
            Ok(Some(HistogramBucket::Range(0)))
        );
        assert_eq!(
            hist.quantile_bucket(7_500),
            Ok(Some(HistogramBucket::Range(1)))
        );
        assert_eq!(hist.replace(1, 25), Some(-1));
        assert_eq!(hist.remove(&2), Some(0));
        assert_eq!(hist.snapshot().underflow, 0);
        assert_eq!(hist.snapshot().buckets, vec![0, 1]);
        assert_eq!(hist.snapshot().overflow, 2);
        assert_eq!(
            hist.quantile_bucket(5_000),
            Ok(Some(HistogramBucket::Overflow))
        );
    }

    #[test]
    fn supports_single_boundary_with_no_middle_buckets() {
        let mut hist = RetractableHistogram::new(vec![100]).unwrap();
        hist.replace("low", 99);
        hist.replace("edge", 100);
        let snap = hist.snapshot();
        assert_eq!(snap.underflow, 1);
        assert_eq!(snap.buckets, []);
        assert_eq!(snap.overflow, 1);
        assert_eq!(
            hist.quantile_bucket(5_000),
            Ok(Some(HistogramBucket::Underflow))
        );
        assert_eq!(
            hist.quantile_bucket(10_000),
            Ok(Some(HistogramBucket::Overflow))
        );
    }
}
