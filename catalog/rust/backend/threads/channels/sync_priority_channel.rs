//! Unbounded multi-producer priority channel with timed receives.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fmt;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// The channel mutex was poisoned by a panicked holder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelPoisoned;

impl fmt::Display for ChannelPoisoned {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("priority channel mutex is poisoned")
    }
}

impl std::error::Error for ChannelPoisoned {}

/// Why a send was rejected; preserves the item for retry or fallback.
pub enum SendError<T> {
    /// The channel mutex was poisoned by a panicked holder.
    Poisoned(T),
}

impl<T> SendError<T> {
    /// Recovers the rejected item.
    pub fn into_item(self) -> T {
        match self {
            Self::Poisoned(item) => item,
        }
    }
}

impl<T> fmt::Debug for SendError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Poisoned").finish_non_exhaustive()
    }
}

impl<T> fmt::Display for SendError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("priority channel mutex is poisoned")
    }
}

impl<T> std::error::Error for SendError<T> {}

/// Why a timed receive produced no item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecvTimeoutError {
    /// The deadline elapsed while the channel was empty.
    Timeout,
    /// The channel mutex was poisoned by a panicked holder.
    Poisoned,
}

impl fmt::Display for RecvTimeoutError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Timeout => "timed out waiting for a priority channel item",
            Self::Poisoned => "priority channel mutex is poisoned",
        })
    }
}

impl std::error::Error for RecvTimeoutError {}

struct Entry<T> {
    priority: u32,
    seq: u64,
    item: T,
}

// Higher priority first; within one priority the lower sequence (earlier
// send) first, so equal priorities stay FIFO.
impl<T> Ord for Entry<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.seq.cmp(&self.seq))
    }
}

impl<T> PartialOrd for Entry<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> PartialEq for Entry<T> {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority && self.seq == other.seq
    }
}

impl<T> Eq for Entry<T> {}

struct State<T> {
    heap: BinaryHeap<Entry<T>>,
    next_seq: u64,
}

/// An unbounded priority channel shared by reference across threads.
///
/// Higher numeric priorities are received first; items with equal
/// priority keep FIFO send order. The channel is unbounded, so `send`
/// never blocks, and a producer that outruns its consumers grows memory
/// without limit — bound the work upstream when that matters. There is
/// no close operation; receivers use timeouts to stop waiting.
pub struct SyncPriorityChannel<T> {
    state: Mutex<State<T>>,
    not_empty: Condvar,
}

