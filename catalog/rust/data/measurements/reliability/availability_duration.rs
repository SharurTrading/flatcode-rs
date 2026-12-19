//! Availability measured from ordered state changes.

/// State observed at a timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationState {
    /// Service known available.
    Up,
    /// Service known unavailable.
    Down,
    /// Availability unknown.
    Unknown,
}
/// Durations in caller tick units.
#[derive(Debug, PartialEq, Eq)]
pub struct AvailabilityDuration {
    /// Available duration.
    pub up: u64,
    /// Unavailable duration.
    pub down: u64,
    /// Unknown duration.
    pub unknown: u64,
}
/// Invalid state timeline.
#[derive(Debug, PartialEq, Eq)]
pub enum StateDurationError {
    /// Reversed report span.
    Span,
    /// Duplicate or decreasing event time.
    Order,
    /// Duration arithmetic failed.
    Overflow,
}
/// Measures availability within the half-open requested span.
///
/// # Errors
/// Rejects reversed span, invalid ordering and arithmetic overflow.
pub fn availability_duration(
    changes: &[(u64, ObservationState)],
    start: u64,
    end: u64,
) -> Result<AvailabilityDuration, StateDurationError> {
    let total = end.checked_sub(start).ok_or(StateDurationError::Span)?;
    if changes.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return Err(StateDurationError::Order);
    }
    let mut result = AvailabilityDuration {
        up: 0,
        down: 0,
        unknown: total,
    };
    for (position, &(tick, state)) in changes.iter().enumerate() {
        let next = changes
            .get(position.saturating_add(1))
            .map_or(end, |&(next, _)| next);
        let duration = next.min(end).saturating_sub(start.max(tick));
        match state {
            ObservationState::Up => {
                result.up = result
                    .up
                    .checked_add(duration)
                    .ok_or(StateDurationError::Overflow)?;
            }
            ObservationState::Down => {
                result.down = result
                    .down
                    .checked_add(duration)
                    .ok_or(StateDurationError::Overflow)?;
            }
            ObservationState::Unknown => continue,
        }
        result.unknown = result
            .unknown
            .checked_sub(duration)
            .ok_or(StateDurationError::Overflow)?;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ObservationState::{Down, Unknown, Up};

    #[test]
    fn distinguishes_initial_unknown_explicit_unknown_and_down() {
        assert_eq!(
            availability_duration(&[(2, Up), (4, Down), (7, Unknown), (8, Up)], 0, 10),
            Ok(AvailabilityDuration {
                up: 4,
                down: 3,
                unknown: 3
            })
        );
    }

    #[test]
    fn state_before_span_applies_at_start() {
        assert_eq!(
            availability_duration(&[(0, Down), (3, Up)], 1, 3),
            Ok(AvailabilityDuration {
                up: 0,
                down: 2,
                unknown: 0
            })
        );
    }

    #[test]
    fn rejects_bad_span_and_time_order() {
        assert_eq!(
            availability_duration(&[], 2, 1),
            Err(StateDurationError::Span)
        );
        assert_eq!(
            availability_duration(&[(1, Up), (1, Down)], 0, 4),
            Err(StateDurationError::Order)
        );
    }
}
