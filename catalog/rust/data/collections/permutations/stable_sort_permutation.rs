//! Calculate original indexes arranged by ascending value with original-position tie breaking.

/// Calculate original indexes arranged by ascending value with original-position tie breaking.
///
/// Values remain borrowed and unchanged; equal values retain input order.
#[must_use]
pub fn stable_sort_permutation<T: Ord>(values: &[T]) -> Vec<usize> {
    let mut indexes: Vec<_> = (0..values.len()).collect();
    indexes
        .sort_unstable_by(|&left, &right| values[left].cmp(&values[right]).then(left.cmp(&right)));
    indexes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_original_order_for_equal_values() {
        assert_eq!(
            stable_sort_permutation(&[5, 1, 5, 1, 2]),
            vec![1, 3, 4, 0, 2]
        );
    }

    #[test]
    fn preserves_all_positions() {
        assert_eq!(stable_sort_permutation(&[1, 2, 3]), vec![0, 1, 2]);
    }
}
