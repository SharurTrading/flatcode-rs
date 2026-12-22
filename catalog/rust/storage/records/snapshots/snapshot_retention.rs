//! Select snapshots to delete under newest-plus-periodic retention.

use std::collections::HashSet;

/// Return ids of snapshots to delete, oldest first.
///
/// Input may be unsorted; a copy is sorted by `created_tick` with a
/// stable sort, so on equal ticks the later input entry counts as newer.
/// The newest `keep_newest` snapshots are always kept. Among the rest,
/// when `period_ticks` is nonzero each snapshot falls in bucket
/// `created_tick / period_ticks`; the newest snapshot in each bucket is
/// kept for the `keep_periods` largest bucket indexes present among the
/// rest. A `period_ticks` of zero disables periodic keeping, as does
/// `keep_periods` of zero. Everything not kept is returned.
#[must_use]
pub fn snapshots_to_delete<I: Copy>(
    snapshots: &[(I, u64)],
    keep_newest: usize,
    period_ticks: u64,
    keep_periods: usize,
) -> Vec<I> {
    let mut sorted: Vec<(I, u64)> = snapshots.to_vec();
    sorted.sort_by_key(|&(_, tick)| tick);

    let rest_len = sorted.len().saturating_sub(keep_newest);
    let mut kept_in_rest: HashSet<usize> = HashSet::new();
    if period_ticks > 0 && keep_periods > 0 && rest_len > 0 {
        let mut buckets: Vec<u64> = sorted[..rest_len]
            .iter()
            .map(|&(_, tick)| tick.checked_div(period_ticks).unwrap_or(0))
            .collect();
        buckets.sort_unstable();
        buckets.dedup();
        let kept_buckets: HashSet<u64> = buckets.iter().rev().take(keep_periods).copied().collect();
        let mut seen_buckets: HashSet<u64> = HashSet::new();
        for (position, &(_, tick)) in sorted[..rest_len].iter().enumerate().rev() {
            let bucket = tick.checked_div(period_ticks).unwrap_or(0);
            if kept_buckets.contains(&bucket) && seen_buckets.insert(bucket) {
                kept_in_rest.insert(position);
            }
        }
    }

    sorted[..rest_len]
        .iter()
        .enumerate()
        .filter_map(|(position, &(id, _))| (!kept_in_rest.contains(&position)).then_some(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_deletes_nothing() {
        let snapshots: [(u32, u64); 0] = [];
        assert_eq!(snapshots_to_delete(&snapshots, 1, 10, 2), Vec::<u32>::new());
    }

    #[test]
    fn keeps_newest_and_newest_per_recent_bucket() {
        // Buckets of 10: [0,1]->0, [11,12]->1, [21,22]->2, [31]->3.
        let snapshots = [
            (1_u32, 0_u64),
            (2, 1),
            (3, 11),
            (4, 12),
            (5, 21),
            (6, 22),
            (7, 31),
        ];
        // Keep id 7 as newest; among rest keep newest of buckets 2 and 1
        // (ids 6 and 4); delete the remainder oldest first.
        assert_eq!(snapshots_to_delete(&snapshots, 1, 10, 2), [1, 2, 3, 5]);
    }

    #[test]
    fn unsorted_input_gives_same_result_as_sorted() {
        let snapshots = [
            (6_u32, 22_u64),
            (1, 0),
            (7, 31),
            (3, 11),
            (5, 21),
            (2, 1),
            (4, 12),
        ];
        assert_eq!(snapshots_to_delete(&snapshots, 1, 10, 2), [1, 2, 3, 5]);
    }

    #[test]
    fn zero_period_disables_periodic_keeping() {
        let snapshots = [(1_u32, 0_u64), (2, 10), (3, 20), (4, 30)];
        assert_eq!(snapshots_to_delete(&snapshots, 2, 0, 5), [1, 2]);
    }

    #[test]
    fn zero_keep_periods_keeps_only_newest() {
        let snapshots = [(1_u32, 0_u64), (2, 10), (3, 20)];
        assert_eq!(snapshots_to_delete(&snapshots, 1, 10, 0), [1, 2]);
        assert_eq!(snapshots_to_delete(&snapshots, 0, 10, 0), [1, 2, 3]);
    }

    #[test]
    fn keeping_at_least_as_many_as_exist_deletes_nothing() {
        let snapshots = [(1_u32, 0_u64), (2, 10)];
        assert_eq!(snapshots_to_delete(&snapshots, 2, 10, 1), Vec::<u32>::new());
        assert_eq!(
            snapshots_to_delete(&snapshots, usize::MAX, 10, 1),
            Vec::<u32>::new()
        );
    }

    #[test]
    fn equal_ticks_treat_later_input_as_newer() {
        // Same tick: id 2 follows id 1 in input, so id 2 is the newest.
        let snapshots = [(1_u32, 5_u64), (2, 5), (3, 1)];
        assert_eq!(snapshots_to_delete(&snapshots, 1, 0, 0), [3, 1]);
    }

    #[test]
    fn bucket_boundary_ticks_fall_in_adjacent_buckets() {
        // Ticks 9 and 10 are in buckets 0 and 1 with period 10.
        let snapshots = [(1_u32, 9_u64), (2, 10), (3, 19), (4, 20)];
        // Keep id 4 as newest; among rest keep only bucket 1's newest
        // (id 3) for keep_periods=1, so ids 1 and 2 are deleted.
        assert_eq!(snapshots_to_delete(&snapshots, 1, 10, 1), [1, 2]);
    }
}
