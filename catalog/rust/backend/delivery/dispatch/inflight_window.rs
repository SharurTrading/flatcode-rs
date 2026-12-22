//! Fixed-size window of unacknowledged in-flight sends.

use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;

/// A window must hold at least one in-flight send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("inflight capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// A send rejected by the window, carrying its key back to the caller.
#[derive(PartialEq, Eq)]
pub enum SendRejected<K> {
    /// The window already holds `capacity` unacknowledged sends.
    Full(K),
    /// The same key is already in flight.
    Duplicate(K),
}

impl<K> SendRejected<K> {
    /// Recovers the rejected send's key for retry or alternative handling.
    pub fn into_key(self) -> K {
        match self {
            Self::Full(key) | Self::Duplicate(key) => key,
        }
    }
}

impl<K> fmt::Debug for SendRejected<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full(_) => formatter.write_str("Full(..)"),
            Self::Duplicate(_) => formatter.write_str("Duplicate(..)"),
        }
    }
}

impl<K> fmt::Display for SendRejected<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full(_) => formatter.write_str("inflight window is full"),
            Self::Duplicate(_) => formatter.write_str("key already in flight"),
        }
    }
}

impl<K> std::error::Error for SendRejected<K> {}

/// Bounds how many sends may await acknowledgement at once.
#[derive(Debug)]
pub struct InflightWindow<K: Eq + Hash + Clone> {
    capacity: usize,
    keys: HashSet<K>,
}

impl<K: Eq + Hash + Clone> InflightWindow<K> {
    /// Creates an empty window with a positive in-flight limit.
    ///
    /// # Errors
    /// Returns an error if `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            keys: HashSet::new(),
        })
    }

    /// Records a send as in flight.
    ///
    /// Duplicate keys are reported before fullness, so resending a key
    /// that is already in flight yields `Duplicate` even at capacity.
    ///
    /// # Errors
    /// Returns the key inside the error, without changing the window,
    /// when the key is already in flight or the window is full.
    pub fn try_send(&mut self, key: K) -> Result<(), SendRejected<K>> {
        if self.keys.contains(&key) {
            return Err(SendRejected::Duplicate(key));
        }
        if self.keys.len() == self.capacity {
            return Err(SendRejected::Full(key));
        }
        self.keys.insert(key);
        Ok(())
    }

    /// Acknowledges a send, freeing its slot; unknown keys return false.
    pub fn ack(&mut self, key: &K) -> bool {
        self.keys.remove(key)
    }

    /// Returns how many more sends the window can accept.
    #[must_use]
    pub fn available(&self) -> usize {
        self.capacity.saturating_sub(self.keys.len())
    }

    /// Returns how many sends are currently unacknowledged.
    #[must_use]
    pub fn in_flight(&self) -> usize {
        self.keys.len()
    }

    /// Returns whether a key is currently in flight.
    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.keys.contains(key)
    }

    /// Returns the maximum number of unacknowledged sends.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(
            InflightWindow::<String>::new(0),
            Err(ZeroCapacity)
        ));
    }

    #[test]
    fn sends_fill_the_window_and_report_counts() {
        let mut window = InflightWindow::new(2).expect("positive capacity");
        assert_eq!(window.capacity(), 2);
        assert_eq!(window.available(), 2);
        window.try_send("a").expect("slot available");
        window.try_send("b").expect("slot available");
        assert_eq!(window.in_flight(), 2);
        assert_eq!(window.available(), 0);
        assert!(window.contains(&"a"));
        assert!(!window.contains(&"c"));
    }

    #[test]
    fn full_window_rejects_and_returns_the_key() {
        let mut window = InflightWindow::new(1).expect("positive capacity");
        window.try_send("a").expect("slot available");
        let rejected = window.try_send("b").expect_err("window is full");
        assert_eq!(rejected, SendRejected::Full("b"));
        assert_eq!(rejected.into_key(), "b");
        assert_eq!(window.in_flight(), 1);
        assert!(window.contains(&"a"));
        assert!(!window.contains(&"b"));
    }

    #[test]
    fn duplicate_key_is_rejected_even_with_free_slots() {
        let mut window = InflightWindow::new(3).expect("positive capacity");
        window.try_send("a").expect("slot available");
        let rejected = window.try_send("a").expect_err("key already in flight");
        assert_eq!(rejected, SendRejected::Duplicate("a"));
        assert_eq!(rejected.into_key(), "a");
        assert_eq!(window.in_flight(), 1);
        assert_eq!(window.available(), 2);
    }

    #[test]
    fn duplicate_takes_precedence_over_full() {
        let mut window = InflightWindow::new(1).expect("positive capacity");
        window.try_send("a").expect("slot available");
        assert_eq!(window.try_send("a"), Err(SendRejected::Duplicate("a")));
        assert_eq!(window.in_flight(), 1);
    }

    #[test]
    fn ack_frees_a_slot_for_reuse_and_unknown_ack_is_false() {
        let mut window = InflightWindow::new(1).expect("positive capacity");
        window.try_send("a").expect("slot available");
        assert!(!window.ack(&"missing"));
        assert_eq!(window.in_flight(), 1);
        assert!(window.ack(&"a"));
        assert!(!window.ack(&"a"));
        assert_eq!(window.available(), 1);
        window.try_send("b").expect("ack freed the slot");
        assert!(window.contains(&"b"));
    }
}
