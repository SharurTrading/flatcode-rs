//! Admit sends to an in-flight window only while their deadline budget lives.

use std::fmt;
use std::hash::Hash;

use crate::deadline_budget::DeadlineBudget;
use crate::inflight_window::{InflightWindow, SendRejected, ZeroCapacity};

/// A dispatch rejected before or by the window, carrying its key back.
#[derive(PartialEq, Eq)]
pub enum DispatchRejected<K> {
    /// The deadline budget was already expired, so no slot was consumed.
    Expired(K),
    /// The in-flight window rejected the key as full or duplicate.
    Window(SendRejected<K>),
}

impl<K> DispatchRejected<K> {
    /// Recovers the rejected dispatch's key for retry or alternative handling.
    pub fn into_key(self) -> K {
        match self {
            Self::Expired(key) => key,
            Self::Window(rejected) => rejected.into_key(),
        }
    }
}

impl<K> fmt::Debug for DispatchRejected<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Expired(_) => formatter.write_str("Expired(..)"),
            Self::Window(rejected) => formatter.debug_tuple("Window").field(rejected).finish(),
        }
    }
}

impl<K> fmt::Display for DispatchRejected<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Expired(_) => formatter.write_str("deadline budget expired before dispatch"),
            Self::Window(rejected) => rejected.fmt(formatter),
        }
    }
}

impl<K> std::error::Error for DispatchRejected<K> {}

/// An [`InflightWindow`] that checks a [`DeadlineBudget`] before admission.
///
/// Expiry is checked first, so a dispatch whose budget has expired at
/// `now_tick` never consumes a window slot and is reported as
/// [`DispatchRejected::Expired`] even when the window is full or the key
/// is already in flight. A live dispatch then follows the window's own
/// rules, with duplicates reported before fullness.
#[derive(Debug)]
pub struct DeadlineDispatcher<K: Eq + Hash + Clone> {
    window: InflightWindow<K>,
}

impl<K: Eq + Hash + Clone> DeadlineDispatcher<K> {
    /// Creates an empty dispatcher with a positive in-flight limit.
    ///
    /// # Errors
    /// Returns an error if `window_capacity` is zero.
    pub fn new(window_capacity: usize) -> Result<Self, ZeroCapacity> {
        Ok(Self {
            window: InflightWindow::new(window_capacity)?,
        })
    }

    /// Records a send as in flight when its budget is still live.
    ///
    /// # Errors
    /// Returns the key inside [`DispatchRejected::Expired`] without
    /// changing the window when `budget` is expired at `now_tick`, or
    /// inside [`DispatchRejected::Window`] when the window rejects a
    /// live dispatch as duplicate or full.
    pub fn try_dispatch(
        &mut self,
        key: K,
        budget: &DeadlineBudget,
        now_tick: u64,
    ) -> Result<(), DispatchRejected<K>> {
        if budget.is_expired(now_tick) {
            return Err(DispatchRejected::Expired(key));
        }
        self.window.try_send(key).map_err(DispatchRejected::Window)
    }

    /// Acknowledges a send, freeing its slot; unknown keys return false.
    pub fn ack(&mut self, key: &K) -> bool {
        self.window.ack(key)
    }

    /// Returns how many more sends the window can accept.
    #[must_use]
    pub fn available(&self) -> usize {
        self.window.available()
    }

    /// Returns how many sends are currently unacknowledged.
    #[must_use]
    pub fn in_flight(&self) -> usize {
        self.window.in_flight()
    }

    /// Returns whether a key is currently in flight.
    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.window.contains(key)
    }

    /// Returns the maximum number of unacknowledged sends.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.window.capacity()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_zero_window_capacity() {
        assert_eq!(
            DeadlineDispatcher::<u8>::new(0).expect_err("zero capacity"),
            ZeroCapacity
        );
        let dispatcher = DeadlineDispatcher::<u8>::new(2).expect("positive capacity");
        assert_eq!(dispatcher.capacity(), 2);
        assert_eq!(dispatcher.available(), 2);
        assert_eq!(dispatcher.in_flight(), 0);
    }

    #[test]
    fn live_budget_dispatch_consumes_a_slot_until_ack() {
        let mut dispatcher = DeadlineDispatcher::new(1).expect("positive capacity");
        let budget = DeadlineBudget::new(0, 10);
        assert_eq!(dispatcher.try_dispatch("a", &budget, 9), Ok(()));
        assert!(dispatcher.contains(&"a"));
        assert_eq!(dispatcher.in_flight(), 1);
        assert_eq!(dispatcher.available(), 0);
        assert!(dispatcher.ack(&"a"));
        assert_eq!(dispatcher.in_flight(), 0);
        assert!(!dispatcher.ack(&"a"));
    }

    #[test]
    fn expired_budget_never_consumes_a_slot() {
        let mut dispatcher = DeadlineDispatcher::new(1).expect("positive capacity");
        let budget = DeadlineBudget::new(0, 10);
        // The deadline tick itself is already expired.
        assert_eq!(
            dispatcher.try_dispatch("a", &budget, 10),
            Err(DispatchRejected::Expired("a"))
        );
        assert_eq!(dispatcher.in_flight(), 0);
        assert_eq!(dispatcher.available(), 1);
        assert_eq!(dispatcher.try_dispatch("a", &budget, 9), Ok(()));
    }

    #[test]
    fn expiry_is_reported_before_window_fullness() {
        let mut dispatcher = DeadlineDispatcher::new(1).expect("positive capacity");
        let live = DeadlineBudget::new(0, 100);
        let expired = DeadlineBudget::new(0, 1);
        assert_eq!(dispatcher.try_dispatch("a", &live, 0), Ok(()));
        // Full window, but the expired budget is checked first.
        assert_eq!(
            dispatcher.try_dispatch("b", &expired, 5),
            Err(DispatchRejected::Expired("b"))
        );
        assert_eq!(dispatcher.in_flight(), 1);
    }

    #[test]
    fn full_window_rejects_live_dispatch_with_key_returned() {
        let mut dispatcher = DeadlineDispatcher::new(1).expect("positive capacity");
        let budget = DeadlineBudget::new(0, 100);
        assert_eq!(dispatcher.try_dispatch("a", &budget, 0), Ok(()));
        let rejected = dispatcher
            .try_dispatch("b", &budget, 0)
            .expect_err("window is full");
        assert_eq!(rejected, DispatchRejected::Window(SendRejected::Full("b")));
        assert_eq!(dispatcher.in_flight(), 1);
    }

    #[test]
    fn duplicate_key_is_a_window_rejection_and_key_is_recoverable() {
        let mut dispatcher = DeadlineDispatcher::new(2).expect("positive capacity");
        let budget = DeadlineBudget::new(0, 100);
        assert_eq!(dispatcher.try_dispatch("a", &budget, 0), Ok(()));
        let rejected = dispatcher
            .try_dispatch("a", &budget, 0)
            .expect_err("key already in flight");
        assert_eq!(
            rejected,
            DispatchRejected::Window(SendRejected::Duplicate("a"))
        );
        let expired = dispatcher
            .try_dispatch("z", &DeadlineBudget::new(0, 0), 0)
            .expect_err("zero budget is expired at its start");
        assert_eq!(expired.into_key(), "z");
        assert_eq!(dispatcher.in_flight(), 1);
    }
}
