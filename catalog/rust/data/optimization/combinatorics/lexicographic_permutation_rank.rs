//! Determine the zero-based lexicographic rank of a complete permutation of up to 20 positions.

/// Determine the zero-based lexicographic rank of a complete permutation of up to 20 positions.
///
/// Order must contain every index exactly once; size is bounded to keep factorial ranks representable.
#[must_use]
pub fn lexicographic_permutation_rank(order: &[usize]) -> Option<u64> {
    if order.len() > 20 {
        return None;
    }
    crate::inverse_permutation::inverse_permutation(order)?;
    let mut available: Vec<_> = (0..order.len()).collect();
    let mut rank = 0_u64;
    for &value in order {
        let position = available.binary_search(&value).ok()?;
        rank = rank
            .checked_mul(u64::try_from(available.len()).ok()?)?
            .checked_add(u64::try_from(position).ok()?)?;
        available.remove(position);
    }
    Some(rank)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_known_permutation() {
        assert_eq!(lexicographic_permutation_rank(&[2, 0, 1]), Some(4));
    }

    #[test]
    fn rejects_malformed_or_large_permutation() {
        assert_eq!(
            [
                lexicographic_permutation_rank(&[0, 0]),
                lexicographic_permutation_rank(&(0..21).collect::<Vec<_>>())
            ],
            [None, None]
        );
    }
}
