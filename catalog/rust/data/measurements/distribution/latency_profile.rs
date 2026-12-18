//! Latency distribution summary.

use crate::{bucket_counts::bucket_counts, percentile_ranks::percentile_ranks};
/// Measured microseconds for one nonempty sample set.
#[derive(Debug, PartialEq, Eq)]
pub struct LatencyProfile {
    /// Number of observations.
    pub count: usize,
    /// Smallest observation.
    pub min_us: u64,
    /// Nearest-rank median.
    pub median_us: u64,
    /// 95th percentile.
    pub p95_us: u64,
    /// 99th percentile.
    pub p99_us: u64,
    /// Largest observation.
    pub max_us: u64,
    /// Inclusive buckets followed by overflow.
    pub bins: Vec<usize>,
}
/// Returns none for empty samples or invalid limits.
#[must_use]
pub fn latency_profile(samples_us: &[u64], limits_us: &[u64]) -> Option<LatencyProfile> {
    let bins = bucket_counts(samples_us, limits_us)?;
    let [median_us, p95_us, p99_us] = percentile_ranks(samples_us, &[50, 95, 99])?
        .try_into()
        .ok()?;
    Some(LatencyProfile {
        count: samples_us.len(),
        min_us: *samples_us.iter().min()?,
        median_us,
        p95_us,
        p99_us,
        max_us: *samples_us.iter().max()?,
        bins,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contract() {
        let samples: Vec<_> = (1..=100).rev().collect();
        let profile = latency_profile(&samples, &[10, 99]).expect("distribution");
        assert_eq!(
            (profile.median_us, profile.p95_us, profile.p99_us),
            (50, 95, 99)
        );
        assert_eq!(profile.bins, vec![10, 89, 1]);
        assert_eq!(latency_profile(&[], &[]), None);
        assert_eq!(latency_profile(&samples, &[7, 7]), None);
    }
}
