//! Latest records with conflict quarantine.

use self::{conflicting_revisions::conflicting_revisions, latest_by_key::latest_by_key};
use std::collections::{BTreeMap, BTreeSet};

/// Partitions keys between unambiguous latest records and disputed keys.
///
/// For each key, only the greatest revision determines the outcome. If its
/// payloads agree, the map contains a reference to the earliest input record
/// at that revision. Otherwise the key belongs to the set, without a fallback
/// to an earlier revision. Both collections are ordered by key.
///
/// The projections must return stable values throughout the call. Keys and
/// revisions follow `Ord`, and the caller defines payload equality using `Eq`.
/// Empty input returns two empty collections.
#[must_use]
pub fn latest_consensus<'a, T, K: Ord, R: Ord, V: Eq>(
    items: &'a [T],
    key: impl Fn(&'a T) -> K,
    revision: impl Fn(&'a T) -> R,
    payload: impl Fn(&'a T) -> V,
) -> (BTreeMap<K, &'a T>, BTreeSet<K>) {
    let mut latest = latest_by_key(items, &key, &revision);
    let conflicts = conflicting_revisions(items, key, &revision, payload);
    let mut disputed = BTreeSet::new();
    for ((key, conflicting_revision), _) in conflicts {
        if latest
            .get(&key)
            .is_some_and(|record| revision(record) == conflicting_revision)
        {
            latest.remove(&key);
            disputed.insert(key);
        }
    }
    (latest, disputed)
}

pub mod conflicting_revisions {
    //! Divergent equal revisions.

    use std::collections::BTreeMap;
    /// Find repeated key and revision pairs whose payloads differ and return all affected positions.
    /// Positions are zero based. The caller defines payload equality. Harmless replays produce no conflict.
    #[must_use]
    pub fn conflicting_revisions<'a, T, K: Ord, R: Ord, V: Eq>(
        items: &'a [T],
        key: impl Fn(&'a T) -> K,
        revision: impl Fn(&'a T) -> R,
        payload: impl Fn(&'a T) -> V,
    ) -> BTreeMap<(K, R), Vec<usize>> {
        let mut groups = BTreeMap::<_, Vec<usize>>::new();
        for (position, item) in items.iter().enumerate() {
            groups
                .entry((key(item), revision(item)))
                .or_default()
                .push(position);
        }
        groups.retain(|_, positions| {
            let Some((&first, rest)) = positions.split_first() else {
                return false;
            };
            let initial = payload(&items[first]);
            rest.iter().any(|&index| payload(&items[index]) != initial)
        });
        groups
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn includes_all_positions_once_one_payload_diverges() {
            let rows = [
                (1, 2, "a"),
                (1, 2, "a"),
                (2, 2, "b"),
                (1, 3, "b"),
                (1, 2, "b"),
            ];
            assert_eq!(
                conflicting_revisions(&rows, |r| r.0, |r| r.1, |r| r.2),
                BTreeMap::from([((1, 2), vec![0, 1, 4])])
            );
        }

        #[test]
        fn identical_replays_are_harmless() {
            assert_eq!(
                conflicting_revisions(&[7, 7], |_| 0, |_| 2, |r| *r),
                BTreeMap::new()
            );
        }
    }
}

pub mod latest_by_key {
    //! Latest-revision selection by a caller-supplied key.

    use std::collections::{BTreeMap, btree_map::Entry};

    /// Selects a reference to the highest-revision element for each key.
    ///
    /// Revisions are compared using `Ord`. For equal highest revisions, the
    /// earliest input element wins. Both callbacks are called once per element,
    /// key first and revision second, in input order. Map keys are ordered by
    /// `Ord`, and element references borrow directly from the input.
    /// Empty input returns an empty map.
    #[must_use]
    pub fn latest_by_key<'a, T, K: Ord, R: Ord>(
        items: &'a [T],
        mut key: impl FnMut(&'a T) -> K,
        mut revision: impl FnMut(&'a T) -> R,
    ) -> BTreeMap<K, &'a T> {
        let mut latest = BTreeMap::<K, (R, &T)>::new();
        for item in items {
            let item_key = key(item);
            let item_revision = revision(item);
            match latest.entry(item_key) {
                Entry::Vacant(entry) => {
                    entry.insert((item_revision, item));
                }
                Entry::Occupied(mut entry) => {
                    if item_revision > entry.get().0 {
                        entry.insert((item_revision, item));
                    }
                }
            }
        }
        latest
            .into_iter()
            .map(|(key, (_, item))| (key, item))
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::cell::RefCell;

        #[test]
        fn chooses_latest_revision_per_sorted_key_and_first_on_ties() {
            let records = [
                ("b", 2, "old"),
                ("a", 8, "earliest"),
                ("b", 5, "latest"),
                ("a", 3, "older"),
                ("b", 5, "tie"),
                ("a", 8, "tie"),
                ("c", 0, "single"),
            ];
            let calls = RefCell::new(Vec::new());
            let latest = latest_by_key(
                &records,
                |item| {
                    calls.borrow_mut().push(("key", item));
                    item.0
                },
                |item| {
                    calls.borrow_mut().push(("revision", item));
                    item.1
                },
            );
            let expected_calls: Vec<_> = records
                .iter()
                .flat_map(|item| [("key", item), ("revision", item)])
                .collect();
            assert_eq!(*calls.borrow(), expected_calls);
            assert_eq!(latest.keys().copied().collect::<Vec<_>>(), ["a", "b", "c"]);
            assert!(std::ptr::eq(latest["a"], std::ptr::from_ref(&records[1])));
            assert!(std::ptr::eq(latest["b"], std::ptr::from_ref(&records[2])));
            assert!(std::ptr::eq(latest["c"], std::ptr::from_ref(&records[6])));
        }

        #[test]
        fn empty_input_produces_no_latest_records() {
            assert!(latest_by_key(&[] as &[u8], |item| *item, |item| *item).is_empty());
        }

        #[test]
        fn supports_borrowed_key_and_revision_values() {
            let owned = [
                (String::from("key"), String::from("b")),
                (String::from("key"), String::from("c")),
            ];
            let latest = latest_by_key(&owned, |item| item.0.as_str(), |item| item.1.as_str());
            assert_eq!(latest["key"], &owned[1]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_highest_revision_and_orders_unambiguous_records_by_key() {
        let rows = [
            ("b", 2, "old"),
            ("a", 3, "current"),
            ("b", 4, "current"),
            ("a", 1, "old"),
        ];
        let (latest, disputed) = latest_consensus(&rows, |r| r.0, |r| r.1, |r| r.2);
        assert_eq!(
            latest.into_iter().collect::<Vec<_>>(),
            [("a", &rows[1]), ("b", &rows[2])]
        );
        assert!(disputed.is_empty());
    }

    #[test]
    fn accepts_identical_payloads_and_borrows_the_first_winning_record() {
        let rows = [
            (1, 4, "ready", "first arrival"),
            (1, 4, "ready", "second arrival"),
        ];
        let (latest, disputed) = latest_consensus(&rows, |r| r.0, |r| r.1, |r| r.2);
        assert_eq!(latest, BTreeMap::from([(1, &rows[0])]));
        assert!(std::ptr::eq(latest[&1], std::ptr::from_ref(&rows[0])));
        assert!(disputed.is_empty());
    }

    #[test]
    fn reports_divergent_winning_revisions_without_falling_back() {
        let rows = [
            ("c", 3, "a"),
            ("a", 5, "a"),
            ("c", 1, "old"),
            ("b", 2, "current"),
            ("c", 3, "b"),
            ("a", 5, "b"),
            ("a", 5, "a"),
        ];
        let (latest, disputed) = latest_consensus(&rows, |r| r.0, |r| r.1, |r| r.2);
        assert_eq!(latest, BTreeMap::from([("b", &rows[3])]));
        assert_eq!(disputed.into_iter().collect::<Vec<_>>(), ["a", "c"]);
    }

    #[test]
    fn older_conflicts_are_healed_by_an_agreed_latest_revision() {
        let rows = [
            (1, 2, "a"),
            (1, 3, "current"),
            (1, 2, "b"),
            (1, 3, "current"),
        ];
        let (latest, disputed) = latest_consensus(&rows, |r| r.0, |r| r.1, |r| r.2);
        assert_eq!(latest, BTreeMap::from([(1, &rows[1])]));
        assert!(disputed.is_empty());
    }

    #[test]
    fn accepts_borrowed_key_revision_and_payload_projections() {
        let rows = [
            ("one".to_owned(), "a".to_owned(), "old".to_owned()),
            ("one".to_owned(), "c".to_owned(), "new".to_owned()),
        ];
        let (latest, disputed) =
            latest_consensus(&rows, |r| r.0.as_str(), |r| r.1.as_str(), |r| r.2.as_str());
        assert_eq!(latest, BTreeMap::from([("one", &rows[1])]));
        assert!(disputed.is_empty());
    }

    #[test]
    fn empty_input_produces_no_winners_or_disputes() {
        let (latest, disputed) = latest_consensus(&[] as &[u8], |r| *r, |r| *r, |r| *r);
        assert!(latest.is_empty());
        assert!(disputed.is_empty());
    }
}
