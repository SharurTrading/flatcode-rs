//! Downtime incident profile with observation coverage.

use crate::availability_duration::{
    AvailabilityDuration, ObservationState, StateDurationError, availability_duration,
};
use crate::incident_spans::incident_spans;
/// Report of observed incidents.
#[derive(Debug, PartialEq, Eq)]
pub struct IncidentProfile {
    /// Count of observed downtime episodes.
    pub incidents: usize,
    /// Longest observed episode, absent if none.
    pub longest: Option<u64>,
    /// Complete duration breakdown.
    pub coverage: AvailabilityDuration,
}
/// Summarizes observed downtime and uncertainty.
///
/// # Errors
/// Rejects invalid time spans, ordering or arithmetic failure.
pub fn incident_profile(
    changes: &[(u64, ObservationState)],
    start: u64,
    end: u64,
) -> Result<IncidentProfile, StateDurationError> {
    let coverage = availability_duration(changes, start, end)?;
    let spans = incident_spans(changes, start, end)?;
    let longest = spans
        .iter()
        .map(|span| span.end.saturating_sub(span.start))
        .max();
    Ok(IncidentProfile {
        incidents: spans.len(),
        longest,
        coverage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ObservationState::{Down, Unknown, Up};

    #[test]
    fn reports_two_incidents_and_unknown_coverage() {
        assert_eq!(
            incident_profile(&[(0, Down), (2, Unknown), (4, Down), (8, Up)], 0, 9),
            Ok(IncidentProfile {
                incidents: 2,
                longest: Some(4),
                coverage: AvailabilityDuration {
                    up: 1,
                    down: 6,
                    unknown: 2
                }
            })
        );
    }

    #[test]
    fn no_outage_has_absent_maximum() {
        assert_eq!(
            incident_profile(&[(0, Up)], 0, 4),
            Ok(IncidentProfile {
                incidents: 0,
                longest: None,
                coverage: AvailabilityDuration {
                    up: 4,
                    down: 0,
                    unknown: 0
                }
            })
        );
    }

    #[test]
    fn rejects_invalid_timeline() {
        assert_eq!(
            incident_profile(&[(1, Down), (1, Up)], 0, 2),
            Err(StateDurationError::Order)
        );
    }

    #[test]
    fn incident_duration_matches_coverage_for_small_state_sequences() {
        let states = [Up, Down, Unknown];
        for &first in &states {
            for &second in &states {
                for &third in &states {
                    let changes = [(1, first), (2, second), (4, third)];
                    let profile = incident_profile(&changes, 0, 6).expect("ordered states");
                    let spans = incident_spans(&changes, 0, 6).expect("ordered states");
                    let downtime: u64 = spans
                        .iter()
                        .map(|span| span.end.saturating_sub(span.start))
                        .sum();
                    assert_eq!(profile.coverage.down, downtime);
                    assert_eq!(
                        [
                            profile.coverage.up,
                            profile.coverage.down,
                            profile.coverage.unknown
                        ]
                        .iter()
                        .sum::<u64>(),
                        6
                    );
                    assert_eq!(profile.incidents, spans.len());
                }
            }
        }
    }
}
