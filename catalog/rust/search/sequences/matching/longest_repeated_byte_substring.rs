//! Find a longest repeated byte substring by comparing neighboring sorted suffixes.

/// Find a longest repeated byte substring by comparing neighboring sorted suffixes.
///
/// Overlapping occurrences are allowed; earliest original start wins equal lengths; no repeated substring yields an empty range.
#[must_use]
pub fn longest_repeated_byte_substring(
    bytes: &[u8],
    max_bytes: usize,
) -> Option<std::ops::Range<usize>> {
    let suffixes = crate::byte_suffix_array::byte_suffix_array(bytes, max_bytes)?;
    let (mut start, mut length) = (0, 0);
    for pair in suffixes.windows(2) {
        let shared = bytes[pair[0]..]
            .iter()
            .zip(&bytes[pair[1]..])
            .take_while(|(a, b)| a == b)
            .count();
        let earlier = pair[0].min(pair[1]);
        if shared > length || (shared == length && earlier < start) {
            length = shared;
            start = earlier;
        }
    }
    Some(start..start.checked_add(length)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_overlapping_repeated_substring() {
        assert_eq!(longest_repeated_byte_substring(b"banana", 6), Some(1..4));
    }

    #[test]
    fn reports_empty_when_no_repeat() {
        assert_eq!(longest_repeated_byte_substring(b"abc", 3), Some(0..0));
    }
}
