//! In-memory ordered pending delivery with cumulative acknowledgement.

use std::collections::VecDeque;

/// A sequenced outstanding message.
#[derive(Debug, Eq, PartialEq)]
pub struct PendingMessage<T> {
    /// Contiguous identifier beginning at one.
    pub sequence: u64,
    /// Message to deliver.
    pub message: T,
}

/// Bounded-by-caller pending deliveries. The caller persists contents when needed.
#[derive(Debug)]
pub struct SequenceOutbox<T> {
    pending: VecDeque<PendingMessage<T>>,
    issued: u64,
    acknowledged: u64,
}

impl<T> Default for SequenceOutbox<T> {
    fn default() -> Self {
        Self {
            pending: VecDeque::new(),
            issued: 0,
            acknowledged: 0,
        }
    }
}

impl<T> SequenceOutbox<T> {
    /// Issues an increasing sequence number and queues the message.
    ///
    /// # Errors
    ///
    /// Returns the original message on sequence exhaustion.
    pub fn enqueue(&mut self, message: T) -> Result<u64, T> {
        let Some(sequence) = self.issued.checked_add(1) else {
            return Err(message);
        };
        self.pending.push_back(PendingMessage { sequence, message });
        self.issued = sequence;
        Ok(sequence)
    }

    /// Lists pending messages in delivery order for transmission or retry.
    pub fn pending(&self) -> impl Iterator<Item = &PendingMessage<T>> {
        self.pending.iter()
    }

    /// Acknowledges all issued messages through a contiguous receiver checkpoint.
    /// Returns false without mutation for acknowledgements beyond issued messages.
    /// Old acknowledgements are successful no-ops.
    pub fn acknowledge(&mut self, through: u64) -> bool {
        if through > self.issued {
            return false;
        }
        if through > self.acknowledged {
            while self
                .pending
                .front()
                .is_some_and(|message| message.sequence <= through)
            {
                self.pending.pop_front();
            }
            self.acknowledged = through;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acknowledgements_remove_pending_messages_in_sequence_order() {
        let mut outbox = SequenceOutbox::default();
        assert_eq!(outbox.enqueue("first"), Ok(1));
        assert_eq!(outbox.enqueue("second"), Ok(2));
        assert!(!outbox.acknowledge(3));
        assert_eq!(outbox.pending().count(), 2);
        assert!(outbox.acknowledge(1));
        assert!(outbox.acknowledge(0));
        assert_eq!(
            outbox
                .pending()
                .next()
                .expect("second message remains pending")
                .message,
            "second"
        );
        assert!(outbox.acknowledge(2));
        assert_eq!(outbox.pending().count(), 0);
    }

    #[test]
    fn exhausted_outbox_returns_unqueued_message() {
        let mut exhausted = SequenceOutbox {
            issued: u64::MAX,
            acknowledged: u64::MAX,
            pending: VecDeque::new(),
        };
        assert_eq!(exhausted.enqueue("original"), Err("original"));
    }
}
