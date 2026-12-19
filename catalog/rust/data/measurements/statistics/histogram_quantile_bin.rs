//! Locate the bucket containing a nearest-rank quantile.

/// Bucket containing the requested rank.
#[derive(Debug, PartialEq, Eq)]
pub enum QuantileBin {
    /// Finite inclusive upper bound of the bucket.
    Upper(u64),
    /// Rank belongs to the overflow bucket.
    Overflow,
}
/// Invalid histogram or quantile.
#[derive(Debug, PartialEq, Eq)]
pub enum QuantileError {
    /// Basis points outside 1 through 10,000.
    Rank,
    /// Boundaries or count shape invalid.
    Shape,
    /// Arithmetic failed.
    Arithmetic,
}
/// Finds the bucket containing the nearest-rank quantile; empty distribution is absent.
///
/// # Errors
/// Rejects malformed histogram, invalid quantile and overflow.
pub fn histogram_quantile_bin(
    bounds: &[u64],
    bins: &[u64],
    basis_points: u16,
) -> Result<Option<QuantileBin>, QuantileError> {
    if !(1..=10_000).contains(&basis_points) {
        return Err(QuantileError::Rank);
    }
    if bounds.windows(2).any(|pair| pair[0] >= pair[1])
        || bounds.len().checked_add(1) != Some(bins.len())
    {
        return Err(QuantileError::Shape);
    }
    let count = bins.iter().try_fold(0_u128, |sum, &n| {
        sum.checked_add(u128::from(n))
            .ok_or(QuantileError::Arithmetic)
    })?;
    if count == 0 {
        return Ok(None);
    }
    let rank = count
        .checked_mul(u128::from(basis_points))
        .ok_or(QuantileError::Arithmetic)?
        .div_ceil(10_000);
    let mut cumulative = 0_u128;
    for (index, &n) in bins.iter().enumerate() {
        cumulative = cumulative
            .checked_add(u128::from(n))
            .ok_or(QuantileError::Arithmetic)?;
        if cumulative >= rank {
            return Ok(Some(
                bounds
                    .get(index)
                    .map_or(QuantileBin::Overflow, |&bound| QuantileBin::Upper(bound)),
            ));
        }
    }
    Err(QuantileError::Arithmetic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_exact_boundary_and_overflow_bucket() {
        assert_eq!(
            histogram_quantile_bin(&[5, 10], &[2, 1, 1], 5000),
            Ok(Some(QuantileBin::Upper(5)))
        );
        assert_eq!(
            histogram_quantile_bin(&[5, 10], &[2, 1, 1], 10_000),
            Ok(Some(QuantileBin::Overflow))
        );
    }

    #[test]
    fn empty_histogram_has_no_quantile() {
        assert_eq!(histogram_quantile_bin(&[], &[0], 1), Ok(None));
    }

    #[test]
    fn rejects_invalid_rank_and_shape() {
        assert_eq!(
            histogram_quantile_bin(&[], &[1], 0),
            Err(QuantileError::Rank)
        );
        assert_eq!(
            histogram_quantile_bin(&[1], &[1], 1),
            Err(QuantileError::Shape)
        );
    }
}
