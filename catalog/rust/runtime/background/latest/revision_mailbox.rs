//! A single-producer latest-input mailbox with monotonically increasing revisions.

use std::sync::Arc;

use tokio::sync::watch;

/// A value associated with its submission revision.
#[derive(Debug, PartialEq, Eq)]
pub struct Revision<T> {
    /// Monotonic revision within one mailbox.
    pub number: u64,
    /// The submitted input or its corresponding output.
    pub value: T,
}

/// A failed submission whose input remains available for recovery.
#[derive(Debug, PartialEq, Eq)]
pub enum SubmitRevisionError<T> {
    /// All receivers have left.
    Closed(T),
    /// The revision counter cannot advance without wrapping.
    Exhausted(T),
}

/// Sole producer of revisioned inputs.
#[derive(Debug)]
pub struct RevisionPublisher<T> {
    sender: watch::Sender<Option<Arc<Revision<T>>>>,
    current: u64,
}

impl<T> RevisionPublisher<T> {
    /// Supersedes the previous input once all receiver read guards are released.
    /// Drop any outstanding watch borrow before submitting on the same thread.
    ///
    /// # Errors
    /// Returns the original input if no listener remains or revisions run out.
    pub fn submit(&mut self, value: T) -> Result<u64, SubmitRevisionError<T>> {
        let Some(number) = self.current.checked_add(1) else {
            return Err(SubmitRevisionError::Exhausted(value));
        };
        if self.sender.receiver_count() == 0 {
            return Err(SubmitRevisionError::Closed(value));
        }
        let revision = Arc::new(Revision { number, value });
        // Admission takes effect at the receiver-count check even if a receiver disconnects concurrently.
        self.sender.send_replace(Some(revision));
        self.current = number;
        Ok(number)
    }

    /// Returns the last admitted revision, or none before any submission.
    #[must_use]
    pub fn current(&self) -> Option<u64> {
        (self.current != 0).then_some(self.current)
    }
}

/// A listener retaining the newest submitted input.
/// Clone the snapshot and drop the read guard before sending or awaiting.
pub type RevisionReceiver<T> = watch::Receiver<Option<Arc<Revision<T>>>>;

/// Creates an initially empty latest-input channel with a sole producer.
#[must_use]
pub fn revision_mailbox<T>() -> (RevisionPublisher<T>, RevisionReceiver<T>) {
    let (sender, receiver) = watch::channel(None);
    (RevisionPublisher { sender, current: 0 }, receiver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn publishes_latest_revision_and_preserves_state_on_closed_or_exhausted_mailbox() {
        let (mut publisher, mut receiver) = revision_mailbox();
        assert_eq!(publisher.current(), None);
        assert!(receiver.borrow().is_none());
        assert_eq!(publisher.submit("a"), Ok(1));
        assert_eq!(publisher.submit("b"), Ok(2));
        receiver.changed().await.expect("publisher sent a revision");
        let latest = receiver
            .borrow_and_update()
            .clone()
            .expect("mailbox holds the latest revision");
        assert_eq!(
            *latest,
            Revision {
                number: 2,
                value: "b"
            }
        );
        assert_eq!(publisher.current(), Some(2));
        publisher.current = u64::MAX;
        assert_eq!(
            publisher.submit("c"),
            Err(SubmitRevisionError::Exhausted("c"))
        );
        assert_eq!(
            receiver.borrow().as_ref().map(|revision| revision.number),
            Some(2)
        );
        publisher.current = 2;
        drop(receiver);
        assert_eq!(publisher.submit("d"), Err(SubmitRevisionError::Closed("d")));
        assert_eq!(publisher.current(), Some(2));
    }
}
