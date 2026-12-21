//! Compute longest proper prefix also matching a suffix at each pattern position.

/// Compute longest proper prefix also matching a suffix at each pattern position.
///
/// Each entry is strictly shorter than the represented prefix.
// Fallback lengths are smaller than their prefix positions; decrement is guarded by a nonzero match.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn prefix_function<T: Eq>(pattern: &[T]) -> Vec<usize> {
    let mut prefix = vec![0; pattern.len()];
    for i in 1..pattern.len() {
        let mut matched = prefix[i - 1];
        while matched != 0 && pattern[matched] != pattern[i] {
            matched = prefix[matched - 1];
        }
        if pattern[matched] == pattern[i] {
            matched += 1;
        }
        prefix[i] = matched;
    }
    prefix
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_overlapping_prefixes() {
        assert_eq!(prefix_function(b"ababaca"), vec![0, 0, 1, 2, 3, 0, 1]);
    }

    #[test]
    fn handles_empty_pattern() {
        assert_eq!(prefix_function(b""), vec![]);
    }
}
