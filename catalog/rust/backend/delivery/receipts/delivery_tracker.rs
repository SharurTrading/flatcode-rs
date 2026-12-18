//! Idempotent terminal delivery receipts for a fixed recipient set.

use std::collections::BTreeMap;

/// Terminal outcome reported by one recipient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Receipt {
    /// The recipient accepted the message.
    Delivered,
    /// The recipient permanently rejected the message.
    Rejected,
}

/// Receipt application outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiptUpdate {
    /// A previously pending recipient became terminal.
    Accepted,
    /// The receipt repeats an existing terminal outcome.
    Duplicate,
    /// The receipt conflicts with a previously accepted outcome.
    Conflict,
    /// The recipient does not belong to this delivery.
    Unknown,
}

/// Aggregate recipient status.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DeliveryCounts {
    /// Number of recipients with no terminal receipt.
    pub pending: usize,
    /// Number of delivered recipients.
    pub delivered: usize,
    /// Number of permanently rejected recipients.
    pub rejected: usize,
}

/// A fixed recipient set with idempotent, immutable terminal outcomes.
#[derive(Debug)]
pub struct DeliveryTracker<K> {
    recipients: BTreeMap<K, Option<Receipt>>,
}

impl<K: Ord> DeliveryTracker<K> {
    /// Creates a pending delivery for every distinct supplied recipient.
    #[must_use]
    pub fn new(recipients: impl IntoIterator<Item = K>) -> Self {
        Self {
            recipients: recipients.into_iter().map(|key| (key, None)).collect(),
        }
    }

    /// Records a recipient's terminal outcome once.
    pub fn record(&mut self, key: &K, receipt: Receipt) -> ReceiptUpdate {
        match self.recipients.get_mut(key) {
            Some(slot @ None) => {
                *slot = Some(receipt);
                ReceiptUpdate::Accepted
            }
            Some(Some(existing)) if *existing == receipt => ReceiptUpdate::Duplicate,
            Some(Some(_)) => ReceiptUpdate::Conflict,
            None => ReceiptUpdate::Unknown,
        }
    }

    /// Returns the current aggregate status.
    #[must_use]
    pub fn counts(&self) -> DeliveryCounts {
        let mut counts = DeliveryCounts::default();
        for receipt in self.recipients.values() {
            let count = match receipt {
                None => &mut counts.pending,
                Some(Receipt::Delivered) => &mut counts.delivered,
                Some(Receipt::Rejected) => &mut counts.rejected,
            };
            *count = count.saturating_add(1);
        }
        counts
    }

    /// Iterates only recipients without terminal receipts, in key order.
    pub fn pending(&self) -> impl Iterator<Item = &K> {
        self.recipients
            .iter()
            .filter(|(_, receipt)| receipt.is_none())
            .map(|(key, _)| key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_recipients_and_preserves_original_receipts_on_conflict() {
        let mut delivery = DeliveryTracker::new(["b", "a", "a", "c"]);
        assert_eq!(
            delivery.pending().copied().collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(
            delivery.record(&"b", Receipt::Delivered),
            ReceiptUpdate::Accepted
        );
        assert_eq!(
            delivery.record(&"b", Receipt::Delivered),
            ReceiptUpdate::Duplicate
        );
        assert_eq!(
            delivery.record(&"b", Receipt::Rejected),
            ReceiptUpdate::Conflict
        );
        assert_eq!(
            delivery.record(&"x", Receipt::Delivered),
            ReceiptUpdate::Unknown
        );
        assert_eq!(
            delivery.record(&"a", Receipt::Rejected),
            ReceiptUpdate::Accepted
        );
        assert_eq!(
            delivery.counts(),
            DeliveryCounts {
                pending: 1,
                delivered: 1,
                rejected: 1
            }
        );
        assert_eq!(delivery.pending().copied().collect::<Vec<_>>(), ["c"]);
        assert_eq!(
            delivery.record(&"c", Receipt::Delivered),
            ReceiptUpdate::Accepted
        );
        assert_eq!(
            delivery.counts(),
            DeliveryCounts {
                pending: 0,
                delivered: 2,
                rejected: 1
            }
        );
    }
}
