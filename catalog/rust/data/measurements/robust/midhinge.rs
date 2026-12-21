//! Compute a robust integer midhinge using medians of the lower and upper halves.

/// Compute a robust integer midhinge using medians of the lower and upper halves.
///
/// For odd lengths the central observation is excluded from each half; medians and result round toward zero.
// Both halves are nonempty and widened pairwise sums fit i128.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn midhinge(values: &[i64]) -> Option<i64> {
    fn median(values: &[i64]) -> i128 {
        let upper = i128::from(values[values.len() / 2]);
        if values.len() % 2 == 1 {
            upper
        } else {
            i128::midpoint(upper, i128::from(values[values.len() / 2 - 1]))
        }
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    if sorted.len() < 2 {
        return sorted.first().copied();
    }
    let lower = median(&sorted[..sorted.len() / 2]);
    let upper = median(&sorted[sorted.len().div_ceil(2)..]);
    i64::try_from(i128::midpoint(lower, upper)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_both_hinges() {
        assert_eq!(midhinge(&[1, 5, 8, 10, 14]), Some(7));
    }

    #[test]
    fn handles_single_and_empty_samples() {
        assert_eq!([midhinge(&[6]), midhinge(&[])], [Some(6), None]);
    }
}
