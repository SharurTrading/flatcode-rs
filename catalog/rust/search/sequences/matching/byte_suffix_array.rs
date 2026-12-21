//! Sort all nonempty byte suffixes lexicographically and return their starting offsets.

/// Sort all nonempty byte suffixes lexicographically and return their starting offsets.
///
/// Caller supplies a total input byte budget; byte offsets need not be UTF-8 scalar boundaries.
#[must_use]
pub fn byte_suffix_array(bytes: &[u8], max_bytes: usize) -> Option<Vec<usize>> {
    if bytes.len() > max_bytes {
        return None;
    }
    let mut offsets: Vec<_> = (0..bytes.len()).collect();
    offsets.sort_unstable_by(|&left, &right| bytes[left..].cmp(&bytes[right..]));
    Some(offsets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_suffixes_by_full_contents() {
        assert_eq!(
            byte_suffix_array(b"banana", 6),
            Some(vec![5, 3, 1, 0, 4, 2])
        );
    }

    #[test]
    fn rejects_input_exceeding_budget() {
        assert_eq!(byte_suffix_array(b"abc", 2), None);
    }
}
