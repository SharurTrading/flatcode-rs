//! Identify divergent record revisions between version summaries.
use std::collections::BTreeMap;

/// Returns (keys local needs, keys remote needs), each in ascending key order.
/// Equal revisions imply equal state, including explicit deletion markers.
#[must_use]
pub fn record_revision_delta<'a, K: Ord>(
    local: &'a BTreeMap<K, u64>,
    remote: &'a BTreeMap<K, u64>,
) -> (Vec<&'a K>, Vec<&'a K>) {
    let pull = remote
        .iter()
        .filter_map(|(key, revision)| {
            local
                .get(key)
                .is_none_or(|local| local < revision)
                .then_some(key)
        })
        .collect();
    let push = local
        .iter()
        .filter_map(|(key, revision)| {
            remote
                .get(key)
                .is_none_or(|remote| remote < revision)
                .then_some(key)
        })
        .collect();
    (pull, push)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_missing_and_older_keys_in_each_direction() {
        let local = BTreeMap::from([("a", 1), ("b", 8), ("c", 2)]);
        let remote = BTreeMap::from([("a", 2), ("b", 5), ("d", 0)]);
        assert_eq!(
            record_revision_delta(&local, &remote),
            (vec![&"a", &"d"], vec![&"b", &"c"])
        );
    }
    #[test]
    fn matching_revisions_require_no_transfers() {
        let records = BTreeMap::from([("a", u64::MAX)]);
        assert_eq!(record_revision_delta(&records, &records), (vec![], vec![]));
    }
    #[test]
    fn absent_zero_revision_is_distinguished_from_present_zero() {
        let records = BTreeMap::from([("a", 0)]);
        assert_eq!(
            record_revision_delta(&records, &BTreeMap::new()),
            (vec![], vec![&"a"])
        );
    }
}
