//! Compute the integer arithmetic mean after trimming equally many extreme observations from both ends.

/// Compute the integer arithmetic mean after trimming equally many extreme observations from both ends.
///
/// Truncates the mean toward zero; at least one observation must remain.
// The sample sum fits i128 on supported hosts; the remaining count is positive.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn trimmed_integer_mean(values: &[i64], trim_each_end: usize) -> Option<i64> {
    let end = values.len().checked_sub(trim_each_end)?;
    let remaining = end.checked_sub(trim_each_end)?;
    if remaining == 0 {
        return None;
    }
    let mut ordered = values.to_vec();
    ordered.sort_unstable();
    let sum: i128 = ordered
        .get(trim_each_end..end)?
        .iter()
        .map(|&value| i128::from(value))
        .sum();
    i64::try_from(sum / i128::try_from(remaining).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_extremes_before_averaging() {
        assert_eq!(trimmed_integer_mean(&[-100, 2, 4, 6, 500], 1), Some(4));
    }

    #[test]
    fn rejects_trimming_entire_sample() {
        assert_eq!(trimmed_integer_mean(&[1, 2], 1), None);
    }
}
