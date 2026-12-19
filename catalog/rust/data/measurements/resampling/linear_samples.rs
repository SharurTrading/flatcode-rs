//! Bounded linear interpolation of unsigned series.

/// Invalid source order or unrepresentable interpolation.
#[derive(Debug, PartialEq, Eq)]
pub enum InterpolationError {
    /// Observation times are not strictly increasing.
    Order,
    /// Interpolation arithmetic failed.
    Arithmetic,
}
/// Returns exact readings or floor interpolants within permitted gaps.
///
/// # Errors
/// Reports invalid observation order or arithmetic failure.
pub fn linear_samples(
    samples: &[(u64, u64)],
    queries: &[u64],
    max_gap: u64,
) -> Result<Vec<Option<u64>>, InterpolationError> {
    if samples.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return Err(InterpolationError::Order);
    }
    queries
        .iter()
        .map(|&query| {
            let index = samples.partition_point(|&(tick, _)| tick < query);
            let Some(&(end, right)) = samples.get(index) else {
                return Ok(None);
            };
            if end == query {
                return Ok(Some(right));
            }
            let Some(&(start, left)) = index.checked_sub(1).and_then(|prior| samples.get(prior))
            else {
                return Ok(None);
            };
            let span = end.saturating_sub(start);
            if span > max_gap {
                return Ok(None);
            }
            let elapsed = query.saturating_sub(start);
            let left_weight = u128::from(span.saturating_sub(elapsed));
            let right_weight = u128::from(elapsed);
            let numerator = u128::from(left)
                .checked_mul(left_weight)
                .and_then(|first| {
                    u128::from(right)
                        .checked_mul(right_weight)
                        .and_then(|second| first.checked_add(second))
                })
                .ok_or(InterpolationError::Arithmetic)?;
            let value = numerator
                .checked_div(u128::from(span))
                .ok_or(InterpolationError::Arithmetic)?;
            Ok(Some(
                u64::try_from(value).map_err(|_| InterpolationError::Arithmetic)?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_rising_and_falling_values() {
        assert_eq!(
            linear_samples(&[(2, 0), (4, 5), (6, 2)], &[3, 5, 2, 6], 2),
            Ok(vec![Some(2), Some(3), Some(0), Some(2)])
        );
    }

    #[test]
    fn exact_values_survive_gap_limit_and_no_extrapolation() {
        assert_eq!(
            linear_samples(&[(2, 8), (20, 9)], &[1, 2, 10, 20, 21], 3),
            Ok(vec![None, Some(8), None, Some(9), None])
        );
    }

    #[test]
    fn rejects_duplicate_ticks() {
        assert_eq!(
            linear_samples(&[(1, 2), (1, 3)], &[], 0),
            Err(InterpolationError::Order)
        );
    }

    #[test]
    fn maximum_values_do_not_overflow() {
        assert_eq!(
            linear_samples(&[(0, u64::MAX), (u64::MAX, u64::MAX)], &[1], u64::MAX),
            Ok(vec![Some(u64::MAX)])
        );
    }

    #[test]
    fn integer_interpolants_are_between_endpoints_and_monotonic_for_small_values() {
        for first in 0..=5_u64 {
            for second in 0..=5_u64 {
                let samples = linear_samples(&[(0, first), (5, second)], &[0, 1, 2, 3, 4, 5], 5)
                    .expect("ordered observations");
                let readings: Vec<_> = samples
                    .into_iter()
                    .map(|value| value.expect("inside interval"))
                    .collect();
                assert_eq!(readings.first(), Some(&first));
                assert_eq!(readings.last(), Some(&second));
                assert!(
                    readings
                        .iter()
                        .all(|value| (first.min(second)..=first.max(second)).contains(value))
                );
                assert!(readings.windows(2).all(|pair| if first <= second {
                    pair[0] <= pair[1]
                } else {
                    pair[0] >= pair[1]
                }));
            }
        }
    }
}
