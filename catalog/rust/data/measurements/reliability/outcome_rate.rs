//! Combine request success counts before computing rates.

/// Count or rate arithmetic exceeded supported range.
#[derive(Debug, PartialEq, Eq)]
pub struct RateOverflow;
/// Returns floor basis-point success rate from independent (success, failure) counts.
///
/// # Errors
/// Reports arithmetic overflow.
pub fn outcome_rate(sources: &[(u64, u64)]) -> Result<Option<u16>, RateOverflow> {
    let (success, total) =
        sources
            .iter()
            .try_fold((0_u128, 0_u128), |(success, total), &(good, bad)| {
                let success = success.checked_add(u128::from(good)).ok_or(RateOverflow)?;
                let total = total
                    .checked_add(u128::from(good))
                    .and_then(|sum| sum.checked_add(u128::from(bad)))
                    .ok_or(RateOverflow)?;
                Ok((success, total))
            })?;
    if total == 0 {
        return Ok(None);
    }
    let scaled = success
        .checked_mul(10_000)
        .ok_or(RateOverflow)?
        .checked_div(total)
        .ok_or(RateOverflow)?;
    Ok(Some(u16::try_from(scaled).map_err(|_| RateOverflow)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_rate_by_traffic_instead_of_source_count() {
        assert_eq!(outcome_rate(&[(1, 0), (1, 2)]), Ok(Some(5000)));
    }

    #[test]
    fn allows_maximum_counts_in_both_categories() {
        assert_eq!(outcome_rate(&[(u64::MAX, u64::MAX)]), Ok(Some(5000)));
    }

    #[test]
    fn zero_observations_are_absent() {
        assert_eq!(outcome_rate(&[(0, 0)]), Ok(None));
    }
}
