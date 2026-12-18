//! Peak-preserving chart reduction.

use std::num::NonZeroU64;
/// Returns the first minimum and maximum per bucket in input order.
///
/// Returns none for non-increasing timestamps or timestamps before the origin.
#[must_use]
pub fn bucket_envelope<T: Ord + Copy>(
    samples: &[(u64, T)],
    origin_tick: u64,
    width_ticks: NonZeroU64,
) -> Option<Vec<(u64, T)>> {
    if !samples.is_sorted_by(|a, b| a.0 < b.0) {
        return None;
    }
    let mut output = Vec::new();
    let mut input = samples.iter().copied().peekable();
    while let Some(first) = input.next() {
        let bucket = first
            .0
            .checked_sub(origin_tick)?
            .checked_div(width_ticks.get())?;
        let mut low = first;
        let mut high = first;
        while let Some(item) =
            input.next_if(|(tick, _)| tick.saturating_sub(origin_tick) / width_ticks == bucket)
        {
            if item.1 < low.1 {
                low = item;
            }
            if item.1 > high.1 {
                high = item;
            }
        }
        match low.0.cmp(&high.0) {
            std::cmp::Ordering::Less => output.extend([low, high]),
            std::cmp::Ordering::Greater => output.extend([high, low]),
            std::cmp::Ordering::Equal => output.push(low),
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selects_earliest_extrema_per_bucket_in_time_order() {
        let width = NonZeroU64::new(10).expect("width");
        assert_eq!(
            bucket_envelope(
                &[(0, 5), (1, 8), (2, 1), (4, 1), (6, 2), (11, 4), (19, 4)],
                0,
                width
            ),
            Some(vec![(1, 8), (2, 1), (11, 4)])
        );
    }

    #[test]
    fn rejects_duplicate_or_pre_origin_timestamps() {
        let width = NonZeroU64::new(10).expect("width");
        assert_eq!(bucket_envelope(&[(8, 3), (8, 5)], 0, width), None);
        assert_eq!(bucket_envelope(&[(0, 1)], 1, width), None);
    }
}
