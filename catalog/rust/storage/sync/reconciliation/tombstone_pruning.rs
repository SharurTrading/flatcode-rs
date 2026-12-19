//! Prune deletion markers after every configured replica has applied them.
use crate::replica_watermark::replica_watermark;
use std::collections::{BTreeMap, BTreeSet};

/// Removes tombstone keys whose revisions are at or below the safe watermark.
/// Returns `None` and preserves markers when replica metadata or tombstone
/// revisions are inconsistent with the authoritative head.
pub fn tombstone_pruning<K: Ord, R: Ord>(
    tombstones: &mut BTreeMap<K, u64>,
    required: &BTreeSet<R>,
    acknowledged: &BTreeMap<R, u64>,
    head: u64,
) -> Option<Vec<K>> {
    let watermark = replica_watermark(required, acknowledged, head)?;
    if tombstones.values().any(|revision| *revision > head) {
        return None;
    }
    Some(
        tombstones
            .extract_if(.., |_, revision| *revision <= watermark)
            .map(|(key, _)| key)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deletes_markers_only_through_slowest_replica() {
        let mut markers = BTreeMap::from([("a", 2), ("b", 4), ("c", 5)]);
        let required = BTreeSet::from(["x", "y"]);
        assert_eq!(
            tombstone_pruning(
                &mut markers,
                &required,
                &BTreeMap::from([("x", 4), ("y", 5)]),
                5
            ),
            Some(vec!["a", "b"])
        );
        assert_eq!(markers, BTreeMap::from([("c", 5)]));
    }
    #[test]
    fn marker_at_zero_is_eligible_at_zero() {
        let mut markers = BTreeMap::from([("a", 0)]);
        assert_eq!(
            tombstone_pruning::<_, u8>(&mut markers, &BTreeSet::new(), &BTreeMap::new(), 0),
            Some(vec!["a"])
        );
    }
    #[test]
    fn missing_replica_or_future_marker_preserves_all_tombstones() {
        let mut markers = BTreeMap::from([("a", 1), ("b", 6)]);
        assert_eq!(
            tombstone_pruning(&mut markers, &BTreeSet::from(["x"]), &BTreeMap::new(), 6),
            None
        );
        assert_eq!(
            tombstone_pruning(
                &mut markers,
                &BTreeSet::from(["x"]),
                &BTreeMap::from([("x", 5)]),
                5
            ),
            None
        );
        assert_eq!(markers, BTreeMap::from([("a", 1), ("b", 6)]));
    }
}
