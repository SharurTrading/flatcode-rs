//! Per-message recipient acknowledgement state.
use std::collections::BTreeSet;

/// Tracks outstanding recipients for a single delivery.
#[derive(Debug)]
pub struct FanoutReceipts<R> {
    pending: BTreeSet<R>,
}
impl<R: Ord> FanoutReceipts<R> {
    /// Creates receipts for the exact set of required recipients.
    #[must_use]
    pub fn new(recipients: BTreeSet<R>) -> Self {
        Self {
            pending: recipients,
        }
    }
    /// Accepts an acknowledgement once for a required recipient.
    pub fn acknowledge(&mut self, recipient: &R) -> bool {
        self.pending.remove(recipient)
    }
    /// Returns all recipients still awaiting acknowledgement.
    #[must_use]
    pub fn pending(&self) -> &BTreeSet<R> {
        &self.pending
    }
    /// Indicates that all required recipients acknowledged.
    #[must_use]
    pub fn complete(&self) -> bool {
        self.pending.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_set_excludes_successful_recipients() {
        let mut receipts = FanoutReceipts::new(BTreeSet::from(["a", "b"]));
        assert!(receipts.acknowledge(&"b"));
        assert_eq!(receipts.pending(), &BTreeSet::from(["a"]));
        assert!(!receipts.complete());
        assert!(receipts.acknowledge(&"a"));
        assert!(receipts.complete());
    }
    #[test]
    fn no_recipients_is_complete() {
        assert!(FanoutReceipts::<u8>::new(BTreeSet::new()).complete());
    }
    #[test]
    fn unknown_or_duplicate_acknowledgement_has_no_effect() {
        let mut receipts = FanoutReceipts::new(BTreeSet::from(["a", "b"]));
        assert!(!receipts.acknowledge(&"unknown"));
        assert!(receipts.acknowledge(&"a"));
        assert!(!receipts.acknowledge(&"a"));
        assert_eq!(receipts.pending(), &BTreeSet::from(["b"]));
    }
}
