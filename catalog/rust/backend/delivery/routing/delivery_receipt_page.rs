//! Validate partial delivery receipts and preserve original retry order.
use std::collections::BTreeSet;

/// Returns unacknowledged identities in original send order.
/// Returns `None` for duplicate sent identities, duplicate receipts, or a
/// receipt for an identity outside this batch.
#[must_use]
pub fn delivery_receipt_page<'a, K: Ord>(ids: &'a [K], receipts: &[K]) -> Option<Vec<&'a K>> {
    let sent: BTreeSet<_> = ids.iter().collect();
    let acknowledged: BTreeSet<_> = receipts.iter().collect();
    if sent.len() != ids.len()
        || acknowledged.len() != receipts.len()
        || !acknowledged.is_subset(&sent)
    {
        return None;
    }
    Some(
        ids.iter()
            .filter(|id| !acknowledged.contains(*id))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_receipts_retry_remaining_in_original_order() {
        assert_eq!(
            delivery_receipt_page(&[4, 2, 3, 1], &[3, 4]),
            Some(vec![&2, &1])
        );
    }
    #[test]
    fn complete_and_empty_receipts_have_expected_retry_sets() {
        assert_eq!(delivery_receipt_page(&[1, 2], &[2, 1]), Some(vec![]));
        assert_eq!(delivery_receipt_page(&[2, 1], &[]), Some(vec![&2, &1]));
        assert_eq!(delivery_receipt_page::<u8>(&[], &[]), Some(vec![]));
    }
    #[test]
    fn rejects_unknown_or_duplicate_identity() {
        assert_eq!(delivery_receipt_page(&[1, 2], &[3]), None);
        assert_eq!(delivery_receipt_page(&[1, 2], &[1, 1]), None);
        assert_eq!(delivery_receipt_page(&[1, 1], &[1]), None);
    }
}
