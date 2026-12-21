//! Find the lower median of all pairwise sums without forming the Cartesian product.

/// Which input to the median search violates ascending order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsortedPairInput {
    /// The left input is not ascending.
    Left,
    /// The right input is not ascending.
    Right,
}

/// Find the lower median of all pairwise sums without forming the Cartesian product.
///
/// Duplicate values count with multiplicity; an empty product produces `Ok(None)`.
///
/// # Errors
/// Reports the first input slice that is not ascending.
// Pair sums fit u64; counts fit u128 and binary search uses ordered bounds.
#[allow(clippy::arithmetic_side_effects)]
pub fn lower_median_pair_sums(
    left: &[u32],
    right: &[u32],
) -> Result<Option<u64>, UnsortedPairInput> {
    if !left.is_sorted() {
        return Err(UnsortedPairInput::Left);
    }
    if !right.is_sorted() {
        return Err(UnsortedPairInput::Right);
    }
    let (Some(left_first), Some(right_first), Some(left_last), Some(right_last)) =
        (left.first(), right.first(), left.last(), right.last())
    else {
        return Ok(None);
    };
    let minimum = u64::from(*left_first) + u64::from(*right_first);
    let maximum = u64::from(*left_last) + u64::from(*right_last);
    let rank = (left.len() as u128 * right.len() as u128).div_ceil(2);
    let (mut low, mut high) = (minimum, maximum);
    while low < high {
        let middle = low + (high - low) / 2;
        let count: u128 = left
            .iter()
            .map(|&left| {
                right.partition_point(|&right| u64::from(left) + u64::from(right) <= middle) as u128
            })
            .sum();
        if count >= rank {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    Ok(Some(low))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_empty_product_from_unsorted_input() {
        assert_eq!(lower_median_pair_sums(&[], &[1]), Ok(None));
        assert_eq!(lower_median_pair_sums(&[1], &[]), Ok(None));
        assert_eq!(
            lower_median_pair_sums(&[], &[2, 1]),
            Err(UnsortedPairInput::Right)
        );
    }

    #[test]
    fn finds_lower_median_without_materializing_sums() {
        assert_eq!(lower_median_pair_sums(&[1, 8], &[2, 5]), Ok(Some(6)));
    }

    #[test]
    fn rejects_unsorted_input() {
        assert_eq!(
            lower_median_pair_sums(&[8, 1], &[2, 5]),
            Err(UnsortedPairInput::Left)
        );
    }
}
