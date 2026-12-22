//! Bounded active set with a FIFO queue of waiting keys.

use std::collections::VecDeque;
use std::fmt;

/// Why an admission queue configuration was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionQueueConfigError {
    /// At least one active slot is required.
    ZeroMaxActive,
}

impl fmt::Display for AdmissionQueueConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("admission queue needs at least one active slot")
    }
}

impl std::error::Error for AdmissionQueueConfigError {}

/// A key was admitted or queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnterOutcome {
    /// The key holds an active slot now.
    Admitted,
    /// The key waits at this zero-based queue position.
    Queued {
        /// Zero-based position from the head of the queue.
        position: usize,
    },
}

/// Why a key could not enter; preserves the rejected key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnterError<K> {
    /// The key is already active or already waiting.
    AlreadyPresent(K),
    /// Every active slot and every waiter slot is taken.
    QueueFull(K),
}

impl<K> EnterError<K> {
    /// Recovers the rejected key.
    pub fn into_key(self) -> K {
        match self {
            Self::AlreadyPresent(key) | Self::QueueFull(key) => key,
        }
    }
}

impl<K: fmt::Debug> fmt::Display for EnterError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyPresent(_) => formatter.write_str("key is already present"),
            Self::QueueFull(_) => formatter.write_str("admission queue is full"),
        }
    }
}

impl<K: fmt::Debug> std::error::Error for EnterError<K> {}

/// What happened when a key left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaveOutcome<K> {
    /// An active key left; the head waiter, if any, took its slot.
    LeftActive {
        /// The waiter promoted into the freed slot, if one was waiting.
        promoted: Option<K>,
    },
    /// A waiting key left the queue.
    LeftQueue,
    /// The key was neither active nor waiting.
    NotPresent,
}

/// Admits up to `max_active` keys and queues up to `max_waiters` more.
///
/// When an active key leaves, the longest-waiting key is promoted at
/// once. Promotion ignores waiter age: expiry happens only through an
/// explicit [`Self::expire_waiters`] call, so a caller decides when
/// stale waiters are dropped instead of promoted.
#[derive(Debug)]
pub struct AdmissionQueue<K: Eq + Clone> {
    max_active: usize,
    max_waiters: usize,
    active: Vec<K>,
    waiters: VecDeque<(K, u64)>,
}

impl<K: Eq + Clone> AdmissionQueue<K> {
    /// Creates an admission queue. `max_waiters` may be zero.
    ///
    /// # Errors
    /// Returns [`AdmissionQueueConfigError::ZeroMaxActive`] when
    /// `max_active` is zero.
    pub fn new(max_active: usize, max_waiters: usize) -> Result<Self, AdmissionQueueConfigError> {
        if max_active == 0 {
            return Err(AdmissionQueueConfigError::ZeroMaxActive);
        }
        Ok(Self {
            max_active,
            max_waiters,
            active: Vec::new(),
            waiters: VecDeque::new(),
        })
    }

    /// Admits a key now, queues it, or rejects it with the key returned.
    ///
    /// `now_tick` is recorded only for queued keys and later drives
    /// [`Self::expire_waiters`].
    ///
    /// # Errors
    /// Returns [`EnterError::AlreadyPresent`] when the key is active or
    /// waiting, and [`EnterError::QueueFull`] when no slot remains.
    pub fn enter(&mut self, key: K, now_tick: u64) -> Result<EnterOutcome, EnterError<K>> {
        if self.active.contains(&key) || self.waiters.iter().any(|(waiting, _)| waiting == &key) {
            return Err(EnterError::AlreadyPresent(key));
        }
        if self.active.len() < self.max_active {
            self.active.push(key);
            return Ok(EnterOutcome::Admitted);
        }
        if self.waiters.len() < self.max_waiters {
            let position = self.waiters.len();
            self.waiters.push_back((key, now_tick));
            return Ok(EnterOutcome::Queued { position });
        }
        Err(EnterError::QueueFull(key))
    }

    /// Removes a key, promoting the head waiter when a slot frees.
    pub fn leave(&mut self, key: &K) -> LeaveOutcome<K> {
        if let Some(index) = self.active.iter().position(|active| active == key) {
            self.active.remove(index);
            let promoted = self.waiters.pop_front().map(|(waiting, _)| {
                self.active.push(waiting.clone());
                waiting
            });
            return LeaveOutcome::LeftActive { promoted };
        }
        if let Some(index) = self.waiters.iter().position(|(waiting, _)| waiting == key) {
            self.waiters.remove(index);
            return LeaveOutcome::LeftQueue;
        }
        LeaveOutcome::NotPresent
    }

