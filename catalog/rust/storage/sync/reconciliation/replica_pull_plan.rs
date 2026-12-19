//! Select replay versus snapshot recovery from retained stream positions.
use std::ops::RangeInclusive;

/// A recovery choice for an authoritative revision stream.
#[derive(Debug, PartialEq, Eq)]
pub enum PullPlan {
    /// Consumer is at source head.
    Current,
    /// Inclusive range of missing authoritative revisions.
    Replay(RangeInclusive<u64>),
    /// History needed by the consumer was pruned.
    Snapshot,
}

/// Returns a plan assuming all revisions from `first_retained` through
/// `head` are available. `None` indicates inconsistent metadata or a cursor
/// ahead of source head.
#[must_use]
pub fn replica_pull_plan(cursor: u64, first_retained: u64, head: u64) -> Option<PullPlan> {
    if first_retained > head || cursor > head {
        return None;
    }
    if cursor == head {
        return Some(PullPlan::Current);
    }
    let next = cursor.checked_add(1)?;
    if next < first_retained {
        Some(PullPlan::Snapshot)
    } else {
        Some(PullPlan::Replay(next..=head))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replays_when_next_revision_is_first_retained() {
        assert_eq!(replica_pull_plan(4, 5, 9), Some(PullPlan::Replay(5..=9)));
    }
    #[test]
    fn pruned_gap_requires_snapshot_and_current_needs_no_replay() {
        assert_eq!(replica_pull_plan(3, 5, 9), Some(PullPlan::Snapshot));
        assert_eq!(
            replica_pull_plan(u64::MAX, 1, u64::MAX),
            Some(PullPlan::Current)
        );
    }
    #[test]
    fn rejects_future_cursor_and_invalid_retention() {
        assert_eq!(replica_pull_plan(10, 5, 9), None);
        assert_eq!(replica_pull_plan(4, 10, 9), None);
    }
}
