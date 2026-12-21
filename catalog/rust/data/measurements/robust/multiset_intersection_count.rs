//! Count shared occurrences of two collections taking item multiplicity into account.

/// Count shared occurrences of two collections taking item multiplicity into account.
///
/// An item contributes at most the minimum of its two occurrence counts.
// Each occurrence count is bounded by the input length and is decremented only when positive.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn multiset_intersection_count<T: Ord>(left: &[T], right: &[T]) -> usize {
    let mut remaining = std::collections::BTreeMap::<&T, usize>::new();
    for value in left {
        *remaining.entry(value).or_default() += 1;
    }
    let mut matched = 0;
    for value in right {
        if let Some(count) = remaining.get_mut(value).filter(|count| **count != 0) {
            *count -= 1;
            matched += 1;
        }
    }
    matched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_available_occurrences() {
        assert_eq!(multiset_intersection_count(&[1, 1, 2], &[1, 1, 1, 3]), 2);
    }

    #[test]
    fn handles_disjoint_values() {
        assert_eq!(multiset_intersection_count(&[1, 2], &[3, 4]), 0);
    }
}
