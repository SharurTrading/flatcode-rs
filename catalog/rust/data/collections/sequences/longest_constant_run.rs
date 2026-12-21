//! Find the longest consecutive run of equal observations.

/// Find the longest consecutive run of equal observations.
///
/// Earlier runs win ties; empty input has no run.
// Run bounds are ordered indices within the input slice.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn longest_constant_run<T: Eq>(values: &[T]) -> Option<std::ops::Range<usize>> {
    if values.is_empty() {
        return None;
    }
    let mut best = 0..1;
    let mut start = 0;
    for (index, pair) in values.windows(2).enumerate() {
        if pair[0] != pair[1] {
            let end = index + 1;
            if end - start > best.len() {
                best = start..end;
            }
            start = end;
        }
    }
    if values.len() - start > best.len() {
        best = start..values.len();
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_trailing_longest_run() {
        assert_eq!(longest_constant_run(&[1, 1, 2, 3, 3, 3]), Some(3..6));
    }

    #[test]
    fn prefers_earliest_equal_length_run() {
        assert_eq!(longest_constant_run(&[1, 1, 2, 2]), Some(0..2));
    }
}
