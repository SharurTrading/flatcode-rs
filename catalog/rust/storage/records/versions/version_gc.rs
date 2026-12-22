//! Plan which old record versions a retention policy may delete.

/// Return the indexes of versions that may be deleted, ascending.
///
/// `versions` holds `(key, version, tick)` triples grouped by
/// consecutive equal keys, versions ascending within each group (the
/// natural output of sorting by key then version). Unsorted input is
/// taken as given: grouping is by consecutive equal keys only, and
/// "newest" means latest in its group.
///
/// Within each key group a version is kept when it is among the newest
/// `keep_last` versions or its tick is at or after `keep_after_tick`
/// (so `keep_after_tick == 0` keeps everything by tick). The single
/// newest version of each key is never deleted: `keep_last` has an
/// effective minimum of 1.
#[must_use]
pub fn versions_to_delete<K: Eq>(
    versions: &[(K, u64, u64)],
    keep_last: usize,
    keep_after_tick: u64,
) -> Vec<usize> {
    let keep_last = keep_last.max(1);
    let mut deletable = Vec::new();
    let mut group_start = 0_usize;
    while group_start < versions.len() {
        let mut group_end = group_start.saturating_add(1);
        while let Some(next) = versions.get(group_end) {
            if next.0 != versions[group_start].0 {
                break;
            }
            group_end = group_end.saturating_add(1);
        }
        let first_kept_by_count = group_end.saturating_sub(keep_last);
        for index in group_start..group_end {
            let kept_by_tick = versions
                .get(index)
                .is_some_and(|(_, _, tick)| *tick >= keep_after_tick);
            if index < first_kept_by_count && !kept_by_tick {
                deletable.push(index);
            }
        }
        group_start = group_end;
    }
    deletable
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_key_groups_each_keep_their_newest() {
        let versions = [
            ("a", 1_u64, 10_u64),
            ("a", 2, 20),
            ("a", 3, 30),
            ("b", 1, 15),
            ("b", 2, 25),
        ];
        assert_eq!(versions_to_delete(&versions, 1, u64::MAX), [0, 1, 3]);
        assert_eq!(versions_to_delete(&versions, 2, u64::MAX), [0]);
    }

    #[test]
    fn keep_last_zero_still_keeps_each_newest_version() {
        let versions = [("a", 1_u64, 1_u64), ("a", 2, 2), ("b", 1, 3)];
        assert_eq!(versions_to_delete(&versions, 0, u64::MAX), [0]);
    }

    #[test]
    fn recent_tick_rescues_an_otherwise_deletable_version() {
        let versions = [
            ("a", 1_u64, 10_u64),
            ("a", 2, 90),
            ("a", 3, 20),
            ("a", 4, 30),
        ];
        // Index 1 is old by count but its tick 90 >= 50 rescues it.
        assert_eq!(versions_to_delete(&versions, 1, 50), [0, 2]);
    }

    #[test]
    fn keep_after_tick_zero_keeps_everything() {
        let versions = [("a", 1_u64, 0_u64), ("a", 2, 0), ("b", 1, 0)];
        assert_eq!(versions_to_delete(&versions, 1, 0), Vec::<usize>::new());
    }

    #[test]
    fn empty_input_deletes_nothing() {
        let versions: [(&str, u64, u64); 0] = [];
        assert_eq!(versions_to_delete(&versions, 3, 0), Vec::<usize>::new());
    }

    #[test]
    fn single_version_per_key_is_never_deleted() {
        let versions = [("a", 1_u64, 1_u64), ("b", 1, 1), ("c", 1, 1)];
        assert_eq!(
            versions_to_delete(&versions, 0, u64::MAX),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn keep_last_covering_the_group_deletes_nothing() {
        let versions = [("a", 1_u64, 1_u64), ("a", 2, 2)];
        assert_eq!(
            versions_to_delete(&versions, usize::MAX, u64::MAX),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn non_consecutive_equal_keys_form_separate_groups() {
        // Documented as-given grouping: the second "a" run is its own
        // group, so its only version counts as that group's newest.
        let versions = [("a", 1_u64, 1_u64), ("b", 1, 1), ("a", 2, 2)];
        assert_eq!(
            versions_to_delete(&versions, 1, u64::MAX),
            Vec::<usize>::new()
        );
    }
}
