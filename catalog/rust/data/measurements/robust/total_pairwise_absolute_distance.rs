//! Sum absolute differences over all unordered observation pairs using a sorted prefix accumulation.

/// Sum absolute differences over all unordered observation pairs using a sorted prefix accumulation.
///
/// Repeated values contribute zero difference to each other; checked widened arithmetic rejects unrepresentable totals.
#[must_use]
pub fn total_pairwise_absolute_distance(values: &[i64]) -> Option<u128> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mut prefix = 0_i128;
    let mut total = 0_u128;
    for (index, value) in sorted.into_iter().enumerate() {
        let value = i128::from(value);
        let distance = value
            .checked_mul(i128::try_from(index).ok()?)?
            .checked_sub(prefix)?;
        total = total.checked_add(u128::try_from(distance).ok()?)?;
        prefix = prefix.checked_add(value)?;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_unordered_pair_once() {
        assert_eq!(total_pairwise_absolute_distance(&[-2, 1, 1, 4]), Some(18));
    }

    #[test]
    fn handles_extreme_difference() {
        assert_eq!(
            total_pairwise_absolute_distance(&[i64::MIN, i64::MAX]),
            Some(u128::from(u64::MAX))
        );
    }
}
