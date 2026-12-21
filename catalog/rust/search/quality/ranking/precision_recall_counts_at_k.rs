//! Return exact true-positive, retrieved and relevant cardinalities for a ranked result prefix.

/// Return exact true-positive, retrieved and relevant cardinalities for a ranked result prefix.
///
/// Distinct result and relevance identities are required to avoid double-counting; prefix is clamped to available results.
#[must_use]
pub fn precision_recall_counts_at_k<T: Ord>(
    ranked: &[T],
    relevant: &[T],
    k: usize,
) -> Option<(usize, usize, usize)> {
    let relevant_set: std::collections::BTreeSet<_> = relevant.iter().collect();
    let retrieved: std::collections::BTreeSet<_> = ranked.iter().collect();
    if relevant_set.len() != relevant.len() || retrieved.len() != ranked.len() {
        return None;
    }
    let retrieved_count = k.min(ranked.len());
    let true_positive = ranked
        .get(..retrieved_count)?
        .iter()
        .filter(|item| relevant_set.contains(*item))
        .count();
    Some((true_positive, retrieved_count, relevant.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_relevant_items_in_requested_prefix() {
        assert_eq!(
            precision_recall_counts_at_k(&[3, 1, 2, 4], &[1, 4, 5], 3),
            Some((1, 3, 3))
        );
    }

    #[test]
    fn rejects_duplicate_identities() {
        assert_eq!(
            [
                precision_recall_counts_at_k(&[1, 1], &[1], 2),
                precision_recall_counts_at_k(&[1], &[1, 1], 2)
            ],
            [None, None]
        );
    }
}