    /// Drops waiters older than `max_wait_ticks` at `now_tick`.
    ///
    /// Age is `now_tick.saturating_sub(entered_tick)`, so a backward
    /// tick counts as age zero. A waiter expires only when its age is
    /// strictly greater than `max_wait_ticks`. Returns the removed keys
    /// in FIFO order. Active keys never expire here.
    pub fn expire_waiters(&mut self, now_tick: u64, max_wait_ticks: u64) -> Vec<K> {
        let mut removed = Vec::new();
        let mut kept: VecDeque<(K, u64)> = VecDeque::with_capacity(self.waiters.len());
        for (key, entered_tick) in self.waiters.drain(..) {
            if now_tick.saturating_sub(entered_tick) > max_wait_ticks {
                removed.push(key);
            } else {
                kept.push_back((key, entered_tick));
            }
        }
        self.waiters = kept;
        removed
    }

    /// Returns the number of active keys.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    /// Returns the number of waiting keys.
    #[must_use]
    pub fn waiter_count(&self) -> usize {
        self.waiters.len()
    }

    /// Returns a waiting key's zero-based queue position.
    ///
    /// Active and absent keys return `None`.
    #[must_use]
    pub fn position_of(&self, key: &K) -> Option<usize> {
        self.waiters.iter().position(|(waiting, _)| waiting == key)
    }

    /// Returns whether a key currently holds an active slot.
    #[must_use]
    pub fn is_active(&self, key: &K) -> bool {
        self.active.contains(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_active_slots_are_rejected_but_zero_waiters_are_fine() {
        assert_eq!(
            AdmissionQueue::<&str>::new(0, 3).expect_err("zero active"),
            AdmissionQueueConfigError::ZeroMaxActive
        );
        assert!(AdmissionQueue::<&str>::new(1, 0).is_ok());
    }

    #[test]
    fn keys_are_admitted_until_active_slots_fill_then_queue() {
        let mut queue = queue();
        assert_eq!(queue.enter("a", 0), Ok(EnterOutcome::Admitted));
        assert_eq!(queue.enter("b", 0), Ok(EnterOutcome::Admitted));
        assert_eq!(
            queue.enter("c", 5),
            Ok(EnterOutcome::Queued { position: 0 })
        );
        assert_eq!(
            queue.enter("d", 6),
            Ok(EnterOutcome::Queued { position: 1 })
        );
        assert_eq!(queue.active_count(), 2);
        assert_eq!(queue.waiter_count(), 2);
        assert_eq!(queue.position_of(&"d"), Some(1));
        assert_eq!(queue.position_of(&"a"), None);
    }

    #[test]
    fn duplicate_and_overflow_keys_are_returned() {
        let mut queue = queue();
        queue.enter("a", 0).expect("admitted");
        queue.enter("b", 0).expect("admitted");
        queue.enter("c", 0).expect("queued");
        queue.enter("d", 0).expect("queued");
        assert_eq!(queue.enter("a", 1), Err(EnterError::AlreadyPresent("a")));
        assert_eq!(queue.enter("c", 1), Err(EnterError::AlreadyPresent("c")));
        let full = queue.enter("e", 1).expect_err("queue is full");
        assert_eq!(full.into_key(), "e");
    }

    #[test]
    fn leaving_active_promotes_the_longest_waiting_key() {
        let mut queue = queue();
        for key in ["a", "b", "c", "d"] {
            queue.enter(key, 0).expect("fits");
        }
        assert_eq!(
            queue.leave(&"a"),
            LeaveOutcome::LeftActive {
                promoted: Some("c")
            }
        );
        assert!(queue.is_active(&"c"));
        assert_eq!(queue.position_of(&"d"), Some(0));
        assert_eq!(
            queue.leave(&"b"),
            LeaveOutcome::LeftActive {
                promoted: Some("d")
            }
        );
        assert_eq!(
            queue.leave(&"c"),
            LeaveOutcome::LeftActive { promoted: None }
        );
    }

    #[test]
    fn leaving_the_queue_and_absent_keys_are_distinct() {
        let mut queue = queue();
        for key in ["a", "b", "c"] {
            queue.enter(key, 0).expect("fits");
        }
        assert_eq!(queue.leave(&"c"), LeaveOutcome::LeftQueue);
        assert_eq!(queue.leave(&"missing"), LeaveOutcome::NotPresent);
        assert_eq!(queue.waiter_count(), 0);
        assert_eq!(queue.active_count(), 2);
    }

    #[test]
    fn expire_waiters_removes_only_stale_waiters_in_fifo_order() {
        let mut queue = AdmissionQueue::new(1, 4).expect("valid config");
        queue.enter("active", 0).expect("admitted");
        queue.enter("old", 0).expect("queued");
        queue.enter("edge", 5).expect("queued");
        queue.enter("fresh", 9).expect("queued");
        // At tick 15 with max wait 10: ages 15, 10, 6. Only age > 10 expires.
        assert_eq!(queue.expire_waiters(15, 10), vec!["old"]);
        assert_eq!(queue.position_of(&"edge"), Some(0));
        // A backward tick counts as age zero and expires nobody.
        assert_eq!(queue.expire_waiters(3, 10), Vec::<&str>::new());
        assert!(queue.is_active(&"active"));
    }

    fn queue() -> AdmissionQueue<&'static str> {
        AdmissionQueue::new(2, 2).expect("valid config")
    }
}
