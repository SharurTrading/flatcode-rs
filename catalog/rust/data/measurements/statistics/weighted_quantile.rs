//! Weighted nearest-rank quantile.

/// Invalid quantile rank or overflowing arithmetic.
#[derive(Debug, PartialEq, Eq)]
pub enum WeightedQuantileError {
    /// Invalid basis-point rank.
    Rank,
    /// Accumulation exceeded its range.
    Overflow,
}
/// Returns the value at the nearest cumulative-weight rank.
///
/// # Errors
/// Reports invalid rank or arithmetic overflow.
pub fn weighted_quantile<T: Ord>(
    items: &[(T, u64)],
    basis_points: u16,
) -> Result<Option<&T>, WeightedQuantileError> {
    if !(1..=10_000).contains(&basis_points) {
        return Err(WeightedQuantileError::Rank);
    }
    let mut sorted: Vec<_> = items.iter().filter(|(_, weight)| *weight != 0).collect();
    sorted.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let total = sorted.iter().try_fold(0_u128, |sum, (_, weight)| {
        sum.checked_add(u128::from(*weight))
            .ok_or(WeightedQuantileError::Overflow)
    })?;
    if total == 0 {
        return Ok(None);
    }
    let rank = total
        .checked_mul(u128::from(basis_points))
        .ok_or(WeightedQuantileError::Overflow)?
        .div_ceil(10_000);
    let mut cumulative = 0_u128;
    for (value, weight) in sorted {
        cumulative = cumulative
            .checked_add(u128::from(*weight))
            .ok_or(WeightedQuantileError::Overflow)?;
        if cumulative >= rank {
            return Ok(Some(value));
        }
    }
    Err(WeightedQuantileError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_rank_and_ignores_zero_weight() {
        assert_eq!(
            weighted_quantile(&[(9, 1), (2, 3), (0, 0)], 7500),
            Ok(Some(&2))
        );
        assert_eq!(weighted_quantile(&[(9, 1), (2, 3)], 7501), Ok(Some(&9)));
    }

    #[test]
    fn zero_total_weight_is_absent() {
        assert_eq!(weighted_quantile(&[(1, 0)], 10_000), Ok(None));
    }

    #[test]
    fn rank_out_of_range_is_rejected() {
        assert_eq!(
            weighted_quantile(&[(1, 1)], 10_001),
            Err(WeightedQuantileError::Rank)
        );
    }
}
