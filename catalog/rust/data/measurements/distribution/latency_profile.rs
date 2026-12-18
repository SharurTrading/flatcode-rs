//! Latency distribution summary.

use crate::{bucket_counts::bucket_counts, percentile_ranks::percentile_ranks};
/// Latency statistics in the same unit as the samples and bucket limits.
#[derive(Debug, PartialEq, Eq)]
pub struct LatencyProfile {
    /// Number of observations.
    pub count: usize,
    /// Smallest observation.
    pub min_ticks: u64,
    /// Nearest-rank median.
    pub median_ticks: u64,
    /// 95th percentile.
    pub p95_ticks: u64,
    /// 99th percentile.
    pub p99_ticks: u64,
    /// Largest observation.
    pub max_ticks: u64,
    /// Inclusive buckets followed by overflow.
    pub bins: Vec<usize>,
}
/// Returns none for empty samples or invalid limits.
#[must_use]
pub fn latency_profile(latencies: &[u64], latency_limits: &[u64]) -> Option<LatencyProfile> {
    let bins = bucket_counts(latencies, latency_limits)?;
    let [median_ticks, p95_ticks, p99_ticks] = percentile_ranks(latencies, &[50, 95, 99])?
        .try_into()
        .ok()?;
    Some(LatencyProfile {
        count: latencies.len(),
        min_ticks: *latencies.iter().min()?,
        median_ticks,
        p95_ticks,
        p99_ticks,
        max_ticks: *latencies.iter().max()?,
        bins,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn computes_percentiles_and_bucket_counts_for_unsorted_samples() {
        let samples: Vec<_> = (1..=100).rev().collect();
        let profile = latency_profile(&samples, &[10, 99])
            .expect("nonempty samples and increasing bucket limits");
        assert_eq!(
            (profile.median_ticks, profile.p95_ticks, profile.p99_ticks),
            (50, 95, 99)
        );
        assert_eq!(profile.bins, vec![10, 89, 1]);
    }

    #[test]
    fn rejects_empty_samples_or_duplicate_bucket_bounds() {
        let samples: Vec<_> = (1..=100).rev().collect();
        assert_eq!(latency_profile(&[], &[]), None);
        assert_eq!(latency_profile(&samples, &[7, 7]), None);
    }
}
