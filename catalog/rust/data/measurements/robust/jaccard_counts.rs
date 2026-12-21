//! Return exact intersection and union cardinalities of two sets of observations.

/// Return exact intersection and union cardinalities of two sets of observations.
///
/// Repeated observations count once; two empty sets yield zero intersection and union.
#[must_use]
pub fn jaccard_counts<T: Ord>(left: &[T], right: &[T]) -> (usize, usize) {
    let left: std::collections::BTreeSet<_> = left.iter().collect();
    let right: std::collections::BTreeSet<_> = right.iter().collect();
    (
        left.intersection(&right).count(),
        left.union(&right).count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_duplicates_in_set_similarity() {
        assert_eq!(jaccard_counts(&[1, 1, 2], &[2, 3, 3]), (1, 3));
    }

    #[test]
    fn preserves_empty_union() {
        assert_eq!(jaccard_counts::<u8>(&[], &[]), (0, 0));
    }
}
