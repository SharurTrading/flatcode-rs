//! Find a nonempty contiguous subarray with maximal integer sum.

/// Find a nonempty contiguous subarray with maximal integer sum.
///
/// Ties use earliest start then earliest end; empty input has no subarray.
// Range endpoints derive from enumerated slice indexes and sums of i64 samples fit i128 on supported hosts.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn max_subarray_sum(values: &[i64]) -> Option<(i128, std::ops::Range<usize>)> {
    let first = i128::from(*values.first()?);
    let (mut current, mut start) = (first, 0);
    let (mut best, mut best_range) = (first, 0..1);
    for (index, &value) in values.iter().enumerate().skip(1) {
        if current < 0 {
            current = i128::from(value);
            start = index;
        } else {
            current += i128::from(value);
        }
        if current > best || (current == best && start < best_range.start) {
            best = current;
            best_range = start..index + 1;
        }
    }
    Some((best, best_range))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_best_nonempty_segment() {
        assert_eq!(max_subarray_sum(&[-4, 5, -2, 3, -7]), Some((6, 1..4)));
    }

    #[test]
    fn handles_all_negative_values() {
        assert_eq!(max_subarray_sum(&[-5, -2, -8]), Some((-2, 1..2)));
    }

    #[test]
    fn retains_earliest_tied_range() {
        assert_eq!(max_subarray_sum(&[0, 3, 0]), Some((3, 0..2)));
    }

    #[test]
    fn matches_direct_subarray_search() {
        for encoded in 0..243_u32 {
            let values = std::array::from_fn::<_, 5, _>(|index| {
                i64::from(encoded / 3_u32.pow(u32::try_from(index).expect("small index")) % 3) - 1
            });
            let mut expected = (i128::MIN, 0..0);
            for start in 0..5 {
                for end in start + 1..=5 {
                    let sum = values[start..end]
                        .iter()
                        .map(|&value| i128::from(value))
                        .sum();
                    if sum > expected.0 {
                        expected = (sum, start..end);
                    }
                }
            }
            assert_eq!(max_subarray_sum(&values), Some(expected));
        }
    }
}
