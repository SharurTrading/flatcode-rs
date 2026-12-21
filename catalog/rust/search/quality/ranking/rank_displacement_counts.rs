//! Report old and new rank positions for identities present in both ranked sequences.

/// Report old and new rank positions for identities present in both ranked sequences.
///
/// Each sequence must contain unique identities; output follows original rank order and excludes items absent from either sequence.
#[must_use]
pub fn rank_displacement_counts<T: Ord>(before: &[T], after: &[T]) -> Option<Vec<(usize, usize)>> {
    let mut new_ranks = std::collections::BTreeMap::new();
    for (index, item) in after.iter().enumerate() {
        if new_ranks.insert(item, index).is_some() {
            return None;
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut movement = Vec::new();
    for (index, item) in before.iter().enumerate() {
        if !seen.insert(item) {
            return None;
        }
        if let Some(&new_rank) = new_ranks.get(item) {
            movement.push((index, new_rank));
        }
    }
    Some(movement)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_position_changes_for_shared_identities() {
        assert_eq!(
            rank_displacement_counts(&[1, 2, 3, 4], &[2, 4, 5, 1]),
            Some(vec![(0, 3), (1, 0), (3, 1)])
        );
    }

    #[test]
    fn rejects_duplicate_rank_identity() {
        assert_eq!(rank_displacement_counts(&[1, 1], &[1]), None);
    }
}
