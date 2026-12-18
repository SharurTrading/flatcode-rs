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
    origin_ms: u64,
    width_ms: NonZeroU64,
    limits_us: &[u64],
) -> Option<BTreeMap<u64, LatencyProfile>> {
    if !limits_us.is_sorted_by(|a, b| a < b) {
        return None;
    }
    time_buckets(samples, origin_ms, width_ms)?
        .into_iter()
        .map(|(start, values)| {
            let samples_us: Vec<_> = values.into_iter().copied().collect();
            Some((start, latency_profile(&samples_us, limits_us)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contract() {
        let width = NonZeroU64::new(10).expect("width");
        let report = latency_by_period(&[(21, 8), (0, 2), (5, 10)], 0, width, &[5]).expect("valid");
        assert_eq!(report.keys().copied().collect::<Vec<_>>(), vec![0, 20]);
        assert_eq!(report[&0].bins, vec![1, 1]);
        assert_eq!(report[&20].p95_us, 8);
        assert_eq!(latency_by_period(&[], 0, width, &[4, 3]), None);
    }
}
