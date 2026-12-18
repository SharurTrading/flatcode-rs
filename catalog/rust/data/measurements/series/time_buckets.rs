//! Sparse timeline buckets.

use std::{collections::BTreeMap, num::NonZeroU64};
/// Returns bucket start times and their observations, or none if any sample predates the origin.
#[must_use]
pub fn time_buckets<T>(
    samples: &[(u64, T)],
    origin_tick: u64,
    width_ticks: NonZeroU64,
) -> Option<BTreeMap<u64, Vec<&T>>> {
    let mut buckets = BTreeMap::<_, Vec<_>>::new();
    for (timestamp, value) in samples {
        let offset = timestamp.checked_sub(origin_tick)?;
        let start = timestamp.checked_sub(offset % width_ticks)?;
        buckets.entry(start).or_default().push(value);
    }
    Some(buckets)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_unsorted_samples_preserving_order_within_buckets() {
        let width = NonZeroU64::new(5).expect("width");
        assert_eq!(
            time_buckets(&[(15, 'a'), (14, 'b'), (10, 'c')], 10, width),
            Some(BTreeMap::from([(10, vec![&'b', &'c']), (15, vec![&'a'])]))
        );
    }

    #[test]
    fn rejects_samples_before_origin() {
        let width = NonZeroU64::new(5).expect("width");
        assert_eq!(time_buckets(&[(9, 1)], 10, width), None);
    }

    #[test]
    fn handles_maximum_timestamp_without_overflow() {
        let width = NonZeroU64::new(5).expect("width");
        assert_eq!(
            time_buckets(&[(u64::MAX, 4)], u64::MAX, width),
            Some(BTreeMap::from([(u64::MAX, vec![&4])]))
        );
    }
}
