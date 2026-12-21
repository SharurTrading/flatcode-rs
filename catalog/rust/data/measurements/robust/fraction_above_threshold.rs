//! Return an exact rational count of observations strictly above a threshold.

/// Return an exact rational count of observations strictly above a threshold.
///
/// Denominator is sample size; equality does not count; empty input has no rate.
#[must_use]
pub fn fraction_above_threshold(values: &[i64], threshold: i64) -> Option<(usize, usize)> {
    if values.is_empty() {
        return None;
    }
    Some((
        values.iter().filter(|&&value| value > threshold).count(),
        values.len(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_equal_threshold_values() {
        assert_eq!(fraction_above_threshold(&[1, 3, 3, 4], 3), Some((1, 4)));
    }

    #[test]
    fn distinguishes_empty_sample() {
        assert_eq!(fraction_above_threshold(&[], 3), None);
    }
}
