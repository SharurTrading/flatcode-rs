//! Compose fixed topic routing with independent recipient acknowledgements.
use crate::fanout_receipts::FanoutReceipts;
use crate::subscription_routes::subscription_routes;
use std::collections::BTreeSet;

/// Retains a message and the original recipient set until delivery completes.
#[derive(Debug)]
pub struct RoutedDelivery<R, V> {
    receipts: FanoutReceipts<R>,
    value: V,
}
impl<R: Ord + Clone, V> RoutedDelivery<R, V> {
    /// Routes a message and freezes the required recipient set.
    pub fn new<T: Eq>(topic: &[T], subscriptions: &[(Vec<T>, R)], value: V) -> Self {
        let recipients = subscription_routes(topic, subscriptions)
            .into_iter()
            .cloned()
            .collect();
        Self {
            receipts: FanoutReceipts::new(recipients),
            value,
        }
    }
    /// Returns the message and recipients requiring delivery.
    #[must_use]
    pub fn pending(&self) -> (&V, &BTreeSet<R>) {
        (&self.value, self.receipts.pending())
    }
    /// Records one successful recipient delivery.
    pub fn acknowledge(&mut self, recipient: &R) -> bool {
        self.receipts.acknowledge(recipient)
    }
    /// Releases the message only after every recipient acknowledges.
    /// # Errors
    /// Returns the original delivery while any recipient is pending.
    pub fn into_delivered(self) -> Result<V, Self> {
        if self.receipts.complete() {
            Ok(self.value)
        } else {
            Err(self)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes_once_and_retries_only_original_pending_recipients() {
        let subscriptions = [
            (vec!["a"], 1),
            (vec!["a", "b"], 1),
            (vec![], 2),
            (vec!["c"], 3),
        ];
        let mut delivery = RoutedDelivery::new(&["a", "b"], &subscriptions, "value");
        assert_eq!(delivery.pending(), (&"value", &BTreeSet::from([1, 2])));
        assert!(delivery.acknowledge(&1));
        let mut delivery = delivery
            .into_delivered()
            .expect_err("one pending recipient");
        assert_eq!(delivery.pending(), (&"value", &BTreeSet::from([2])));
        assert!(delivery.acknowledge(&2));
        assert_eq!(delivery.into_delivered().expect("all delivered"), "value");
    }
    #[test]
    fn unmatched_publication_is_immediately_complete() {
        let delivery = RoutedDelivery::new(&["a"], &[(vec!["b"], 1)], "value");
        assert_eq!(delivery.into_delivered().expect("no recipients"), "value");
    }
    #[test]
    fn unknown_or_duplicate_receipt_cannot_complete_delivery() {
        let mut delivery = RoutedDelivery::new(&["a"], &[(vec![], 1), (vec![], 2)], "value");
        assert!(delivery.acknowledge(&1));
        assert!(!delivery.acknowledge(&1));
        assert!(!delivery.acknowledge(&3));
        assert!(delivery.into_delivered().is_err());
    }
}
