//! Find the longest contiguous segment whose nonnegative sum is no greater than a limit.

/// Find the longest contiguous segment whose nonnegative sum is no greater than a limit.
///
/// Earlier ranges win length ties; zero-valued samples may extend a zero-budget window.
// A sum of at most usize::MAX u64 values fits u128; window bounds are indices within the slice.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn longest_nonnegative_sum_within(values: &[u64], ceiling: u128) -> std::ops::Range<usize> {
    let (mut start, mut sum) = (0, 0_u128);
    let mut best = 0..0;
    for (index, &value) in values.iter().enumerate() {
        sum += u128::from(value);
        let end = index + 1;
        while sum > ceiling {
            sum -= u128::from(values[start]);
            start += 1;
        }
        if end - start > best.len() {
            best = start..end;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinks_over_budget_windows_and_finds_longest_fit() {
        assert_eq!(longest_nonnegative_sum_within(&[3, 1, 1, 1, 2], 4), 1..4);
    }

    #[test]
    fn retains_zero_values_for_zero_budget() {
        assert_eq!(longest_nonnegative_sum_within(&[0, 0, 1, 0], 0), 0..2);
    }
}
