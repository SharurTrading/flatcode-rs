//! A watch-based latest value carrying a monotonic revision number.

use tokio::sync::watch;

/// Publisher of revisioned latest values.
///
/// The initial value has revision 0; each publish advances the revision by
/// one. The counter saturates at `u64::MAX`, after which further publishes
/// keep reporting `u64::MAX`.
#[derive(Debug)]
pub struct RevisionPublisher<T> {
    sender: watch::Sender<(u64, T)>,
}

impl<T> RevisionPublisher<T> {
    /// Replaces the current value and returns its new revision.
    ///
    /// Publishing succeeds even with no watchers; the value is retained for
    /// later subscribers.
    pub fn publish(&self, value: T) -> u64 {
        let revision = self.sender.borrow().0.saturating_add(1);
        self.sender.send_replace((revision, value));
        revision
    }

    /// Creates a new watcher starting at the current value.
    #[must_use]
    pub fn subscribe(&self) -> RevisionWatcher<T> {
        RevisionWatcher(self.sender.subscribe())
    }

    /// Returns the latest published revision, or 0 for the initial value.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.sender.borrow().0
    }
}

/// A watcher observing the newest revisioned value.
#[derive(Debug, Clone)]
pub struct RevisionWatcher<T>(watch::Receiver<(u64, T)>);

impl<T: Clone> RevisionWatcher<T> {
    /// Returns a clone of the current revision and value.
    #[must_use]
    pub fn current(&self) -> (u64, T) {
        self.0.borrow().clone()
    }

    /// Returns the current revision without cloning the value.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.0.borrow().0
    }

    /// Waits for a revision strictly greater than `after`.
    ///
    /// Returns immediately when the current revision is already past
    /// `after`, including after the publisher is dropped. Returns `None`
    /// when the publisher is dropped before a newer revision arrives.
    pub async fn wait_for_revision(&mut self, after: u64) -> Option<(u64, T)> {
        let current = self.0.wait_for(|(revision, _)| *revision > after).await;
        current.ok().map(|value| (*value).clone())
    }

    /// Reports whether the value changed since this watcher last observed it.
    ///
    /// # Errors
    /// Returns the watch receive error when the publisher has been dropped.
    pub fn has_changed(&self) -> Result<bool, watch::error::RecvError> {
        self.0.has_changed()
    }
}

/// Creates a publisher and watcher pair holding `initial` at revision 0.
#[must_use]
pub fn revision_watcher<T>(initial: T) -> (RevisionPublisher<T>, RevisionWatcher<T>) {
    let (sender, receiver) = watch::channel((0, initial));
    (RevisionPublisher { sender }, RevisionWatcher(receiver))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn initial_value_is_revision_zero() {
        let (publisher, watcher) = revision_watcher("initial");
        assert_eq!(publisher.revision(), 0);
        assert_eq!(watcher.revision(), 0);
        assert_eq!(watcher.current(), (0, "initial"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn publish_increments_revision_and_replaces_value() {
        let (publisher, watcher) = revision_watcher(0);
        assert_eq!(publisher.publish(10), 1);
        assert_eq!(publisher.publish(20), 2);
        assert_eq!(watcher.current(), (2, 20));
        assert!(watcher.has_changed().expect("publisher is alive"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn wait_for_revision_returns_immediately_when_already_past() {
        let (publisher, mut watcher) = revision_watcher("a");
        assert_eq!(publisher.publish("b"), 1);
        assert_eq!(watcher.wait_for_revision(0).await, Some((1, "b")));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn wait_for_revision_resolves_on_publish_from_spawned_task() {
        let (publisher, mut watcher) = revision_watcher(0);
        let task = tokio::spawn(async move {
            publisher.publish(7);
            publisher
        });
        assert_eq!(watcher.wait_for_revision(0).await, Some((1, 7)));
        let _publisher = task.await.expect("publisher task finishes");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn wait_for_revision_returns_none_when_publisher_dropped() {
        let (publisher, mut watcher) = revision_watcher(0);
        drop(publisher);
        assert_eq!(watcher.wait_for_revision(0).await, None);
        assert_eq!(watcher.current(), (0, 0));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn late_subscriber_starts_at_current_revision() {
        let (publisher, _watcher) = revision_watcher("first");
        assert_eq!(publisher.publish("second"), 1);
        let late = publisher.subscribe();
        assert_eq!(late.current(), (1, "second"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn revision_saturates_at_maximum() {
        let (publisher, watcher) = revision_watcher(0);
        publisher.sender.send_replace((u64::MAX, 1));
        assert_eq!(publisher.publish(2), u64::MAX);
        assert_eq!(watcher.current(), (u64::MAX, 2));
    }
}
