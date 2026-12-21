//! Identify sign changes in a series, ignoring intervening zero observations.

/// Identify sign changes in a series, ignoring intervening zero observations.
///
/// Reports the first nonzero index with a sign opposite to the prior nonzero sample.
#[must_use]
pub fn zero_crossing_indexes(samples: &[i64]) -> Vec<usize> {
    let mut previous_positive = None;
    let mut crossings = Vec::new();
    for (index, &sample) in samples.iter().enumerate() {
        if sample == 0 {
            continue;
        }
        let positive = sample > 0;
        if previous_positive.is_some_and(|previous| previous != positive) {
            crossings.push(index);
        }
        previous_positive = Some(positive);
    }
    crossings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_zero_plateaus_between_sign_changes() {
        assert_eq!(
            zero_crossing_indexes(&[0, -4, 0, 0, 3, 2, 0, -1]),
            vec![4, 7]
        );
    }

    #[test]
    fn ignores_same_sign_touching_zero() {
        assert_eq!(zero_crossing_indexes(&[1, 0, 2]), vec![]);
    }
}
