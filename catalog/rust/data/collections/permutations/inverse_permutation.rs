//! Compute the inverse of a complete zero-based permutation.

/// Compute the inverse of a complete zero-based permutation.
///
/// Every index must occur exactly once in 0..length.
#[must_use]
pub fn inverse_permutation(order: &[usize]) -> Option<Vec<usize>> {
    let mut inverse = vec![None; order.len()];
    for (position, &index) in order.iter().enumerate() {
        let slot = inverse.get_mut(index)?;
        if slot.replace(position).is_some() {
            return None;
        }
    }
    inverse.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverts_nontrivial_order() {
        assert_eq!(inverse_permutation(&[2, 0, 3, 1]), Some(vec![1, 3, 0, 2]));
    }

    #[test]
    fn rejects_duplicate_and_out_of_range_indexes() {
        assert_eq!(
            [inverse_permutation(&[1, 1]), inverse_permutation(&[0, 2])],
            [None, None]
        );
    }
}
