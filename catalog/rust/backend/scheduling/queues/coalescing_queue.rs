//! Bounded pending work with latest-value replacement per key.

use std::{collections::VecDeque, num::NonZeroUsize};

/// A queue containing no more than one pending value per key.
///
/// Replacement preserves the original queue position; it does not starve
/// keys whose updates arrive more slowly.
#[derive(Debug)]
pub struct CoalescingQueue<K, V> {
    entries: VecDeque<(K, V)>,
    capacity: NonZeroUsize,
}

impl<K: Eq, V> CoalescingQueue<K, V> {
    /// Creates an empty queue with a maximum distinct-key count.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            entries: VecDeque::new(),
            capacity,
        }
    }

    /// Inserts a key or replaces its pending value, returning any displaced value.
    ///
    /// # Errors
    /// Returns the original key and value if the queue is full and the key is new.
    pub fn submit(&mut self, key: K, value: V) -> Result<Option<V>, (K, V)> {
        if let Some((_, current)) = self.entries.iter_mut().find(|(active, _)| active == &key) {
            return Ok(Some(std::mem::replace(current, value)));
        }
        if self.entries.len() == self.capacity.get() {
            return Err((key, value));
        }
        self.entries.push_back((key, value));
        Ok(None)
    }

    /// Removes the oldest pending key and its newest value.
    pub fn pop(&mut self) -> Option<(K, V)> {
        self.entries.pop_front()
    }

    /// Removes a pending key and recovers its value.
    pub fn cancel(&mut self, key: &K) -> Option<V> {
        let index = self.entries.iter().position(|(active, _)| active == key)?;
        self.entries.remove(index).map(|(_, value)| value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_existing_keys_at_capacity_and_preserves_queue_order() {
        let mut queue = CoalescingQueue::new(NonZeroUsize::new(2).expect("nonzero test input"));
        assert_eq!(queue.submit("a", 1), Ok(None));
        assert_eq!(queue.submit("b", 2), Ok(None));
        assert_eq!(queue.submit("c", 3), Err(("c", 3)));
        assert_eq!(queue.submit("a", 4), Ok(Some(1)));
        assert_eq!(queue.pop(), Some(("a", 4)));
        assert_eq!(queue.submit("c", 3), Ok(None));
        assert_eq!(queue.cancel(&"b"), Some(2));
        assert_eq!(queue.cancel(&"b"), None);
        assert_eq!(queue.pop(), Some(("c", 3)));
        assert_eq!(queue.pop(), None);
    }
}
