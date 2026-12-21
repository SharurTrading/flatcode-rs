//! Find the longest contiguous segment containing no repeated elements.

/// Find the longest contiguous segment containing no repeated elements.
///
/// Earlier starts win ties; empty input gives an empty range.
// Window coordinates are enumerated input positions and the scan never moves its start backward.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn longest_unique_range<T: Ord>(values: &[T]) -> std::ops::Range<usize> {
    let mut last_seen = std::collections::BTreeMap::new();
    let mut start = 0;
    let mut best = 0..0;
    for (index, value) in values.iter().enumerate() {
        if let Some(prior) = last_seen.insert(value, index) {
            start = start.max(prior + 1);
        }
        let end = index + 1;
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
    fn moves_past_repeated_value() {
        assert_eq!(longest_unique_range(&[1, 2, 1, 3, 4]), 1..5);
    }

    #[test]
    fn handles_repetition_before_window() {
        assert_eq!(longest_unique_range(&[1, 2, 2, 1, 3, 4]), 2..6);
    }
}
