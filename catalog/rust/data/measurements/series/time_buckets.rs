//! Sparse timeline buckets keyed by bucket start ticks.
//!
//! ```rust
//! use app_components::time_buckets::time_buckets;
//! use std::{collections::BTreeMap, num::NonZeroU64};
//! let origin_tick = 13;
//! let width_ticks = NonZeroU64::new(5).ok_or("width must be positive")?;
//! let samples = [(23, 'a'), (17, 'b'), (13, 'c')];
//! let buckets = time_buckets(&samples, origin_tick, width_ticks).ok_or("pre-origin sample")?;
//! assert_eq!(buckets, BTreeMap::from([(13, vec![&'b', &'c']), (23, vec![&'a'])]));
//! let indices: Vec<_> = buckets.keys()
//!     .map(|start| (start - origin_tick) / width_ticks.get()).collect();
//! assert_eq!(indices, [0, 2]);
//! Ok::<(), &str>(())
//! ```

use std::{collections::BTreeMap, num::NonZeroU64};
/// Groups `(timestamp, value)` samples into nonempty half-open buckets aligned to `origin_tick`.
/// All times and widths use the same tick unit.
/// Keys are bucket start ticks in ascending order. Their zero-based indices are
/// `(start_tick - origin_tick) / width_ticks.get()`.
/// Sample order may be arbitrary and is preserved within each bucket, including ties.
/// Returns `None` if any sample predates the origin.
/// For `n` samples and `b` occupied buckets, time is O(n log(b + 1)) and space is O(n + b).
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

    #[test]
    fn retains_only_occupied_buckets_across_extreme_gaps() {
        assert_eq!(
            time_buckets(&[(u64::MAX, 4), (11, 3)], 11, NonZeroU64::MIN),
            Some(BTreeMap::from([(11, vec![&3]), (u64::MAX, vec![&4])]))
        );
        assert_eq!(
            time_buckets(&[(u64::MAX, 4)], 11, NonZeroU64::MAX),
            Some(BTreeMap::from([(11, vec![&4])]))
        );
    }

    #[test]
    fn empty_input_has_no_buckets() {
        assert_eq!(
            time_buckets::<u64>(&[], 11, NonZeroU64::MIN),
            Some(BTreeMap::new())
        );
    }

    #[test]
    fn matches_half_open_interval_scan_for_multiple_alignments() {
        let samples = [(10, 'a'), (17, 'b'), (10, 'c'), (21, 'd'), (11, 'e')];
        for origin in 8_u64..=10 {
            for width in [2_u8, 3, 5] {
                let width_ticks = u64::from(width);
                let expected: BTreeMap<_, Vec<_>> = (origin..=21)
                    .step_by(usize::from(width))
                    .filter_map(|start| {
                        let end = start.saturating_add(width_ticks);
                        let values: Vec<_> = samples
                            .iter()
                            .filter(|(tick, _)| (start..end).contains(tick))
                            .map(|(_, value)| value)
                            .collect();
                        (!values.is_empty()).then_some((start, values))
                    })
                    .collect();
                assert_eq!(
                    time_buckets(
                        &samples,
                        origin,
                        NonZeroU64::new(width_ticks).expect("positive width")
                    ),
                    Some(expected)
                );
            }
        }
    }
}
