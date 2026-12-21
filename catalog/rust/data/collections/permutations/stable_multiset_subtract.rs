//! Remove at most one source occurrence for each matching removal occurrence.

/// Remove at most one source occurrence for each matching removal occurrence.
///
/// Removes earliest matching source occurrences; preserves relative order of survivors.
// Each count is bounded by the removal slice length and decremented only if positive.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn stable_multiset_subtract<'a, T: Ord>(source: &'a [T], removed: &[T]) -> Vec<&'a T> {
    let mut remaining = std::collections::BTreeMap::<&T, usize>::new();
    for value in removed {
        *remaining.entry(value).or_default() += 1;
    }
    source
        .iter()
        .filter(|value| {
            if let Some(count) = remaining.get_mut(*value).filter(|count| **count != 0) {
                *count -= 1;
                false
            } else {
                true
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtracts_occurrences_not_all_equal_values() {
        assert_eq!(
            stable_multiset_subtract(&[1, 2, 1, 3, 1], &[1, 2]),
            vec![&1, &3, &1]
        );
    }

    #[test]
    fn ignores_removal_without_source_occurrence() {
        assert_eq!(stable_multiset_subtract(&[1, 2], &[9, 9]), vec![&1, &2]);
    }
}
