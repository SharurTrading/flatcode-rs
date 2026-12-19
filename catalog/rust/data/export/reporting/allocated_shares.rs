//! Exact allocation by largest fractional remainder.

/// Invalid weight distribution.
#[derive(Debug, PartialEq, Eq)]
pub enum AllocationError {
    /// Positive allocation with no positive weight.
    ZeroWeight,
    /// Arithmetic exceeded the supported range.
    Overflow,
}
/// Allocates all units in proportion to weights, breaking ties by source order.
///
/// # Errors
/// Reports zero total weight with positive units or unrepresentable arithmetic.
pub fn allocated_shares(weights: &[u64], units: u64) -> Result<Vec<u64>, AllocationError> {
    let sum = weights.iter().try_fold(0_u128, |sum, &weight| {
        sum.checked_add(u128::from(weight))
            .ok_or(AllocationError::Overflow)
    })?;
    if sum == 0 {
        return if units == 0 {
            Ok(vec![0; weights.len()])
        } else {
            Err(AllocationError::ZeroWeight)
        };
    }
    let mut shares = Vec::new();
    let mut remainders = Vec::new();
    let mut remaining = units;
    for (position, &weight) in weights.iter().enumerate() {
        let numerator = u128::from(weight)
            .checked_mul(u128::from(units))
            .ok_or(AllocationError::Overflow)?;
        let share = u64::try_from(
            numerator
                .checked_div(sum)
                .ok_or(AllocationError::Overflow)?,
        )
        .map_err(|_| AllocationError::Overflow)?;
        let remainder = numerator
            .checked_rem(sum)
            .ok_or(AllocationError::Overflow)?;
        shares.push(share);
        remainders.push((std::cmp::Reverse(remainder), position));
        remaining = remaining
            .checked_sub(share)
            .ok_or(AllocationError::Overflow)?;
    }
    remainders.sort_unstable();
    let extras = usize::try_from(remaining).map_err(|_| AllocationError::Overflow)?;
    if extras > remainders.len() {
        return Err(AllocationError::Overflow);
    }
    for (_, position) in remainders.into_iter().take(extras) {
        let share = shares.get_mut(position).ok_or(AllocationError::Overflow)?;
        *share = share.checked_add(1).ok_or(AllocationError::Overflow)?;
    }
    Ok(shares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_every_unit_and_breaks_ties_by_input_order() {
        assert_eq!(allocated_shares(&[1, 1, 1], 5), Ok(vec![2, 2, 1]));
        assert_eq!(allocated_shares(&[1, 5], 4), Ok(vec![1, 3]));
    }

    #[test]
    fn allocates_maximum_units_exactly() {
        assert_eq!(
            allocated_shares(&[u64::MAX, 0], u64::MAX),
            Ok(vec![u64::MAX, 0])
        );
    }

    #[test]
    fn zero_weight_requires_zero_units() {
        assert_eq!(allocated_shares(&[0, 0], 0), Ok(vec![0, 0]));
        assert_eq!(allocated_shares(&[], 1), Err(AllocationError::ZeroWeight));
    }

    #[test]
    fn preserves_total_and_floor_or_ceiling_share_for_small_weights() {
        for first in 0..=4_u64 {
            for second in 0..=4_u64 {
                for third in 0..=4_u64 {
                    let weights = [first, second, third];
                    let total = weights.iter().sum::<u64>();
                    if total == 0 {
                        continue;
                    }
                    for units in 0..=10 {
                        let shares = allocated_shares(&weights, units).expect("small allocation");
                        assert_eq!(shares.iter().sum::<u64>(), units);
                        for (&weight, share) in weights.iter().zip(shares) {
                            let numerator = units.checked_mul(weight).expect("small product");
                            assert!(
                                share == numerator.checked_div(total).expect("positive total")
                                    || share == numerator.div_ceil(total)
                            );
                        }
                    }
                }
            }
        }
    }
}
