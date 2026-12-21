//! Compose two zero-based reorders so the first is applied before the second.

/// Compose two zero-based reorders so the first is applied before the second.
///
/// Both must be complete valid permutations of identical length.
#[must_use]
pub fn compose_permutations(first: &[usize], second: &[usize]) -> Option<Vec<usize>> {
    if first.len() != second.len() {
        return None;
    }
    crate::inverse_permutation::inverse_permutation(first)?;
    crate::inverse_permutation::inverse_permutation(second)?;
    second
        .iter()
        .map(|&index| first.get(index).copied())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_sequential_reordering() {
        assert_eq!(
            compose_permutations(&[2, 0, 1], &[1, 2, 0]),
            Some(vec![0, 1, 2])
        );
    }

    #[test]
    fn rejects_nonpermutation() {
        assert_eq!(compose_permutations(&[0, 0], &[0, 1]), None);
    }
}
