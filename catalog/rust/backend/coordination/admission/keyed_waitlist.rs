//! FIFO admission waiters with identity deduplication.
use std::collections::VecDeque;
use std::num::NonZeroUsize;

/// Rejected waitlist join.
#[derive(Debug, PartialEq, Eq)]
pub enum JoinError<K> {
    /// The identity is already waiting.
    Duplicate(K),
    /// Waitlist has reached its cap.
    Full(K),
}

/// A bounded list of unique waiting identities.
#[derive(Debug)]
pub struct KeyedWaitlist<K> {
    capacity: NonZeroUsize,
    waiters: VecDeque<K>,
}
impl<K: Eq> KeyedWaitlist<K> {
    /// Creates an empty waitlist.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            waiters: VecDeque::new(),
        }
    }
    /// Adds a waiter at the end.
    /// # Errors
    /// Returns the identity if already waiting or at capacity.
    pub fn join(&mut self, key: K) -> Result<(), JoinError<K>> {
        if self.waiters.contains(&key) {
            return Err(JoinError::Duplicate(key));
        }
        if self.waiters.len() == self.capacity.get() {
            return Err(JoinError::Full(key));
        }
        self.waiters.push_back(key);
        Ok(())
    }
    /// Removes the oldest waiter.
    pub fn admit_next(&mut self) -> Option<K> {
        self.waiters.pop_front()
    }
    /// Removes a waiting identity while preserving remaining order.
    pub fn cancel(&mut self, key: &K) -> Option<K> {
        let index = self.waiters.iter().position(|waiting| waiting == key)?;
        self.waiters.remove(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_preserves_fifo_order_of_other_waiters() {
        let mut waitlist = KeyedWaitlist::new(NonZeroUsize::new(3).expect("positive"));
        assert_eq!(waitlist.join("a"), Ok(()));
        assert_eq!(waitlist.join("b"), Ok(()));
        assert_eq!(waitlist.join("c"), Ok(()));
        assert_eq!(waitlist.cancel(&"b"), Some("b"));
        assert_eq!(waitlist.admit_next(), Some("a"));
        assert_eq!(waitlist.admit_next(), Some("c"));
    }
    #[test]
    fn empty_waitlist_returns_no_admission_or_cancellation() {
        let mut waitlist = KeyedWaitlist::<u8>::new(NonZeroUsize::MIN);
        assert_eq!(waitlist.admit_next(), None);
        assert_eq!(waitlist.cancel(&1), None);
    }
    #[test]
    fn duplicate_and_capacity_rejection_do_not_change_waiting_order() {
        let mut waitlist = KeyedWaitlist::new(NonZeroUsize::MIN);
        assert_eq!(waitlist.join("a"), Ok(()));
        assert_eq!(waitlist.join("a"), Err(JoinError::Duplicate("a")));
        assert_eq!(waitlist.join("b"), Err(JoinError::Full("b")));
        assert_eq!(waitlist.admit_next(), Some("a"));
        assert_eq!(waitlist.join("b"), Ok(()));
    }
}
