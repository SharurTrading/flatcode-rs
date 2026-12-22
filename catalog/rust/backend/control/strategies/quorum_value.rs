//! Find a value supported by at least a quorum of replicas.

/// Returns how many times `value` occurs in `values`.
#[must_use]
pub fn quorum_count<T: Eq>(values: &[T], value: &T) -> usize {
    values
        .iter()
        .filter(|candidate| *candidate == value)
        .count()
}

/// Returns the first value in slice order occurring at least `quorum` times.
///
/// Returns `None` when `quorum` is zero or no value reaches it. The scan
/// is quadratic in the slice length, which suits small replica sets.
#[must_use]
pub fn quorum_value<T: Eq>(values: &[T], quorum: usize) -> Option<&T> {
    if quorum == 0 {
        return None;
    }
    values
        .iter()
        .find(|candidate| quorum_count(values, candidate) >= quorum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_quorum_returns_none() {
        assert_eq!(quorum_value(&[1, 1, 1], 0), None);
        assert_eq!(quorum_value::<i32>(&[], 0), None);
    }

    #[test]
    fn returns_first_value_reaching_quorum_in_slice_order() {
        // Both 2 and 1 reach quorum 2; 2 appears first.
        assert_eq!(quorum_value(&[2, 1, 1, 2], 2), Some(&2));
        assert_eq!(quorum_value(&[1, 2, 2, 1], 2), Some(&1));
    }

    #[test]
    fn returns_none_when_no_value_reaches_quorum() {
        assert_eq!(quorum_value(&[1, 2, 3], 2), None);
        assert_eq!(quorum_value(&[1, 1], 3), None);
    }

    #[test]
    fn quorum_of_one_returns_first_value() {
        assert_eq!(quorum_value(&["b", "a"], 1), Some(&"b"));
        assert_eq!(quorum_value::<&str>(&[], 1), None);
    }

    #[test]
    fn exact_quorum_count_qualifies() {
        assert_eq!(quorum_value(&[5, 6, 5, 6, 5], 3), Some(&5));
        assert_eq!(quorum_value(&[5, 6, 5, 6, 5], 4), None);
    }

    #[test]
    fn quorum_count_counts_only_equal_values() {
        assert_eq!(quorum_count(&[1, 2, 1, 1, 2], &1), 3);
        assert_eq!(quorum_count(&[1, 2, 1, 1, 2], &9), 0);
        assert_eq!(quorum_count::<i32>(&[], &1), 0);
    }
}
