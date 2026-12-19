//! Select a recoverable snapshot from retained event offsets.
/// Returns an input index of the newest usable snapshot. A snapshot cursor
/// must be at least the first retained offset and at most the exclusive head;
/// equal cursors use input order. Invalid retention bounds yield `None`.
#[must_use]
pub fn snapshot_replay_choice(snapshots: &[u64], first_retained: u64, head: u64) -> Option<usize> {
    if first_retained > head {
        return None;
    }
    snapshots
        .iter()
        .enumerate()
        .filter(|(_, offset)| (first_retained..=head).contains(*offset))
        .min_by_key(|(_, offset)| std::cmp::Reverse(**offset))
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chooses_newest_recoverable_snapshot_regardless_of_order() {
        assert_eq!(snapshot_replay_choice(&[4, 8, 6, 12], 5, 10), Some(1));
    }
    #[test]
    fn exact_head_snapshot_is_usable_and_ties_keep_first() {
        assert_eq!(
            snapshot_replay_choice(&[u64::MAX, u64::MAX], u64::MAX, u64::MAX),
            Some(0)
        );
    }
    #[test]
    fn rejects_unrecoverable_snapshots_and_inconsistent_bounds() {
        assert_eq!(snapshot_replay_choice(&[3, 12], 5, 10), None);
        assert_eq!(snapshot_replay_choice(&[5], 10, 5), None);
        assert_eq!(snapshot_replay_choice(&[], 0, 0), None);
    }
}
