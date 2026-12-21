//! Find the first mismatched position including a length difference.

/// Find the first mismatched position including a length difference.
///
/// Returns None for exactly equal sequences.
#[must_use]
pub fn first_difference<T: PartialEq>(left: &[T], right: &[T]) -> Option<usize> {
    left.iter()
        .zip(right)
        .position(|(left, right)| left != right)
        .or_else(|| (left.len() != right.len()).then_some(left.len().min(right.len())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_first_value_mismatch() {
        assert_eq!(first_difference(&[1, 2, 3], &[1, 9, 8]), Some(1));
    }

    #[test]
    fn reports_first_unpaired_position() {
        assert_eq!(first_difference(&[1, 2], &[1, 2, 3]), Some(2));
    }

    #[test]
    fn returns_none_for_equal_sequences() {
        assert_eq!(first_difference(&[1, 2], &[1, 2]), None);
    }
}
