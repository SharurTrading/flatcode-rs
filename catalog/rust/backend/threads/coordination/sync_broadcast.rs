//! Synchronous broadcast with bounded retained history and per-receiver cursors.

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Broadcast history must retain at least one value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("broadcast capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// Why a broadcast receive produced no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadcastError {
    /// No new value arrived before the timeout elapsed.
    Timeout,
    /// The receiver fell behind the retained window and skipped to its start.
    Lagged {
        /// Number of values skipped before the oldest retained value.
        missed: u64,
    },
}

impl fmt::Display for BroadcastError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timeout => formatter.write_str("timed out waiting for a broadcast value"),
            Self::Lagged { .. } => formatter.write_str("broadcast receiver lagged behind history"),
        }
    }
}

impl std::error::Error for BroadcastError {}

struct State<T> {
    history: VecDeque<(u64, T)>,
    next_sequence: u64,
}

struct Shared<T> {
    state: Mutex<State<T>>,
    published: Condvar,
    capacity: usize,
}

// History stays structurally valid if a clone or drop panics, and no caller
// code runs under the locks, so poisoned state is recovered here.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A broadcast hub retaining the most recent values for lagging receivers.
///
/// Publishing wakes every receiver. A new receiver sees only values
/// published after it subscribes. Share the hub through cloning or `Arc`;
/// receivers keep the shared history alive on their own.
pub struct SyncBroadcast<T> {
    shared: Arc<Shared<T>>,
}

impl<T> fmt::Debug for SyncBroadcast<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SyncBroadcast")
            .finish_non_exhaustive()
    }
}

impl<T> Clone for SyncBroadcast<T> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl<T: Clone> SyncBroadcast<T> {
    /// Creates a hub retaining up to `capacity` recent values.
    ///
    /// # Errors
    /// Returns [`ZeroCapacity`] when `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            shared: Arc::new(Shared {
                state: Mutex::new(State {
                    history: VecDeque::new(),
                    next_sequence: 0,
                }),
                published: Condvar::new(),
                capacity,
            }),
        })
    }

    /// Publishes a value to all current receivers and returns its sequence.
    ///
    /// Sequences start at zero and increase by one per publication. Only
    /// the newest `capacity` values stay available to lagging receivers.
    #[must_use]
    pub fn publish(&self, value: T) -> u64 {
        let sequence = {
            let mut state = lock(&self.shared.state);
            let sequence = state.next_sequence;
            state.next_sequence = state.next_sequence.saturating_add(1);
            state.history.push_back((sequence, value));
            while state.history.len() > self.shared.capacity {
                state.history.pop_front();
            }
            sequence
        };
        self.shared.published.notify_all();
        sequence
    }

    /// Creates a receiver that sees only values published from now on.
    #[must_use]
    pub fn subscribe(&self) -> BroadcastReceiver<T> {
        let next = lock(&self.shared.state).next_sequence;
        BroadcastReceiver {
            shared: Arc::clone(&self.shared),
            cursor: Mutex::new(next),
        }
    }
}

/// One subscriber's independent view of a [`SyncBroadcast`] hub.
///
/// Concurrent `recv_timeout` calls on one receiver are serialized, so each
/// value is delivered to that receiver at most once.
pub struct BroadcastReceiver<T> {
    shared: Arc<Shared<T>>,
    cursor: Mutex<u64>,
}

impl<T> fmt::Debug for BroadcastReceiver<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BroadcastReceiver")
            .finish_non_exhaustive()
    }
}

