//! Compose receipt validation and count/weight retry batching.
use crate::{
    delivery_batch_prefix::delivery_batch_prefix, delivery_receipt_page::delivery_receipt_page,
};
use std::{
    collections::BTreeMap,
    num::{NonZeroU64, NonZeroUsize},
};

/// Returns identity references for the next retry batch in original send order.
/// Returns `None` for malformed receipts, duplicate identities or an
/// unacknowledged head message that cannot fit into budget.
#[must_use]
pub fn retry_batch_plan<'a, K: Ord>(
    sent: &'a [(K, NonZeroU64)],
    receipts: &[K],
    count: NonZeroUsize,
    budget: NonZeroU64,
) -> Option<Vec<&'a K>> {
    let ids: Vec<_> = sent.iter().map(|(id, _)| id).collect();
    let receipts: Vec<_> = receipts.iter().collect();
    let remaining = delivery_receipt_page(&ids, &receipts)?;
    let costs: BTreeMap<_, _> = sent.iter().map(|(id, cost)| (id, *cost)).collect();
    let weights: Vec<_> = remaining
        .iter()
        .map(|id| costs.get(**id).copied())
        .collect::<Option<_>>()?;
    let length = delivery_batch_prefix(&weights, count, budget)?;
    remaining
        .into_iter()
        .take(length)
        .map(|id| costs.get_key_value(*id).map(|(key, _)| *key))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retries_only_unacknowledged_items_in_order_with_budget() {
        let sent = [
            (1, NonZeroU64::MAX),
            (2, NonZeroU64::MIN),
            (3, NonZeroU64::MIN),
            (4, NonZeroU64::MIN),
        ];
        assert_eq!(
            retry_batch_plan(&sent, &[1, 3], NonZeroUsize::MAX, NonZeroU64::MIN),
            Some(vec![&2])
        );
        assert_eq!(
            retry_batch_plan(&sent, &[1, 3], NonZeroUsize::MAX, NonZeroU64::MAX),
            Some(vec![&2, &4])
        );
    }
    #[test]
    fn complete_receipts_need_no_retry() {
        let sent = [(1, NonZeroU64::MAX)];
        assert_eq!(
            retry_batch_plan(&sent, &[1], NonZeroUsize::MIN, NonZeroU64::MIN),
            Some(vec![])
        );
    }
    #[test]
    fn malformed_receipts_and_oversized_unacknowledged_head_are_rejected() {
        let sent = [(1, NonZeroU64::MAX), (2, NonZeroU64::MIN)];
        assert_eq!(
            retry_batch_plan(&sent, &[3], NonZeroUsize::MAX, NonZeroU64::MAX),
            None
        );
        assert_eq!(
            retry_batch_plan(&sent, &[], NonZeroUsize::MAX, NonZeroU64::MIN),
            None
        );
    }
}
