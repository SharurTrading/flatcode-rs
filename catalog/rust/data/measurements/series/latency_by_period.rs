//! Latency percentiles by time period.

use crate::{
    latency_profile::{LatencyProfile, latency_profile},
    time_buckets::time_buckets,
};
use std::{collections::BTreeMap, num::NonZeroU64};
/// Returns nonempty time buckets or none for invalid thresholds or pre-origin observations.
#[must_use]
pub fn latency_by_period(
    samples: &[(u64, u64)],
    origin_tick: u64,
    width_ticks: NonZeroU64,
    latency_limits: &[u64],
) -> Option<BTreeMap<u64, LatencyProfile>> {
    if !latency_limits.is_sorted_by(|a, b| a < b) {
        return None;
    }
    time_buckets(samples, origin_tick, width_ticks)?
        .into_iter()
        .map(|(start, values)| {
            let latencies: Vec<_> = values.into_iter().copied().collect();
            Some((start, latency_profile(&latencies, latency_limits)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_unsorted_samples_and_computes_period_profiles() {
        let width = NonZeroU64::new(10).expect("width");
        let report = latency_by_period(&[(21, 8), (0, 2), (5, 10)], 0, width, &[5])
            .expect("observations and bucket limits are valid");
        assert_eq!(report.keys().copied().collect::<Vec<_>>(), vec![0, 20]);
        assert_eq!(report[&0].bins, vec![1, 1]);
        assert_eq!(report[&20].p95_ticks, 8);
    }

    #[test]
    fn rejects_unsorted_bucket_bounds_even_for_empty_samples() {
        let width = NonZeroU64::new(10).expect("width");
        assert_eq!(latency_by_period(&[], 0, width, &[4, 3]), None);
    }
}
