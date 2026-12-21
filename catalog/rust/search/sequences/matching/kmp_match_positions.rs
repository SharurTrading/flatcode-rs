//! Locate every occurrence of a nonempty contiguous pattern, including overlapping matches.

/// Locate every occurrence of a nonempty contiguous pattern, including overlapping matches.
///
/// Positions are zero-based element offsets; empty patterns are rejected.
#[must_use]
pub fn kmp_match_positions<T: Eq>(haystack: &[T], pattern: &[T]) -> Option<Vec<usize>> {
    if pattern.is_empty() {
        return None;
    }
    let prefix = crate::prefix_function::prefix_function(pattern);
    let mut matched = 0_usize;
    let mut output = Vec::new();
    for (index, item) in haystack.iter().enumerate() {
        while matched != 0 && pattern.get(matched)? != item {
            matched = *prefix.get(matched.checked_sub(1)?)?;
        }
        if pattern.get(matched)? == item {
            matched = matched.checked_add(1)?;
        }
        if matched == pattern.len() {
            output.push(index.checked_add(1)?.checked_sub(matched)?);
            matched = *prefix.get(matched.checked_sub(1)?)?;
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_overlapping_occurrences() {
        assert_eq!(kmp_match_positions(b"aaaa", b"aa"), Some(vec![0, 1, 2]));
    }

    #[test]
    fn handles_partial_prefix_fallback() {
        assert_eq!(kmp_match_positions(b"abababaca", b"ababaca"), Some(vec![2]));
    }

    #[test]
    fn rejects_empty_pattern() {
        assert_eq!(kmp_match_positions(b"abc", b""), None);
    }
}
