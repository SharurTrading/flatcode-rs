//! Availability range under unknown observation time.

use crate::availability_duration::AvailabilityDuration;
/// Durations cannot be represented in the requested calculation.
#[derive(Debug, PartialEq, Eq)]
pub struct BoundsOverflow;
/// Returns inclusive lower and upper bounds in basis points.
///
/// # Errors
/// Reports overflowing duration sum or bounds arithmetic failure.
pub fn availability_bounds(
    duration: &AvailabilityDuration,
) -> Result<Option<(u16, u16)>, BoundsOverflow> {
    let total = duration
        .up
        .checked_add(duration.down)
        .and_then(|sum| sum.checked_add(duration.unknown))
        .ok_or(BoundsOverflow)?;
    if total == 0 {
        return Ok(None);
    }
    let lower = u128::from(duration.up)
        .checked_mul(10_000)
        .ok_or(BoundsOverflow)?
        .checked_div(u128::from(total))
        .ok_or(BoundsOverflow)?;
    let possible = duration
        .up
        .checked_add(duration.unknown)
        .ok_or(BoundsOverflow)?;
    let upper = u128::from(possible)
        .checked_mul(10_000)
        .ok_or(BoundsOverflow)?
        .div_ceil(u128::from(total));
    Ok(Some((
        u16::try_from(lower).map_err(|_| BoundsOverflow)?,
        u16::try_from(upper).map_err(|_| BoundsOverflow)?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::availability_duration::{ObservationState, availability_duration};

    #[test]
    fn bounds_unknown_time_and_rounds_outward() {
        let duration = availability_duration(
            &[(1, ObservationState::Up), (2, ObservationState::Down)],
            0,
            3,
        )
        .expect("valid span");
        assert_eq!(availability_bounds(&duration), Ok(Some((3333, 6667))));
    }

    #[test]
    fn completely_unknown_span_has_full_range() {
        assert_eq!(
            availability_bounds(&AvailabilityDuration {
                up: 0,
                down: 0,
                unknown: 10
            }),
            Ok(Some((0, 10_000)))
        );
    }

    #[test]
    fn rejects_overflow_and_zero_span_is_absent() {
        assert_eq!(
            availability_bounds(&AvailabilityDuration {
                up: u64::MAX,
                down: 1,
                unknown: 0
            }),
            Err(BoundsOverflow)
        );
        assert_eq!(
            availability_bounds(&AvailabilityDuration {
                up: 0,
                down: 0,
                unknown: 0
            }),
            Ok(None)
        );
    }
}
