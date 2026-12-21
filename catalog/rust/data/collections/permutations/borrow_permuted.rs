//! Borrow original values in a new order after validating a complete permutation.

/// Borrow original values in a new order after validating a complete permutation.
///
/// Permutation length must equal input length and every position must occur exactly once.
#[must_use]
pub fn borrow_permuted<'a, T>(values: &'a [T], order: &[usize]) -> Option<Vec<&'a T>> {
    if values.len() != order.len() {
        return None;
    }
    crate::inverse_permutation::inverse_permutation(order)?;
    order.iter().map(|&index| values.get(index)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_original_data_ownership() {
        assert_eq!(
            borrow_permuted(&[10, 20, 30], &[1, 2, 0]),
            Some(vec![&20, &30, &10])
        );
    }

    #[test]
    fn rejects_missing_or_repeated_positions() {
        assert_eq!(
            [
                borrow_permuted(&[1, 2], &[0]),
                borrow_permuted(&[1, 2], &[0, 0])
            ],
            [None, None]
        );
    }
}
