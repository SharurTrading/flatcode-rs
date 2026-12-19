//! Determine an inclusive safe-to-prune position across required replicas.
use std::collections::{BTreeMap, BTreeSet};

/// Returns the lowest acknowledged revision of all required replicas.
/// No required replicas permits pruning through head. Unknown required
/// acknowledgements or acknowledgements beyond head return `None`.
#[must_use]
pub fn replica_watermark<R: Ord>(
    required: &BTreeSet<R>,
    acknowledged: &BTreeMap<R, u64>,
    head: u64,
) -> Option<u64> {
    required.iter().try_fold(head, |watermark, replica| {
        let revision = *acknowledged.get(replica)?;
        (revision <= head).then_some(watermark.min(revision))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slowest_required_replica_controls_watermark() {
        let required = BTreeSet::from(["a", "b"]);
        let acknowledgements = BTreeMap::from([("a", 3), ("b", 5), ("other", 0)]);
        assert_eq!(replica_watermark(&required, &acknowledgements, 8), Some(3));
    }
    #[test]
    fn no_required_replica_allows_head_and_zero_acknowledgement_is_valid() {
        assert_eq!(
            replica_watermark::<u8>(&BTreeSet::new(), &BTreeMap::new(), u64::MAX),
            Some(u64::MAX)
        );
        assert_eq!(
            replica_watermark(&BTreeSet::from(["a"]), &BTreeMap::from([("a", 0)]), 9),
            Some(0)
        );
    }
    #[test]
    fn missing_or_future_acknowledgement_prevents_pruning() {
        let required = BTreeSet::from(["a", "b"]);
        assert_eq!(
            replica_watermark(&required, &BTreeMap::from([("a", 3)]), 9),
            None
        );
        assert_eq!(
            replica_watermark(&required, &BTreeMap::from([("a", 3), ("b", 10)]), 9),
            None
        );
    }
}
