//! Locate a nonempty exact byte pattern with a validated precomputed suffix array.

/// Locate a nonempty exact byte pattern with a validated precomputed suffix array.
///
/// Array must contain each starting byte exactly once and be lexicographically sorted; positions are returned in ascending original order.
#[must_use]
pub fn suffix_array_matches(
    bytes: &[u8],
    suffixes: &[usize],
    pattern: &[u8],
) -> Option<Vec<usize>> {
    if pattern.is_empty() || suffixes.len() != bytes.len() {
        return None;
    }
    crate::inverse_permutation::inverse_permutation(suffixes)?;
    if !suffixes
        .windows(2)
        .all(|pair| bytes[pair[0]..] <= bytes[pair[1]..])
    {
        return None;
    }
    let compare = |index: usize| {
        let suffix = &bytes[index..];
        let length = pattern.len().min(suffix.len());
        match suffix[..length].cmp(&pattern[..length]) {
            std::cmp::Ordering::Equal if suffix.len() < pattern.len() => std::cmp::Ordering::Less,
            ordering => ordering,
        }
    };
    let start = suffixes.partition_point(|&index| compare(index).is_lt());
    let end = suffixes.partition_point(|&index| !compare(index).is_gt());
    let mut matches = suffixes.get(start..end)?.to_vec();
    matches.sort_unstable();
    Some(matches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_matching_byte_offsets_in_source_order() {
        assert_eq!(
            suffix_array_matches(b"banana", &[5, 3, 1, 0, 4, 2], b"ana"),
            Some(vec![1, 3])
        );
    }

    #[test]
    fn rejects_unsorted_or_invalid_suffix_index() {
        assert_eq!(
            [
                suffix_array_matches(b"ab", &[1, 0], b"a"),
                suffix_array_matches(b"ab", &[0, 0], b"a")
            ],
            [None, None]
        );
    }
}