impl<T: Clone> BroadcastReceiver<T> {
    /// Waits up to `timeout` for this receiver's next value.
    ///
    /// # Errors
    /// Returns [`BroadcastError::Timeout`] if no value arrives in time, or
    /// [`BroadcastError::Lagged`] once when older values were evicted before
    /// this receiver read them; the next call then returns retained values.
    pub fn recv_timeout(&self, timeout: Duration) -> Result<T, BroadcastError> {
        fn take_at<T: Clone>(state: &State<T>, cursor: &mut u64) -> Result<Option<T>, u64> {
            if let Some((oldest, _)) = state.history.front()
                && *cursor < *oldest
            {
                let missed = oldest.saturating_sub(*cursor);
                *cursor = *oldest;
                return Err(missed);
            }
            Ok(state
                .history
                .iter()
                .find(|(sequence, _)| sequence == cursor)
                .map(|(_, value)| {
                    let value = value.clone();
                    *cursor = cursor.saturating_add(1);
                    value
                }))
        }

        let mut cursor = lock(&self.cursor);
        let state = lock(&self.shared.state);
        match take_at(&state, &mut cursor) {
            Ok(Some(value)) => return Ok(value),
            Ok(None) => {}
            Err(missed) => return Err(BroadcastError::Lagged { missed }),
        }
        if timeout.is_zero() {
            return Err(BroadcastError::Timeout);
        }
        // Delegate deadline tracking across spurious wakeups to the condvar.
        let wanted = *cursor;
        let (state, _) = self
            .shared
            .published
            .wait_timeout_while(state, timeout, |current| {
                let lagged = current
                    .history
                    .front()
                    .is_some_and(|(oldest, _)| wanted < *oldest);
                let ready = current
                    .history
                    .iter()
                    .any(|(sequence, _)| *sequence == wanted);
                !lagged && !ready
            })
            .unwrap_or_else(PoisonError::into_inner);
        match take_at(&state, &mut cursor) {
            Ok(Some(value)) => Ok(value),
            Ok(None) => Err(BroadcastError::Timeout),
            Err(missed) => Err(BroadcastError::Lagged { missed }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(SyncBroadcast::<u32>::new(0), Err(ZeroCapacity)));
    }

    #[test]
    fn two_receivers_read_independently_in_publish_order() {
        let hub = SyncBroadcast::new(4).expect("positive capacity");
        let first = hub.subscribe();
        let second = hub.subscribe();

        assert_eq!(hub.publish(10), 0);
        assert_eq!(hub.publish(20), 1);

        assert_eq!(first.recv_timeout(Duration::ZERO), Ok(10));
        assert_eq!(first.recv_timeout(Duration::ZERO), Ok(20));
        assert_eq!(second.recv_timeout(Duration::ZERO), Ok(10));
        assert_eq!(second.recv_timeout(Duration::ZERO), Ok(20));
    }

    #[test]
    fn values_published_before_subscribe_are_not_delivered() {
        let hub = SyncBroadcast::new(4).expect("positive capacity");
        assert_eq!(hub.publish(1), 0);

        let receiver = hub.subscribe();
        assert_eq!(
            receiver.recv_timeout(Duration::from_millis(10)),
            Err(BroadcastError::Timeout)
        );

        assert_eq!(hub.publish(2), 1);
        assert_eq!(receiver.recv_timeout(Duration::ZERO), Ok(2));
    }

    #[test]
    fn lagged_receiver_reports_missed_count_once_then_reads_retained() {
        let hub = SyncBroadcast::new(2).expect("positive capacity");
        let receiver = hub.subscribe();
        for value in 0_u32..5 {
            assert_eq!(hub.publish(value), u64::from(value));
        }

        assert_eq!(
            receiver.recv_timeout(Duration::ZERO),
            Err(BroadcastError::Lagged { missed: 3 })
        );
        assert_eq!(receiver.recv_timeout(Duration::ZERO), Ok(3));
        assert_eq!(receiver.recv_timeout(Duration::ZERO), Ok(4));
        assert_eq!(
            receiver.recv_timeout(Duration::ZERO),
            Err(BroadcastError::Timeout)
        );
    }

    #[test]
    fn timeout_leaves_cursor_unchanged_for_later_value() {
        let hub = SyncBroadcast::new(2).expect("positive capacity");
        let receiver = hub.subscribe();

        assert_eq!(
            receiver.recv_timeout(Duration::from_millis(10)),
            Err(BroadcastError::Timeout)
        );
        assert_eq!(hub.publish(9), 0);
        assert_eq!(receiver.recv_timeout(Duration::ZERO), Ok(9));
    }

    #[test]
    fn waiting_receiver_wakes_on_publish_from_another_thread() {
        let hub = SyncBroadcast::new(2).expect("positive capacity");
        let receiver = hub.subscribe();
        let publisher = hub.clone();
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(10));
            publisher.publish(5)
        });

        assert_eq!(receiver.recv_timeout(Duration::from_secs(2)), Ok(5));
        assert_eq!(handle.join().expect("publisher finishes"), 0);
    }
}
