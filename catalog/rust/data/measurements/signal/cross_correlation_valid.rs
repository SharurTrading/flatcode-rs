//! Calculate the unnormalized dot product at every full pattern alignment.

/// Calculate the unnormalized dot product at every full pattern alignment.
///
/// Pattern must be nonempty and fit entirely inside the signal.
// Products of i32 factors and their sums over a slice fit i128 on supported hosts.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn cross_correlation_valid(signal: &[i32], pattern: &[i32]) -> Option<Vec<i128>> {
    if pattern.is_empty() || pattern.len() > signal.len() {
        return None;
    }
    Some(
        signal
            .windows(pattern.len())
            .map(|window| {
                window
                    .iter()
                    .zip(pattern)
                    .map(|(&a, &b)| i128::from(a) * i128::from(b))
                    .sum()
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_every_full_alignment() {
        assert_eq!(
            cross_correlation_valid(&[1, 3, 2, 5], &[2, -1]),
            Some(vec![-1, 4, -1])
        );
    }

    #[test]
    fn rejects_empty_or_longer_pattern() {
        assert_eq!(
            [
                cross_correlation_valid(&[1], &[]),
                cross_correlation_valid(&[1], &[1, 2])
            ],
            [None, None]
        );
    }
}
