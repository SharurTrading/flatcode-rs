//! Latest records with conflict quarantine.

use crate::{conflicting_revisions::conflicting_revisions, latest_by_key::latest_by_key};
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
