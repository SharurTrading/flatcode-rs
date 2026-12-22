//! Fixed-bucket latency histogram with bucket-bound percentiles.

use std::fmt;

/// Why histogram bucket bounds were rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistogramConfigError {
    /// No bucket bounds were supplied.
    Empty,
    /// Bounds must strictly increase.
    NotStrictlyIncreasing,
}

impl fmt::Display for HistogramConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Empty => "latency histogram needs at least one bucket bound",
            Self::NotStrictlyIncreasing => "latency histogram bounds must strictly increase",
        })
    }
}

impl std::error::Error for HistogramConfigError {}

/// Counts observations into buckets delimited by upper bounds.
///
/// With bounds `b0 < b1 < ... < bn` the buckets are `(-inf, b0]`,
/// `(b0, b1]`, ..., `(bn, +inf)`, so there are `bounds.len() + 1` buckets.
/// The running sum is a saturating `u64`, so [`Self::mean_floor`] can
/// understate the true mean once the sum saturates; counts never saturate
/// before the sum in any realistic run because each observation also adds
/// to the count.
#[derive(Debug, Clone)]
pub struct LatencyHistogram {
    bounds: Vec<u64>,
    buckets: Vec<u64>,
    count: u64,
    sum: u64,
}

impl LatencyHistogram {
    /// Creates a histogram from strictly increasing bucket upper bounds.
    ///
    /// # Errors
    /// Returns [`HistogramConfigError::Empty`] for no bounds and
    /// [`HistogramConfigError::NotStrictlyIncreasing`] when any bound is
    /// not greater than its predecessor.
    pub fn new(bucket_bounds: Vec<u64>) -> Result<Self, HistogramConfigError> {
        if bucket_bounds.is_empty() {
            return Err(HistogramConfigError::Empty);
        }
        if bucket_bounds
            .windows(2)
            .any(|pair| pair.first() >= pair.get(1))
        {
            return Err(HistogramConfigError::NotStrictlyIncreasing);
        }
        let buckets = vec![0; bucket_bounds.len().saturating_add(1)];
        Ok(Self {
            bounds: bucket_bounds,
            buckets,
            count: 0,
            sum: 0,
        })
    }

    /// Records one observation. Counts and the sum saturate.
    pub fn record(&mut self, value: u64) {
        let index = self.bounds.partition_point(|bound| *bound < value);
        if let Some(bucket) = self.buckets.get_mut(index) {
            *bucket = bucket.saturating_add(1);
        }
        self.count = self.count.saturating_add(1);
        self.sum = self.sum.saturating_add(value);
    }

    /// Returns the number of recorded observations.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.count
    }

    /// Returns the saturating sum of recorded observations.
    #[must_use]
    pub fn sum(&self) -> u64 {
        self.sum
    }

    /// Returns per-bucket counts in bound order, overflow bucket last.
    #[must_use]
    pub fn bucket_counts(&self) -> &[u64] {
        &self.buckets
    }

    /// Returns the bucket bounds as configured.
    #[must_use]
    pub fn bucket_bounds(&self) -> &[u64] {
        &self.bounds
    }

    /// Returns the smallest bucket bound reaching a percentile.
    ///
    /// `p_bp` is the percentile in basis points (`5000` is the median,
    /// `10000` is the maximum). The result is the upper bound of the
    /// first bucket whose cumulative count reaches
    /// `ceil(p_bp * count / 10000)`, or `u64::MAX` when that bucket is
    /// the overflow bucket. Returns `None` when nothing was recorded,
    /// `p_bp` is zero, or `p_bp` exceeds `10000`.
    #[must_use]
    pub fn percentile_bound(&self, p_bp: u32) -> Option<u64> {
        if self.count == 0 || p_bp == 0 || p_bp > 10_000 {
            return None;
        }
        let needed = u128::from(p_bp)
            .saturating_mul(u128::from(self.count))
            .div_ceil(10_000);
        let mut cumulative: u128 = 0;
        for (index, bucket) in self.buckets.iter().enumerate() {
            cumulative = cumulative.saturating_add(u128::from(*bucket));
            if cumulative >= needed {
                return Some(self.bounds.get(index).copied().unwrap_or(u64::MAX));
            }
        }
        Some(u64::MAX)
    }

    /// Returns `sum / count` rounded down, or `None` when empty.
    ///
    /// The sum saturates, so the mean can understate after saturation.
    #[must_use]
    pub fn mean_floor(&self) -> Option<u64> {
        self.sum.checked_div(self.count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_bounds_are_rejected() {
        assert_eq!(
            LatencyHistogram::new(Vec::new()).expect_err("empty bounds"),
            HistogramConfigError::Empty
        );
    }

    #[test]
    fn non_increasing_bounds_are_rejected() {
        assert_eq!(
            LatencyHistogram::new(vec![10, 10]).expect_err("equal bounds"),
            HistogramConfigError::NotStrictlyIncreasing
        );
        assert_eq!(
            LatencyHistogram::new(vec![20, 10]).expect_err("falling bounds"),
            HistogramConfigError::NotStrictlyIncreasing
        );
        assert!(HistogramConfigError::Empty.to_string().contains("bound"));
    }

    #[test]
    fn observations_land_in_upper_inclusive_buckets() {
        let mut histogram = histogram();
        for value in [0, 10, 11, 50, 51, 1_000] {
            histogram.record(value);
        }
        assert_eq!(histogram.bucket_counts(), &[2, 2, 2]);
        assert_eq!(histogram.count(), 6);
        assert_eq!(histogram.sum(), 1_122);
    }

    #[test]
    fn empty_histogram_has_no_percentile_or_mean() {
        let histogram = histogram();
        assert_eq!(histogram.percentile_bound(5_000), None);
        assert_eq!(histogram.mean_floor(), None);
        assert_eq!(histogram.count(), 0);
    }

    #[test]
    fn percentile_rejects_out_of_range_basis_points() {
        let mut histogram = histogram();
        histogram.record(1);
        assert_eq!(histogram.percentile_bound(0), None);
        assert_eq!(histogram.percentile_bound(10_001), None);
    }

    #[test]
    fn percentile_returns_first_bound_reaching_the_rank() {
        let mut histogram = histogram();
        // Buckets: (-inf,10]=2, (10,50]=2, overflow=1; count=5.
        for value in [1, 10, 20, 50, 999] {
            histogram.record(value);
        }
        assert_eq!(histogram.percentile_bound(1), Some(10));
        assert_eq!(histogram.percentile_bound(4_000), Some(10));
        assert_eq!(histogram.percentile_bound(5_000), Some(50));
        assert_eq!(histogram.percentile_bound(8_000), Some(50));
        assert_eq!(histogram.percentile_bound(10_000), Some(u64::MAX));
    }

    #[test]
    fn mean_floor_rounds_down() {
        let mut histogram = histogram();
        for value in [1, 2] {
            histogram.record(value);
        }
        assert_eq!(histogram.mean_floor(), Some(1));
        assert_eq!(histogram.bucket_bounds(), &[10, 50]);
    }

    fn histogram() -> LatencyHistogram {
        LatencyHistogram::new(vec![10, 50]).expect("valid bounds")
    }
}
