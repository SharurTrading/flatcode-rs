//! Ordered delivery with duplicate suppression and explicit gaps.

/// Classification of a sequenced delivery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Delivery {
    /// Sequence is already acknowledged.
    Duplicate,
    /// Sequence is the next contiguous delivery.
    Next,
    /// One or more earlier deliveries are missing.
    Gap,
}

/// Tracks the highest contiguous acknowledged sequence, starting at zero.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SequenceInbox {
    acknowledged: u64,
}

impl SequenceInbox {
    /// Starts from an externally persisted checkpoint.
    #[must_use]
    pub const fn from_checkpoint(acknowledged: u64) -> Self {
        Self { acknowledged }
    }

    /// Returns the highest contiguous acknowledged sequence.
    #[must_use]
    pub const fn acknowledged(self) -> u64 {
        self.acknowledged
    }

    /// Classifies an arriving sequence without advancing the checkpoint.
    #[must_use]
    pub fn classify(self, sequence: u64) -> Delivery {
        if sequence <= self.acknowledged {
            Delivery::Duplicate
        } else if self.acknowledged.checked_add(1) == Some(sequence) {
            Delivery::Next
        } else {
            Delivery::Gap
        }
    }

    /// Applies the next message then advances in-memory acknowledgement.
    ///
    /// Callers must persist the effect and checkpoint atomically to obtain
    /// crash-safe deduplication. The callback must handle its own failed effects.
    ///
    /// # Errors
    ///
    /// Returns the callback's error without advancing acknowledgement.
    pub fn receive<E>(
        &mut self,
        sequence: u64,
        apply: impl FnOnce() -> Result<(), E>,
    ) -> Result<Delivery, E> {
        let delivery = self.classify(sequence);
        if delivery == Delivery::Next {
            apply()?;
            self.acknowledged = sequence;
        }
        Ok(delivery)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acknowledges_next_delivery_only_after_successful_processing() {
        let mut inbox = SequenceInbox::default();
        assert_eq!(
            inbox.receive(2, || Err(())).expect("gap skips delivery"),
            Delivery::Gap
        );
        assert_eq!(
            inbox
                .receive(0, || Err(()))
                .expect("duplicate skips delivery"),
            Delivery::Duplicate
        );
        assert_eq!(inbox.receive(1, || Err("failed")), Err("failed"));
        assert_eq!(inbox.acknowledged(), 0);
        assert_eq!(
            inbox
                .receive(1, || Ok::<_, ()>(()))
                .expect("next delivery succeeds"),
            Delivery::Next
        );
        assert_eq!(
            inbox
                .receive(1, || Err(()))
                .expect("processed delivery skips retry"),
            Delivery::Duplicate
        );
        assert_eq!(inbox.acknowledged(), 1);
    }

    #[test]
    fn final_sequence_is_duplicate_after_maximum_checkpoint() {
        assert_eq!(
            SequenceInbox::from_checkpoint(u64::MAX).classify(u64::MAX),
            Delivery::Duplicate
        );
    }
}
