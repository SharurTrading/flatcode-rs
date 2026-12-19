//! Coalesce pending calls to a single result per key.
use std::{collections::BTreeMap, num::NonZeroUsize, sync::Arc};
use tokio::sync::oneshot;

/// Newly admitted caller and whether it should start the shared operation.
#[derive(Debug)]
pub struct ReplySubscription<V> {
    /// True only for the first pending caller for this key.
    pub leader: bool,
    /// Receives the shared result if the owner completes the operation.
    pub receiver: oneshot::Receiver<Arc<V>>,
}

/// Bounded pending reply subscriptions, one shared operation per key.
#[derive(Debug)]
pub struct CoalescedReplies<K, V> {
    key_limit: NonZeroUsize,
    waiter_limit: NonZeroUsize,
    pending: BTreeMap<K, Vec<oneshot::Sender<Arc<V>>>>,
}
impl<K: Ord, V> CoalescedReplies<K, V> {
    /// Creates a coordinator with independent key and per-key waiter limits.
    #[must_use]
    pub fn new(key_limit: NonZeroUsize, waiter_limit: NonZeroUsize) -> Self {
        Self {
            key_limit,
            waiter_limit,
            pending: BTreeMap::new(),
        }
    }
    /// Joins a pending operation or elects a leader for a new key.
    /// Closed reply receivers are reclaimed before checking the waiter cap.
    /// # Errors
    /// Returns the key when the applicable capacity limit is reached.
    pub fn subscribe(&mut self, key: K) -> Result<ReplySubscription<V>, K> {
        if let Some(waiters) = self.pending.get_mut(&key) {
            waiters.retain(|sender| !sender.is_closed());
            if waiters.len() == self.waiter_limit.get() {
                return Err(key);
            }
            let (sender, receiver) = oneshot::channel();
            waiters.push(sender);
            return Ok(ReplySubscription {
                leader: false,
                receiver,
            });
        }
        if self.pending.len() == self.key_limit.get() {
            return Err(key);
        }
        let (sender, receiver) = oneshot::channel();
        self.pending.insert(key, vec![sender]);
        Ok(ReplySubscription {
            leader: true,
            receiver,
        })
    }
    /// Completes the pending operation, releasing its key slot and replying to
    /// every live waiter. Returns the number of successful reply sends.
    pub fn complete(&mut self, key: &K, value: V) -> usize {
        let Some(waiters) = self.pending.remove(key) else {
            return 0;
        };
        let value = Arc::new(value);
        waiters
            .into_iter()
            .filter_map(|sender| sender.send(Arc::clone(&value)).ok())
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test(flavor = "current_thread")]
    async fn identical_key_has_one_leader_and_shared_reply() {
        let mut coalesced =
            CoalescedReplies::new(NonZeroUsize::MIN, NonZeroUsize::new(2).expect("positive"));
        let first = coalesced.subscribe("a").expect("first");
        let second = coalesced.subscribe("a").expect("second");
        assert!(first.leader);
        assert!(!second.leader);
        assert_eq!(coalesced.complete(&"a", 42), 2);
        let first = first.receiver.await.expect("reply");
        let second = second.receiver.await.expect("reply");
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(*first, 42);
        assert!(coalesced.subscribe("a").expect("new operation").leader);
    }
    #[tokio::test(flavor = "current_thread")]
    async fn abandoned_waiter_is_reclaimed_without_starting_duplicate_operation() {
        let mut coalesced = CoalescedReplies::new(NonZeroUsize::MIN, NonZeroUsize::MIN);
        drop(coalesced.subscribe("a").expect("leader"));
        let follower = coalesced.subscribe("a").expect("reclaimed");
        assert!(!follower.leader);
        assert_eq!(coalesced.complete(&"a", 9), 1);
        assert_eq!(*follower.receiver.await.expect("reply"), 9);
    }
    #[tokio::test(flavor = "current_thread")]
    async fn rejects_capacity_without_disturbing_original_operation() {
        let mut coalesced = CoalescedReplies::new(NonZeroUsize::MIN, NonZeroUsize::MIN);
        let first = coalesced.subscribe("a").expect("leader");
        assert!(matches!(coalesced.subscribe("a"), Err("a")));
        assert!(matches!(coalesced.subscribe("b"), Err("b")));
        assert_eq!(coalesced.complete(&"b", 1), 0);
        assert_eq!(coalesced.complete(&"a", 2), 1);
        assert_eq!(*first.receiver.await.expect("reply"), 2);
    }
}
