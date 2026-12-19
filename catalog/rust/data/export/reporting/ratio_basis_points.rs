//! Floor basis-point proportions of a declared total.

/// Invalid proportion inputs.
#[derive(Debug, PartialEq, Eq)]
pub enum RatioError {
    /// Total denominator is zero.
    ZeroTotal,
    /// Input values collectively exceed the denominator.
    Excess,
}
/// Computes each share in floor basis points (10,000 per whole).
///
/// # Errors
/// Rejects zero total and values whose checked sum exceeds the total.
pub fn ratio_basis_points(values: &[u64], total: u64) -> Result<Vec<u16>, RatioError> {
    if total == 0 {
        return Err(RatioError::ZeroTotal);
    }
    let sum = values.iter().try_fold(0_u64, |sum, &v| {
        sum.checked_add(v).ok_or(RatioError::Excess)
    })?;
    if sum > total {
        return Err(RatioError::Excess);
    }
    values
        .iter()
        .map(|&value| {
            let numerator = u128::from(value)
                .checked_mul(10_000)
                .ok_or(RatioError::Excess)?;
            let share = numerator
                .checked_div(u128::from(total))
                .ok_or(RatioError::ZeroTotal)?;
            u16::try_from(share).map_err(|_| RatioError::Excess)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_each_fraction() {
        assert_eq!(ratio_basis_points(&[1, 2], 3), Ok(vec![3333, 6666]));
    }

    #[test]
    fn supports_maximum_total() {
        assert_eq!(
            ratio_basis_points(&[u64::MAX, 0], u64::MAX),
            Ok(vec![10_000, 0])
        );
    }

    #[test]
    fn rejects_zero_and_excess_total() {
        assert_eq!(ratio_basis_points(&[], 0), Err(RatioError::ZeroTotal));
        assert_eq!(
            ratio_basis_points(&[u64::MAX, 1], u64::MAX),
            Err(RatioError::Excess)
        );
        assert_eq!(ratio_basis_points(&[3], 2), Err(RatioError::Excess));
    }
}
