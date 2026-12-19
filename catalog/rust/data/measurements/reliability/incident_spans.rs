//! Observed downtime episodes in a clipped report span.

use crate::availability_duration::{ObservationState, StateDurationError};
use std::ops::Range;
/// Returns maximal observed downtime ranges.
///
/// # Errors
/// Rejects reversed span or non-increasing state changes.
pub fn incident_spans(
    changes: &[(u64, ObservationState)],
    start: u64,
    end: u64,
) -> Result<Vec<Range<u64>>, StateDurationError> {
    if start > end {
        return Err(StateDurationError::Span);
    }
    if changes.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return Err(StateDurationError::Order);
    }
    let mut ranges: Vec<Range<u64>> = Vec::new();
    for (position, &(tick, state)) in changes.iter().enumerate() {
        if state != ObservationState::Down {
            continue;
        }
        let from = start.max(tick);
        let to = end.min(
            changes
                .get(position.saturating_add(1))
                .map_or(end, |&(next, _)| next),
        );
        if from >= to {
            continue;
        }
        if let Some(previous) = ranges.last_mut().filter(|range| range.end == from) {
            previous.end = to;
        } else {
            ranges.push(from..to);
        }
    }
    Ok(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ObservationState::{Down, Unknown, Up};

    #[test]
    fn merges_repeated_down_and_splits_at_unknown() {
        assert_eq!(
            incident_spans(
                &[(0, Down), (2, Down), (4, Unknown), (5, Down), (9, Up)],
                1,
                8
            ),
            Ok(vec![1..4, 5..8])
        );
    }

    #[test]
    fn closes_open_incident_at_report_end() {
        assert_eq!(
            incident_spans(&[(2, Down)], 0, 4),
            Ok(std::iter::once(2..4).collect())
        );
    }

    #[test]
    fn rejects_unordered_changes() {
        assert_eq!(
            incident_spans(&[(2, Up), (1, Down)], 0, 4),
            Err(StateDurationError::Order)
        );
    }
}
