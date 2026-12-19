//! Keyset scan constrained to a single snapshot revision.
use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::ops::Bound;

/// Returns up to `limit` ascending entries strictly after the cursor key.
/// Returns `None` for a cursor from a different snapshot revision.
#[must_use]
pub fn versioned_scan<'a, K: Ord, V>(
    records: &'a BTreeMap<K, V>,
    revision: u64,
    after: Option<(u64, &K)>,
    limit: NonZeroUsize,
) -> Option<Vec<(&'a K, &'a V)>> {
    let start = match after {
        Some((expected, key)) if expected == revision => Bound::Excluded(key),
        Some(_) => return None,
        None => Bound::Unbounded,
    };
    Some(
        records
            .range((start, Bound::Unbounded))
            .take(limit.get())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scans_next_page_strictly_after_previous_last_key() {
        let records = BTreeMap::from([(1, "a"), (2, "b"), (3, "c")]);
        let first = versioned_scan(&records, 9, None, NonZeroUsize::new(2).expect("positive"));
        assert_eq!(first, Some(vec![(&1, &"a"), (&2, &"b")]));
        assert_eq!(
            versioned_scan(&records, 9, Some((9, &2)), NonZeroUsize::MIN),
            Some(vec![(&3, &"c")])
        );
    }
    #[test]
    fn past_end_returns_empty_page() {
        let records = BTreeMap::from([(1, "a")]);
        assert_eq!(
            versioned_scan(&records, 0, Some((0, &1)), NonZeroUsize::MIN),
            Some(vec![])
        );
    }
    #[test]
    fn rejects_cursor_from_previous_revision() {
        let records = BTreeMap::from([(1, "a")]);
        assert_eq!(
            versioned_scan(&records, 2, Some((1, &1)), NonZeroUsize::MIN),
            None
        );
    }
}
