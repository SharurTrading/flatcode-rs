//! Reconstruct borrowed ragged rows from a flat buffer and validated boundary offsets.

/// Reconstruct borrowed ragged rows from a flat buffer and validated boundary offsets.
///
/// Offsets must begin at zero, end at data length, and be monotonic.
#[must_use]
pub fn borrow_ragged_rows<'a, T>(data: &'a [T], offsets: &[usize]) -> Option<Vec<&'a [T]>> {
    if offsets.first() != Some(&0) || offsets.last() != Some(&data.len()) {
        return None;
    }
    offsets
        .windows(2)
        .map(|pair| data.get(pair[0]..pair[1]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_empty_rows() {
        assert_eq!(
            borrow_ragged_rows(&[1, 2, 3], &[0, 2, 2, 3]),
            Some(vec![&[1, 2][..], &[][..], &[3][..]])
        );
    }

    #[test]
    fn rejects_inverted_or_incomplete_offsets() {
        assert_eq!(
            [
                borrow_ragged_rows(&[1, 2], &[0, 2, 1, 2]),
                borrow_ragged_rows(&[1, 2], &[0, 1])
            ],
            [None, None]
        );
    }
}
