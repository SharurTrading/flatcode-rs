//! Nonblocking event delivery to independent bounded subscriber queues.

use std::sync::Arc;
use tokio::sync::mpsc;

use crate::mailbox_capacity::MailboxCapacity;

/// Counts each subscriber's delivery outcome for one publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FanoutReport {
    /// Accepted the event into its queue.
    pub delivered: usize,
    /// Retained its queue without accepting this event.
    pub full: usize,
    /// Closed and was removed.
    pub disconnected: usize,
}

/// Single-owner event fanout with a bounded queue per subscriber.
#[derive(Debug)]
pub struct BoundedFanout<T> {
    subscribers: Vec<mpsc::Sender<Arc<T>>>,
    capacity: MailboxCapacity,
}

impl<T> BoundedFanout<T> {
    /// Creates an event bus with the specified per-subscriber capacity.
    #[must_use]
    pub fn new(capacity: MailboxCapacity) -> Self {
        Self {
            subscribers: Vec::new(),
            capacity,
        }
    }

    /// Creates a fresh subscriber; past events are not replayed.
    pub fn subscribe(&mut self) -> mpsc::Receiver<Arc<T>> {
        let (sender, receiver) = mpsc::channel(self.capacity.get());
        self.subscribers.push(sender);
        receiver
    }

    /// Publishes an immutable event snapshot without waiting for slow consumers.
    ///
    /// A full queue preserves its existing entries and misses this publication;
    /// disconnected subscribers are removed. All deliveries share one snapshot.
    pub fn publish(&mut self, event: &Arc<T>) -> FanoutReport {
        let mut report = FanoutReport::default();
        self.subscribers.retain(|subscriber| {
            match subscriber.try_send(Arc::clone(event)) {
                Ok(()) => report.delivered = report.delivered.saturating_add(1),
                Err(mpsc::error::TrySendError::Full(_)) => {
                    report.full = report.full.saturating_add(1);
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    report.disconnected = report.disconnected.saturating_add(1);
                    return false;
                }
            }
            true
        });
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn broadcasts_shared_messages_and_reports_full_or_disconnected_subscribers() {
        let mut bus = BoundedFanout::new(MailboxCapacity::new(1).expect("valid mailbox capacity"));
        let mut fast = bus.subscribe();
        let mut slow = bus.subscribe();
        let gone = bus.subscribe();
        drop(gone);
        let first = Arc::new("one");
        assert_eq!(
            bus.publish(&first),
            FanoutReport {
                delivered: 2,
                full: 0,
                disconnected: 1
            }
        );
        assert!(Arc::ptr_eq(
            &fast.recv().await.expect("expected queued message"),
            &first
        ));
        assert_eq!(
            bus.publish(&Arc::new("two")),
            FanoutReport {
                delivered: 1,
                full: 1,
                disconnected: 0
            }
        );
        assert_eq!(*fast.recv().await.expect("expected queued message"), "two");
        assert!(Arc::ptr_eq(
            &slow.recv().await.expect("expected queued message"),
            &first
        ));
        let third = Arc::new("three");
        assert_eq!(bus.publish(&third).delivered, 2);
        assert!(Arc::ptr_eq(
            &slow.recv().await.expect("expected queued message"),
            &third
        ));
        assert!(Arc::ptr_eq(
            &fast.recv().await.expect("expected queued message"),
            &third
        ));
        drop(bus);
        assert!(fast.recv().await.is_none());
    }
}
