//! Deadline outcomes including pending requests.

use crate::paired_latency::{LatencyPairError, paired_latency};
/// Disjoint counts of all observed requests.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DeadlineOutcomes {
    /// Completed within allowed duration.
    pub on_time: usize,
    /// Completed after allowed duration.
    pub late: usize,
    /// Pending within allowed duration.
    pub pending: usize,
    /// Pending after allowed duration.
    pub overdue: usize,
}
/// Invalid report input.
#[derive(Debug, PartialEq, Eq)]
pub enum DeadlineAuditError {
    /// Event occurs after observation time.
    FutureEvent,
    /// Start and completion pairing failed.
    Pair(LatencyPairError),
}
/// Counts deadline outcomes as of a specified observation time.
///
/// # Errors
/// Rejects future events and invalid request pairing.
pub fn deadline_outcomes<K: Ord + Clone>(
    starts: &[(K, u64)],
    completions: &[(K, u64)],
    observed_at: u64,
    max_duration: u64,
) -> Result<DeadlineOutcomes, DeadlineAuditError> {
    if starts
        .iter()
        .chain(completions)
        .any(|(_, tick)| *tick > observed_at)
    {
        return Err(DeadlineAuditError::FutureEvent);
    }
    let pairs = paired_latency(starts, completions).map_err(DeadlineAuditError::Pair)?;
    let mut counts = DeadlineOutcomes::default();
    for duration in pairs.completed.into_values() {
        if duration <= max_duration {
            counts.on_time = counts.on_time.saturating_add(1);
        } else {
            counts.late = counts.late.saturating_add(1);
        }
    }
    for start in pairs.pending.into_values() {
        if observed_at.saturating_sub(start) <= max_duration {
            counts.pending = counts.pending.saturating_add(1);
        } else {
            counts.overdue = counts.overdue.saturating_add(1);
        }
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_requests_at_exact_deadline() {
        assert_eq!(
            deadline_outcomes(&[(1, 0), (2, 0), (3, 7), (4, 0)], &[(1, 3), (2, 4)], 10, 3),
            Ok(DeadlineOutcomes {
                on_time: 1,
                late: 1,
                pending: 1,
                overdue: 1
            })
        );
    }

    #[test]
    fn rejects_future_events() {
        assert_eq!(
            deadline_outcomes(&[(1, 3)], &[], 2, 1),
            Err(DeadlineAuditError::FutureEvent)
        );
    }

    #[test]
    fn invalid_pairing_propagates() {
        assert_eq!(
            deadline_outcomes(&[], &[(1, 0)], 1, 1),
            Err(DeadlineAuditError::Pair(LatencyPairError::Completion(0)))
        );
    }
}
