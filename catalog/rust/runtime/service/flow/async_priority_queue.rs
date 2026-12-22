//! An async priority queue shared through cloned handles.
//!
//! Higher priorities are received first; items with equal priority keep
//! first-in-first-out order. Receivers wait without holding the queue
//! lock, and each item goes to exactly one receiver.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fmt;
use std::sync::Arc;

use tokio::sync::{Mutex, Notify};

/// One queued item ordered by descending priority, then ascending age.
struct Entry<T> {
    priority: u32,
    sequence: u64,
    item: T,
}

impl<T> PartialEq for Entry<T> {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.sequence == other.sequence
    }
}

impl<T> Eq for Entry<T> {}

impl<T> PartialOrd for Entry<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Entry<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap pops the greatest entry: higher priority wins, and
        // within one priority the older (smaller) sequence wins.
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.sequence.cmp(&self.sequence))
    }
}

/// Heap and send counter behind one lock.
struct HeapState<T> {
    heap: BinaryHeap<Entry<T>>,
    next_sequence: u64,
}

/// Shared queue state: the heap plus the wakeup for blocked receivers.
struct Inner<T> {
    state: Mutex<HeapState<T>>,
    sent: Notify,
}

/// A cheaply cloneable handle to one async priority queue.
///
/// Every clone sends into and receives from the same queue. The queue is
/// unbounded; bounding admission is the caller's job. There is no close:
/// a [`recv`](Self::recv) on an empty queue waits until an item arrives
/// or the receive future is dropped. Use the queue from one async
/// context per call; concurrent receivers compete fairly only in that
/// each item is delivered once, with no ordering promise between them.
#[derive(Clone)]
pub struct AsyncPriorityQueue<T> {
    inner: Arc<Inner<T>>,
}

impl<T> AsyncPriorityQueue<T> {
    /// Creates an empty queue.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                state: Mutex::new(HeapState {
                    heap: BinaryHeap::new(),
                    next_sequence: 0,
                }),
                sent: Notify::new(),
            }),
        }
    }

    /// Queues `item` at `priority` and wakes one waiting receiver.
    ///
    /// Higher numbers are received sooner. Sending never waits for room;
    /// the sequence counter saturates at `u64::MAX`, after which
    /// same-priority order is no longer guaranteed.
    pub async fn send(&self, priority: u32, item: T) {
        {
            let mut state = self.inner.state.lock().await;
            let sequence = state.next_sequence;
            state.next_sequence = state.next_sequence.saturating_add(1);
            state.heap.push(Entry {
                priority,
                sequence,
                item,
            });
        }
        self.inner.sent.notify_one();
    }

    /// Waits for and returns the highest-priority queued item.
    ///
    /// The waiter is registered with the notification before the heap is
    /// rechecked, and a send with no waiter leaves a stored permit, so an
    /// item sent while this call is starting cannot be missed. Cancelling
    /// the wait removes nothing from the queue.
    pub async fn recv(&self) -> T {
        loop {
            {
                let mut state = self.inner.state.lock().await;
                if let Some(entry) = state.heap.pop() {
                    return entry.item;
                }
            }
            let notified = self.inner.sent.notified();
            tokio::pin!(notified);
            if notified.as_mut().enable() {
                continue;
            }
            notified.await;
        }
    }

    /// Returns how many items are queued right now.
    pub async fn len(&self) -> usize {
        self.inner.state.lock().await.heap.len()
    }

    /// Returns whether no items are queued right now.
    pub async fn is_empty(&self) -> bool {
        self.inner.state.lock().await.heap.is_empty()
    }
}

impl<T> Default for AsyncPriorityQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> fmt::Debug for AsyncPriorityQueue<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("AsyncPriorityQueue").finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn higher_priority_is_received_first() {
        let queue = AsyncPriorityQueue::new();
        queue.send(1, "low").await;
        queue.send(9, "high").await;
        queue.send(5, "middle").await;
        assert_eq!(queue.recv().await, "high");
        assert_eq!(queue.recv().await, "middle");
        assert_eq!(queue.recv().await, "low");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn equal_priorities_keep_fifo_order() {
        let queue = AsyncPriorityQueue::new();
        queue.send(4, "first").await;
        queue.send(4, "second").await;
        queue.send(7, "urgent").await;
        queue.send(4, "third").await;
        assert_eq!(queue.recv().await, "urgent");
        assert_eq!(queue.recv().await, "first");
        assert_eq!(queue.recv().await, "second");
        assert_eq!(queue.recv().await, "third");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn blocked_receiver_is_released_by_a_later_send() {
        let queue: AsyncPriorityQueue<i32> = AsyncPriorityQueue::new();
        let mut receiving = std::pin::pin!(queue.recv());
        assert!(
            std::future::poll_fn(|context| std::task::Poll::Ready(
                receiving.as_mut().poll(context).is_pending()
            ))
            .await
        );
        queue.send(3, 42).await;
        assert_eq!(receiving.await, 42);
        assert!(queue.is_empty().await);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn competing_receivers_each_get_distinct_items() {
        let queue = AsyncPriorityQueue::new();
        let first_queue = queue.clone();
        let second_queue = queue.clone();
        let first = tokio::spawn(async move { first_queue.recv().await });
        let second = tokio::spawn(async move { second_queue.recv().await });
        tokio::task::yield_now().await;
        queue.send(5, "x").await;
        queue.send(5, "y").await;
        let mut received = vec![
            first.await.expect("first receiver finishes"),
            second.await.expect("second receiver finishes"),
        ];
        received.sort_unstable();
        assert_eq!(received, vec!["x", "y"]);
        assert_eq!(queue.len().await, 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn len_and_is_empty_track_sends_and_receives() {
        let queue = AsyncPriorityQueue::new();
        assert_eq!(queue.len().await, 0);
        assert!(queue.is_empty().await);
        queue.send(1, "a").await;
        queue.send(2, "b").await;
        assert_eq!(queue.len().await, 2);
        assert!(!queue.is_empty().await);
        assert_eq!(queue.recv().await, "b");
        assert_eq!(queue.len().await, 1);
        assert_eq!(queue.recv().await, "a");
        assert!(queue.is_empty().await);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn clones_share_one_queue() {
        let queue = AsyncPriorityQueue::new();
        let clone = queue.clone();
        clone.send(2, "from clone").await;
        queue.send(8, "from original").await;
        assert_eq!(clone.len().await, 2);
        assert_eq!(queue.recv().await, "from original");
        assert_eq!(clone.recv().await, "from clone");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cancelled_receive_keeps_items_queued() {
        let queue = AsyncPriorityQueue::new();
        {
            let mut receiving = std::pin::pin!(queue.recv());
            assert!(
                std::future::poll_fn(|context| std::task::Poll::Ready(
                    receiving.as_mut().poll(context).is_pending()
                ))
                .await
            );
        }
        queue.send(1, "kept").await;
        assert_eq!(queue.recv().await, "kept");
    }
}
