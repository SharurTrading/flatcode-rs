//! Locate the earliest positions forming a requested subsequence.

/// Locate the earliest positions forming a requested subsequence.
///
/// Pattern positions may be separated by unrelated elements and must match in order.
#[must_use]
pub fn sequence_subsequence_indexes<T: Eq>(pattern: &[T], sequence: &[T]) -> Option<Vec<usize>> {
    let mut position = 0;
    let mut indexes = Vec::with_capacity(pattern.len());
    for wanted in pattern {
        let offset = sequence
            .get(position..)?
            .iter()
            .position(|value| value == wanted)?;
        let index = position.checked_add(offset)?;
        indexes.push(index);
        position = index.checked_add(1)?;
    }
    Some(indexes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_ordered_gaps_earliest() {
        assert_eq!(
            sequence_subsequence_indexes(&[1, 3], &[0, 1, 1, 2, 3]),
            Some(vec![1, 4])
        );
    }

    #[test]
    fn rejects_missing_or_reversed_sequence() {
        assert_eq!(sequence_subsequence_indexes(&[3, 1], &[1, 2, 3]), None);
    }
}
