//! Keep only the last event per key (log compaction index selection).

use std::collections::HashMap;
use std::hash::Hash;

/// Return the indexes of the last occurrence of each key in `events`,
/// in original order.
///
/// Two passes: first record the final index per key, then keep the
/// indexes that are final for their key. Runs in O(n) time and O(distinct
/// keys) space. The dropped count is `events.len()` minus the returned
/// length.
#[must_use]
pub fn compact_indexes<T, K: Eq + Hash>(events: &[T], key_of: impl Fn(&T) -> K) -> Vec<usize> {
    let mut last_index: HashMap<K, usize> = HashMap::with_capacity(events.len());
    for (index, event) in events.iter().enumerate() {
        last_index.insert(key_of(event), index);
    }
    let mut kept = Vec::with_capacity(last_index.len());
    for (index, event) in events.iter().enumerate() {
        if last_index.get(&key_of(event)) == Some(&index) {
            kept.push(index);
        }
    }
    kept
}

/// Return clones of the last event per key, in original order; the
/// selection matches [`compact_indexes`].
#[must_use]
pub fn compact_by_key<T: Clone, K: Eq + Hash>(events: &[T], key_of: impl Fn(&T) -> K) -> Vec<T> {
    compact_indexes(events, key_of)
        .into_iter()
        .filter_map(|index| events.get(index).cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleaved_keys_keep_last_occurrence_each() {
        let events = [("a", 1), ("b", 2), ("a", 3), ("c", 4), ("b", 5)];
        assert_eq!(compact_indexes(&events, |event| event.0), [2, 3, 4]);
        assert_eq!(
            compact_by_key(&events, |event| event.0),
            [("a", 3), ("c", 4), ("b", 5)]
        );
    }

    #[test]
    fn all_same_key_keeps_only_the_final_event() {
        let events = [10_u32, 20, 30, 40];
        assert_eq!(compact_indexes(&events, |_| "only"), [3]);
        assert_eq!(compact_by_key(&events, |_| "only"), [40]);
    }

    #[test]
    fn empty_input_keeps_nothing() {
        let events: [u32; 0] = [];
        assert_eq!(
            compact_indexes(&events, |event| *event),
            Vec::<usize>::new()
        );
        assert_eq!(compact_by_key(&events, |event| *event), Vec::<u32>::new());
    }

    #[test]
    fn distinct_keys_keep_every_event_in_order() {
        let events = ["x", "y", "z"];
        assert_eq!(compact_indexes(&events, |event| *event), [0, 1, 2]);
    }

    #[test]
    fn order_follows_last_occurrence_not_first() {
        // Key "b" first appears before "a", but its last occurrence is
        // after "a"'s, so "a" precedes "b" in the compacted output.
        let events = [("b", 1), ("a", 2), ("b", 3)];
        assert_eq!(compact_indexes(&events, |event| event.0), [1, 2]);
    }

    #[test]
    fn dropped_count_is_input_minus_kept() {
        let events = [1_u32, 1, 2, 1, 2, 3];
        let kept = compact_indexes(&events, |event| *event);
        assert_eq!(kept, [3, 4, 5]);
        assert_eq!(events.len() - kept.len(), 3);
    }

    #[test]
    fn keys_can_be_derived_values() {
        let events = [5_u32, 8, 15, 18, 25];
        assert_eq!(compact_indexes(&events, |event| event % 10), [3, 4]);
    }
}