impl<T> Default for SyncPriorityChannel<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SyncPriorityChannel<T> {
    /// Creates an empty channel.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Mutex::new(State {
                heap: BinaryHeap::new(),
                next_seq: 0,
            }),
            not_empty: Condvar::new(),
        }
    }

    /// Queues an item at the given priority without blocking.
    ///
    /// # Errors
    /// Returns the item unchanged when the mutex is poisoned.
    pub fn send(&self, priority: u32, item: T) -> Result<(), SendError<T>> {
        let Ok(mut state) = self.state.lock() else {
            return Err(SendError::Poisoned(item));
        };
        let seq = state.next_seq;
        state.next_seq = state.next_seq.saturating_add(1);
        state.heap.push(Entry {
            priority,
            seq,
            item,
        });
        drop(state);
        self.not_empty.notify_one();
        Ok(())
    }

    /// Takes the highest-priority item, waiting up to `timeout` for one.
    ///
    /// Deadline tracking across spurious wakeups delegates to
    /// [`Condvar::wait_timeout_while`]. A zero timeout only succeeds
    /// when an item is already queued.
    ///
    /// # Errors
    /// Returns [`RecvTimeoutError::Timeout`] when the deadline elapses
    /// on an empty channel, and [`RecvTimeoutError::Poisoned`] when the
    /// mutex is poisoned.
    pub fn recv_timeout(&self, timeout: Duration) -> Result<T, RecvTimeoutError> {
        let mut state = self.state.lock().map_err(|_| RecvTimeoutError::Poisoned)?;
        if let Some(entry) = state.heap.pop() {
            return Ok(entry.item);
        }
        if timeout.is_zero() {
            return Err(RecvTimeoutError::Timeout);
        }
        let (mut state, _) = self
            .not_empty
            .wait_timeout_while(state, timeout, |current| current.heap.is_empty())
            .map_err(|_| RecvTimeoutError::Poisoned)?;
        state
            .heap
            .pop()
            .map(|entry| entry.item)
            .ok_or(RecvTimeoutError::Timeout)
    }

    /// Takes the highest-priority item without waiting.
    ///
    /// # Errors
    /// Returns [`ChannelPoisoned`] when the mutex is poisoned.
    pub fn try_recv(&self) -> Result<Option<T>, ChannelPoisoned> {
        let mut state = self.state.lock().map_err(|_| ChannelPoisoned)?;
        Ok(state.heap.pop().map(|entry| entry.item))
    }

    /// Returns the number of queued items.
    ///
    /// # Errors
    /// Returns [`ChannelPoisoned`] when the mutex is poisoned.
    pub fn len(&self) -> Result<usize, ChannelPoisoned> {
        Ok(self.state.lock().map_err(|_| ChannelPoisoned)?.heap.len())
    }

    /// Returns whether no items are queued.
    ///
    /// # Errors
    /// Returns [`ChannelPoisoned`] when the mutex is poisoned.
    pub fn is_empty(&self) -> Result<bool, ChannelPoisoned> {
        Ok(self
            .state
            .lock()
            .map_err(|_| ChannelPoisoned)?
            .heap
            .is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, mpsc};
    use std::thread;

    #[test]
    fn empty_channel_times_out() {
        let channel: SyncPriorityChannel<u8> = SyncPriorityChannel::new();
        assert_eq!(
            channel.recv_timeout(Duration::ZERO),
            Err(RecvTimeoutError::Timeout)
        );
        assert_eq!(
            channel.recv_timeout(Duration::from_millis(10)),
            Err(RecvTimeoutError::Timeout)
        );
        assert_eq!(channel.try_recv(), Ok(None));
        assert_eq!(channel.len(), Ok(0));
        assert_eq!(channel.is_empty(), Ok(true));
    }

    #[test]
    fn higher_priority_is_received_first() {
        let channel = SyncPriorityChannel::new();
        send(&channel, 1, "low");
        send(&channel, 9, "high");
        send(&channel, 5, "mid");
        assert_eq!(channel.len(), Ok(3));
        assert_eq!(drain(&channel), vec!["high", "mid", "low"]);
    }

    #[test]
    fn equal_priorities_keep_fifo_order() {
        let channel = SyncPriorityChannel::new();
        for item in ["first", "second", "third"] {
            send(&channel, 4, item);
        }
        send(&channel, 7, "urgent");
        for item in ["fourth", "fifth"] {
            send(&channel, 4, item);
        }
        assert_eq!(
            drain(&channel),
            vec!["urgent", "first", "second", "third", "fourth", "fifth"]
        );
    }

    #[test]
    fn blocked_receiver_is_released_by_a_send() {
        let channel = Arc::new(SyncPriorityChannel::new());
        let (ready_sender, ready_receiver) = mpsc::channel::<()>();
        let thread_handle = {
            let channel = Arc::clone(&channel);
            thread::spawn(move || {
                ready_sender.send(()).expect("main thread is listening");
                channel.recv_timeout(Duration::from_secs(5))
            })
        };
        ready_receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("receiver thread started");
        send(&channel, 3, "payload");
        let outcome = thread_handle.join().expect("receiver thread panicked");
        assert_eq!(outcome, Ok("payload"));
    }

    #[test]
    fn queued_item_is_received_with_zero_timeout() {
        let channel = SyncPriorityChannel::new();
        send(&channel, 0, 42_u8);
        assert_eq!(channel.recv_timeout(Duration::ZERO), Ok(42));
    }

    #[test]
    fn poisoned_channel_returns_the_item_and_typed_errors() {
        let channel = Arc::new(SyncPriorityChannel::<String>::new());
        let poisoner = {
            let channel = Arc::clone(&channel);
            thread::spawn(move || {
                let _guard = channel.state.lock().expect("fresh lock");
                panic!("simulated panic while holding lock");
            })
        };
        assert!(poisoner.join().is_err());
        let rejected = channel
            .send(1, "safe".to_owned())
            .expect_err("poisoned channel rejects sends");
        assert_eq!(rejected.into_item(), "safe");
        assert_eq!(
            channel.recv_timeout(Duration::ZERO),
            Err(RecvTimeoutError::Poisoned)
        );
        assert_eq!(channel.try_recv(), Err(ChannelPoisoned));
        assert_eq!(channel.len(), Err(ChannelPoisoned));
        assert!(ChannelPoisoned.to_string().contains("poisoned"));
    }

    fn send<T>(channel: &SyncPriorityChannel<T>, priority: u32, item: T) {
        match channel.send(priority, item) {
            Ok(()) => {}
            Err(error) => panic!("send on a healthy channel: {error}"),
        }
    }

    fn drain<T>(channel: &SyncPriorityChannel<T>) -> Vec<T> {
        let mut items = Vec::new();
        while let Ok(Some(item)) = channel.try_recv() {
            items.push(item);
        }
        items
    }
}
