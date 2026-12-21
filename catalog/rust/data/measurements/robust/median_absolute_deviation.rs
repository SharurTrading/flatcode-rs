//! Calculate a lower-median absolute deviation from the lower median.

/// Calculate a lower-median absolute deviation from the lower median.
///
/// Uses exact integer values and the lower of two middle values for even sample counts.
#[must_use]
pub fn median_absolute_deviation(values: &[i64]) -> Option<u64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let middle = sorted.len().checked_sub(1)? / 2;
    let median = *sorted.get(middle)?;
    let mut deviations: Vec<_> = sorted
        .into_iter()
        .map(|sample| sample.abs_diff(median))
        .collect();
    deviations.sort_unstable();
    deviations.get(middle).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_outlier_influence() {
        assert_eq!(median_absolute_deviation(&[8, 9, 10, 11, 10_000]), Some(1));
    }

    #[test]
    fn handles_even_and_empty_samples() {
        assert_eq!(
            [
                median_absolute_deviation(&[1, 2, 9, 11]),
                median_absolute_deviation(&[])
            ],
            [Some(1), None]
        );
    }
}
