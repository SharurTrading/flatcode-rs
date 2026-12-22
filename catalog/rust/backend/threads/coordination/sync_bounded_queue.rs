//! Synchronized bounded FIFO queue with recoverable rejections, close, abort, and timeouts.

use crate::bounded_queue::{BoundedQueue, ZeroCapacity};
use std::{
    fmt,
    sync::{Condvar, Mutex},
    time::Duration,
};

/// Queue mutex was poisoned by a panicked holder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuePoisoned;

impl fmt::Display for QueuePoisoned {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("bounded queue mutex is poisoned")
    }
}

impl std::error::Error for QueuePoisoned {}

/// Why an item was not accepted; preserves ownership for retry or fallback handling.
pub enum PushError<T> {
    /// All slots were occupied during a nonblocking `try_push`.
    Full(T),
    /// Deadline elapsed before a slot became available.
    TimedOut(T),
    /// Queue was closed before the item could be accepted.
    Closed(T),
    /// Queue mutex was poisoned by a panicked holder.
    Poisoned(T),
}

impl<T> PushError<T> {
    /// Recover the rejected owned item.
    #[must_use]
    pub fn into_item(self) -> T {
        match self {
            Self::Full(item) | Self::TimedOut(item) | Self::Closed(item) | Self::Poisoned(item) => {
                item
            }
        }
    }
}

impl<T> fmt::Debug for PushError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Full(_) => "Full",
            Self::TimedOut(_) => "TimedOut",
            Self::Closed(_) => "Closed",
            Self::Poisoned(_) => "Poisoned",
        };
        formatter.debug_struct(name).finish_non_exhaustive()
    }
}

impl<T> fmt::Display for PushError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Full(_) => "bounded queue is full",
            Self::TimedOut(_) => "timed out waiting for bounded queue capacity",
            Self::Closed(_) => "bounded queue is closed",
            Self::Poisoned(_) => "bounded queue mutex is poisoned",
        })
    }
}

impl<T> std::error::Error for PushError<T> {}

struct State<T> {
    queue: BoundedQueue<T>,
    closed: bool,
    #[cfg(test)]
    waiting: Option<std::sync::mpsc::Sender<()>>,
}

/// Multi-producer, multi-consumer bounded FIFO queue backed by [`BoundedQueue`].
///
/// `close` stops future admission while letting consumers drain already queued items
/// in FIFO order. `abort` closes the queue, wakes all waiters, and returns unstarted
/// queued items to the caller.
pub struct SyncBoundedQueue<T> {
    capacity: usize,
    state: Mutex<State<T>>,
    not_full: Condvar,
    not_empty: Condvar,
}

