//! Point in time record snapshot.

use std::collections::BTreeMap;
/// Recover the most recent revision per key at or before a cutoff.
/// Compare revisions using the caller order and prefer later occurrences on ties. Exclude future records entirely.
#[must_use]
pub fn revision_as_of<'a, T, K: Ord, R: Ord>(
    rows: &'a [T],
    key: impl Fn(&'a T) -> K,
    revision: impl Fn(&'a T) -> R,
    cutoff: &R,
) -> BTreeMap<K, &'a T> {
    let mut winners = BTreeMap::<K, (R, &T)>::new();
    for row in rows {
        let version = revision(row);
        if version > *cutoff {
            continue;
        }
        let id = key(row);
        if winners.get(&id).is_none_or(|(old, _)| version >= *old) {
            winners.insert(id, (version, row));
        }
    }
    winners.into_iter().map(|(k, (_, row))| (k, row)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_cutoff_uses_the_last_tied_row_even_with_later_revisions() {
        let rows = [(1, 4), (2, 6), (1, 5), (1, 4), (1, 2)];
        let snapshot = revision_as_of(&rows, |r| r.0, |r| r.1, &4);
        assert_eq!(snapshot.len(), 1);
        assert!(std::ptr::eq(snapshot[&1], std::ptr::from_ref(&rows[3])));
    }

    #[test]
    fn cutoff_before_all_versions_yields_no_rows() {
        assert_eq!(revision_as_of(&[7, 8], |r| *r, |r| *r, &6), BTreeMap::new());
    }
}
