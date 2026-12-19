//! Validate a replay page before committing any new events.
use std::ops::Range;

/// Returns indexes of the unapplied contiguous suffix. Rejects duplicate or
/// regressing page revisions and gaps among new revisions.
#[must_use]
pub fn replay_prefix(cursor: u64, revisions: &[u64]) -> Option<Range<usize>> {
    if !revisions.is_sorted_by(|left, right| left < right) {
        return None;
    }
    let start = revisions.partition_point(|revision| *revision <= cursor);
    let mut previous = cursor;
    for &revision in revisions.get(start..)? {
        if previous.checked_add(1)? != revision {
            return None;
        }
        previous = revision;
    }
    Some(start..revisions.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_replayed_events_and_accepts_contiguous_suffix() {
        assert_eq!(replay_prefix(5, &[3, 4, 5, 6, 7]), Some(3..5));
    }
    #[test]
    fn already_applied_page_at_maximum_revision_is_empty_suffix() {
        assert_eq!(replay_prefix(u64::MAX, &[u64::MAX]), Some(1..1));
        assert_eq!(replay_prefix(0, &[]), Some(0..0));
    }
    #[test]
    fn rejects_duplicates_regressions_and_new_gaps() {
        assert_eq!(replay_prefix(5, &[4, 4, 6]), None);
        assert_eq!(replay_prefix(5, &[5, 4, 6]), None);
        assert_eq!(replay_prefix(5, &[4, 7]), None);
        assert_eq!(replay_prefix(5, &[6, 8]), None);
    }
}