impl<T> SyncBoundedQueue<T> {
    /// Create an open queue with a positive item capacity.
    ///
    /// # Errors
    /// Returns [`ZeroCapacity`] when `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        Ok(Self {
            capacity,
            state: Mutex::new(State {
                queue: BoundedQueue::new(capacity)?,
                closed: false,
                #[cfg(test)]
                waiting: None,
            }),
            not_full: Condvar::new(),
            not_empty: Condvar::new(),
        })
    }

    /// Lock the queue and try to enqueue without waiting for space.
    ///
    /// # Errors
    /// Returns the original item when full, closed, or poisoned.
    pub fn try_push(&self, item: T) -> Result<(), PushError<T>> {
        let Ok(mut state) = self.state.lock() else {
            return Err(PushError::Poisoned(item));
        };
        if state.closed {
            return Err(PushError::Closed(item));
        }
        state
            .queue
            .try_push(item)
            .map_err(|full| PushError::Full(full.into_item()))?;
        drop(state);
        self.not_empty.notify_one();
        Ok(())
    }

    /// Enqueue an item, waiting until space opens or the queue closes.
    ///
    /// # Errors
    /// Returns the original item if the queue closes or is poisoned while waiting.
    pub fn push(&self, mut item: T) -> Result<(), PushError<T>> {
        let Ok(mut state) = self.state.lock() else {
            return Err(PushError::Poisoned(item));
        };
        loop {
            if state.closed {
                return Err(PushError::Closed(item));
            }
            match state.queue.try_push(item) {
                Ok(()) => {
                    drop(state);
                    self.not_empty.notify_one();
                    return Ok(());
                }
                Err(full) => {
                    item = full.into_item();
                    #[cfg(test)]
                    tests::signal_wait(&mut state);
                    let Ok(next) = self.not_full.wait(state) else {
                        return Err(PushError::Poisoned(item));
                    };
                    state = next;
                }
            }
        }
    }

    /// After locking the queue, wait up to `timeout` for capacity or closure.
    ///
    /// Delegates deadline tracking across spurious wakeups to
    /// [`Condvar::wait_timeout_while`].
    ///
    /// # Errors
    /// Returns the original item on timeout, closure, or poison.
    pub fn push_timeout(&self, mut item: T, timeout: Duration) -> Result<(), PushError<T>> {
        let Ok(mut state) = self.state.lock() else {
            return Err(PushError::Poisoned(item));
        };
        if state.closed {
            return Err(PushError::Closed(item));
        }
        match state.queue.try_push(item) {
            Ok(()) => {
                drop(state);
                self.not_empty.notify_one();
                return Ok(());
            }
            Err(full) => item = full.into_item(),
        }
        if timeout.is_zero() {
            return Err(PushError::TimedOut(item));
        }
        #[cfg(test)]
        tests::signal_wait(&mut state);
        let Ok((mut state, _)) = self.not_full.wait_timeout_while(state, timeout, |current| {
            !current.closed && current.queue.len() == self.capacity
        }) else {
            return Err(PushError::Poisoned(item));
        };
        if state.closed {
            return Err(PushError::Closed(item));
        }
        state
            .queue
            .try_push(item)
            .map_err(|full| PushError::TimedOut(full.into_item()))?;
        drop(state);
        self.not_empty.notify_one();
        Ok(())
    }

    /// Lock the queue and pop the oldest item without waiting for data.
    ///
    /// # Errors
    /// Returns [`QueuePoisoned`] if the mutex is poisoned.
    pub fn try_pop(&self) -> Result<Option<T>, QueuePoisoned> {
        let mut state = self.state.lock().map_err(|_| QueuePoisoned)?;
        let item = state.queue.pop();
        if item.is_some() {
            drop(state);
            self.not_full.notify_one();
        }
        Ok(item)
    }

    /// Remove the oldest item, waiting until one arrives or the queue closes and drains.
    ///
    /// Returns `Ok(None)` only after the queue is closed and empty.
    ///
    /// # Errors
    /// Returns [`QueuePoisoned`] if the mutex is poisoned.
    pub fn pop(&self) -> Result<Option<T>, QueuePoisoned> {
        let mut state = self.state.lock().map_err(|_| QueuePoisoned)?;
        loop {
            if let Some(item) = state.queue.pop() {
                drop(state);
                self.not_full.notify_one();
                return Ok(Some(item));
            }
            if state.closed {
                return Ok(None);
            }
            #[cfg(test)]
            tests::signal_wait(&mut state);
            state = self.not_empty.wait(state).map_err(|_| QueuePoisoned)?;
        }
    }

    /// Close admission while allowing already queued items to drain in FIFO order.
    ///
    /// # Errors
    /// Returns [`QueuePoisoned`] if the mutex is poisoned.
    pub fn close(&self) -> Result<(), QueuePoisoned> {
        let mut state = self.state.lock().map_err(|_| QueuePoisoned)?;
        state.closed = true;
        drop(state);
        self.not_full.notify_all();
        self.not_empty.notify_all();
        Ok(())
    }

    /// Close admission, wake all waiting threads, and return every unstarted queued item.
    ///
    /// Items already dequeued by consumers remain owned by those consumers.
    ///
    /// # Errors
    /// Returns [`QueuePoisoned`] if the mutex is poisoned.
    pub fn abort(&self) -> Result<Vec<T>, QueuePoisoned> {
        let mut state = self.state.lock().map_err(|_| QueuePoisoned)?;
        state.closed = true;
        let mut drained = Vec::with_capacity(state.queue.len());
        while let Some(item) = state.queue.pop() {
            drained.push(item);
        }
        drop(state);
        self.not_full.notify_all();
        self.not_empty.notify_all();
        Ok(drained)
    }

    /// Number of currently queued items.
    ///
    /// # Errors
    /// Returns [`QueuePoisoned`] if the mutex is poisoned.
    pub fn len(&self) -> Result<usize, QueuePoisoned> {
        Ok(self.state.lock().map_err(|_| QueuePoisoned)?.queue.len())
    }

    /// Whether the queue currently holds no items.
    ///
    /// # Errors
    /// Returns [`QueuePoisoned`] if the mutex is poisoned.
    pub fn is_empty(&self) -> Result<bool, QueuePoisoned> {
        Ok(self
            .state
            .lock()
            .map_err(|_| QueuePoisoned)?
            .queue
            .is_empty())
    }

    /// Whether admission has been closed.
    ///
    /// # Errors
    /// Returns [`QueuePoisoned`] if the mutex is poisoned.
    pub fn is_closed(&self) -> Result<bool, QueuePoisoned> {
        Ok(self.state.lock().map_err(|_| QueuePoisoned)?.closed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::BTreeSet,
        sync::{Arc, mpsc},
        thread,
    };

    // Signal under the mutex so the test cannot close or drain before the wait starts.
    pub(super) fn signal_wait<T>(state: &mut State<T>) {
        if let Some(sender) = state.waiting.take() {
            sender.send(()).unwrap();
        }
    }

    fn observe_wait<T>(queue: &SyncBoundedQueue<T>) -> mpsc::Receiver<()> {
        let (sender, receiver) = mpsc::channel();
        queue.state.lock().unwrap().waiting = Some(sender);
        receiver
    }

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(
            SyncBoundedQueue::<String>::new(0),
            Err(ZeroCapacity)
        ));
    }

    #[test]
    fn full_try_push_returns_original_allocation_and_preserves_fifo() {
        let queue = SyncBoundedQueue::new(2).unwrap();
        queue.try_push(String::from("first")).unwrap();
        queue.try_push(String::from("second")).unwrap();

        let third = String::from("third");
        let ptr = third.as_ptr();
        let rejected = queue.try_push(third).unwrap_err();
        assert!(matches!(rejected, PushError::Full(_)));
        let recovered = rejected.into_item();
        assert_eq!(recovered.as_ptr(), ptr);

        assert_eq!(queue.try_pop().unwrap().as_deref(), Some("first"));
        queue.try_push(recovered).unwrap();
        assert_eq!(queue.try_pop().unwrap().as_deref(), Some("second"));
        assert_eq!(queue.try_pop().unwrap().as_deref(), Some("third"));
        assert_eq!(queue.try_pop().unwrap(), None);
    }

    #[test]
    fn close_wakes_blocked_producer_with_owned_item_and_drains_queued_work() {
        let queue = Arc::new(SyncBoundedQueue::new(1).unwrap());
        queue.try_push(String::from("queued")).unwrap();

        let waiting = observe_wait(&queue);
        let producer = {
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                let late = String::from("late");
                let ptr = late.as_ptr();
                let err = queue.push(late).unwrap_err();
                assert!(matches!(err, PushError::Closed(_)));
                let recovered = err.into_item();
                assert_eq!(recovered.as_ptr(), ptr);
                recovered
            })
        };

        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        queue.close().unwrap();

        assert_eq!(producer.join().unwrap(), "late");
        assert_eq!(queue.pop().unwrap().as_deref(), Some("queued"));
        assert_eq!(queue.pop().unwrap(), None);
    }

    #[test]
    fn abort_returns_unstarted_items_and_unblocks_waiting_consumer() {
        let queue = Arc::new(SyncBoundedQueue::new(2).unwrap());
        queue.try_push(1).unwrap();
        queue.try_push(2).unwrap();
        assert_eq!(queue.abort().unwrap(), [1, 2]);
        assert!(queue.is_empty().unwrap());
        assert!(queue.is_closed().unwrap());

        let rejected = queue.try_push(3).unwrap_err();
        assert!(matches!(rejected, PushError::Closed(3)));

        let open_empty = Arc::new(SyncBoundedQueue::<u8>::new(1).unwrap());
        let waiting = observe_wait(&open_empty);
        let consumer = {
            let q = Arc::clone(&open_empty);
            thread::spawn(move || q.pop())
        };
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(open_empty.abort().unwrap(), []);
        assert_eq!(consumer.join().unwrap(), Ok(None));
    }

    #[test]
    fn push_timeout_preserves_item_on_zero_and_elapsed_deadline() {
        let queue = SyncBoundedQueue::new(1).unwrap();
        queue
            .push_timeout(String::from("fast"), Duration::ZERO)
            .unwrap();

        let zero_wait = queue
            .push_timeout(String::from("zero"), Duration::ZERO)
            .unwrap_err();
        assert!(matches!(zero_wait, PushError::TimedOut(_)));
        assert_eq!(zero_wait.into_item(), "zero");

        let timed = queue
            .push_timeout(String::from("later"), Duration::from_millis(15))
            .unwrap_err();
        assert!(matches!(timed, PushError::TimedOut(_)));
        assert_eq!(timed.into_item(), "later");

        queue.close().unwrap();
        let closed_zero = queue
            .push_timeout(String::from("closed"), Duration::ZERO)
            .unwrap_err();
        assert!(matches!(closed_zero, PushError::Closed(_)));
        assert_eq!(closed_zero.into_item(), "closed");
    }

    #[test]
    fn push_timeout_returns_closed_item_when_closed_while_waiting() {
        let queue = Arc::new(SyncBoundedQueue::new(1).unwrap());
        queue.try_push(String::from("held")).unwrap();
        let waiting = observe_wait(&queue);
        let producer = {
            let q = Arc::clone(&queue);
            thread::spawn(move || {
                let item = String::from("waiting");
                let ptr = item.as_ptr();
                let err = q.push_timeout(item, Duration::from_secs(2)).unwrap_err();
                assert!(matches!(err, PushError::Closed(_)));
                let recovered = err.into_item();
                assert_eq!(recovered.as_ptr(), ptr);
                recovered
            })
        };
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        queue.close().unwrap();
        assert_eq!(producer.join().unwrap(), "waiting");
    }

    #[test]
    fn push_timeout_succeeds_when_consumer_frees_slot_before_deadline() {
        let queue = Arc::new(SyncBoundedQueue::new(1).unwrap());
        queue.try_push(1_u32).unwrap();
        let waiting = observe_wait(&queue);
        let consumer = {
            let q = Arc::clone(&queue);
            thread::spawn(move || {
                waiting.recv_timeout(Duration::from_secs(2)).unwrap();
                assert_eq!(q.pop(), Ok(Some(1)));
            })
        };
        queue.push_timeout(2, Duration::from_secs(2)).unwrap();
        consumer.join().unwrap();
        assert_eq!(queue.pop(), Ok(Some(2)));
    }

    #[test]
    fn poisoned_queue_returns_owned_item_and_typed_errors() {
        let queue = Arc::new(SyncBoundedQueue::new(2).unwrap());
        let poisoner = {
            let q = Arc::clone(&queue);
            thread::spawn(move || {
                let _guard = q.state.lock().unwrap();
                panic!("simulated panic while holding lock");
            })
        };
        assert!(poisoner.join().is_err());

        let err = queue.try_push(String::from("safe")).unwrap_err();
        assert!(matches!(err, PushError::Poisoned(_)));
        assert_eq!(format!("{err:?}"), "Poisoned { .. }");
        assert!(err.to_string().contains("poisoned"));
        assert_eq!(err.into_item(), "safe");
        let push_err = queue.push(String::from("p")).unwrap_err();
        assert!(matches!(push_err, PushError::Poisoned(_)));
        let timeout_err = queue
            .push_timeout(String::from("t"), Duration::from_millis(5))
            .unwrap_err();
        assert!(matches!(timeout_err, PushError::Poisoned(_)));
        assert_eq!(queue.try_pop(), Err(QueuePoisoned));
        assert_eq!(queue.pop(), Err(QueuePoisoned));
        assert_eq!(queue.close(), Err(QueuePoisoned));
        assert_eq!(queue.abort(), Err(QueuePoisoned));
        assert_eq!(queue.len(), Err(QueuePoisoned));
        assert_eq!(queue.is_empty(), Err(QueuePoisoned));
        assert_eq!(queue.is_closed(), Err(QueuePoisoned));
        assert!(QueuePoisoned.to_string().contains("poisoned"));
    }

    #[test]
    fn error_formatting_redacts_payload_and_describes_each_reason() {
        let cases = [
            (PushError::Full("secret"), "Full { .. }", "full"),
            (
                PushError::TimedOut("secret"),
                "TimedOut { .. }",
                "timed out",
            ),
            (PushError::Closed("secret"), "Closed { .. }", "closed"),
            (PushError::Poisoned("secret"), "Poisoned { .. }", "poisoned"),
        ];
        for (err, expected_debug, expected_text) in cases {
            assert_eq!(format!("{err:?}"), expected_debug);
            assert!(err.to_string().contains(expected_text));
            assert!(!err.to_string().contains("secret"));
            assert_eq!(err.into_item(), "secret");
        }
    }

    #[test]
    fn multiple_producers_and_consumers_transfer_every_item_exactly_once() {
        let queue = Arc::new(SyncBoundedQueue::new(4).unwrap());
        let producers: Vec<_> = (0_u32..4)
            .map(|worker| {
                let q = Arc::clone(&queue);
                thread::spawn(move || {
                    for offset in 0_u32..25 {
                        let value = worker.saturating_mul(100).saturating_add(offset);
                        q.push(value).unwrap();
                    }
                })
            })
            .collect();

        let consumers: Vec<_> = (0..3)
            .map(|_| {
                let q = Arc::clone(&queue);
                thread::spawn(move || {
                    let mut seen = Vec::new();
                    while let Some(value) = q.pop().unwrap() {
                        seen.push(value);
                    }
                    seen
                })
            })
            .collect();

        for p in producers {
            p.join().unwrap();
        }
        queue.close().unwrap();

        let mut received = Vec::new();
        for c in consumers {
            received.extend(c.join().unwrap());
        }
        let unique: BTreeSet<_> = received.iter().copied().collect();
        assert_eq!(received.len(), 100);
        assert_eq!(unique.len(), 100);
    }
}
