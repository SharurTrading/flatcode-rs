//! Bounded round-robin scheduling over keyed FIFO queues.

use std::{collections::VecDeque, num::NonZeroUsize};

/// Admission failed before consuming the supplied key and work.
#[derive(Debug, PartialEq, Eq)]
pub enum FairQueueError<K, V> {
    /// Total queue capacity is exhausted.
    Full(K, V),
    /// The per-key queue is at its own limit.
    KeyFull(K, V),
}

/// A bounded round-robin queue with a separate backlog cap per key.
///
/// Each active key takes one turn before returning to the rear.
#[derive(Debug)]
pub struct FairQueue<K, V> {
    buckets: VecDeque<(K, VecDeque<V>)>,
    total: usize,
    capacity: NonZeroUsize,
    per_key: NonZeroUsize,
}

impl<K: Eq + Clone, V> FairQueue<K, V> {
    /// Creates an empty queue with total and per-key bounds.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, per_key: NonZeroUsize) -> Self {
        Self {
            buckets: VecDeque::new(),
            total: 0,
            capacity,
            per_key,
        }
    }

    /// Appends work to its key's FIFO, joining the round robin if this is a new key.
    ///
    /// # Errors
    /// Returns the original key and item if either capacity would be exceeded.
    pub fn try_push(&mut self, key: K, value: V) -> Result<(), FairQueueError<K, V>> {
        if self.total == self.capacity.get() {
            return Err(FairQueueError::Full(key, value));
        }
        if let Some((_, items)) = self.buckets.iter_mut().find(|(active, _)| active == &key) {
            if items.len() == self.per_key.get() {
                return Err(FairQueueError::KeyFull(key, value));
            }
            items.push_back(value);
        } else {
            self.buckets.push_back((key, VecDeque::from([value])));
        }
        self.total = self.total.saturating_add(1);
        Ok(())
    }

    /// Whether any queued key meets the eligibility condition.
    pub fn has_matching(&self, mut eligible: impl FnMut(&K) -> bool) -> bool {
        self.buckets.iter().any(|(key, _)| eligible(key))
    }

    /// Removes the first eligible key's head and rotates that key if backlog remains.
    ///
    /// Ineligible keys retain their relative positions; an entirely blocked queue
    /// remains unchanged.
    pub fn pop_matching(&mut self, mut eligible: impl FnMut(&K) -> bool) -> Option<(K, V)> {
        let index = self.buckets.iter().position(|(key, _)| eligible(key))?;
        let (key, mut items) = self.buckets.remove(index)?;
        let value = items.pop_front()?;
        self.total = self.total.saturating_sub(1);
        if !items.is_empty() {
            self.buckets.push_back((key.clone(), items));
        }
        Some((key, value))
    }

    /// Removes the next round-robin item.
    pub fn pop(&mut self) -> Option<(K, V)> {
        self.pop_matching(|_| true)
    }

    /// Number of queued work items across all keys.
    #[must_use]
    pub fn len(&self) -> usize {
        self.total
    }

    /// Whether there are no queued work items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_total_and_per_key_capacity_and_rotates_keys() {
        let mut queue = FairQueue::new(
            NonZeroUsize::new(4).expect("nonzero test input"),
            NonZeroUsize::new(2).expect("nonzero test input"),
        );
        queue.try_push("a", 1).expect("item fits in queue");
        queue.try_push("a", 2).expect("item fits in queue");
        assert_eq!(queue.try_push("a", 3), Err(FairQueueError::KeyFull("a", 3)));
        queue.try_push("b", 3).expect("item fits in queue");
        queue.try_push("b", 4).expect("item fits in queue");
        assert_eq!(queue.try_push("c", 5), Err(FairQueueError::Full("c", 5)));
        assert!(queue.pop_matching(|_| false).is_none());
        assert_eq!(queue.len(), 4);
        assert_eq!(queue.pop_matching(|key| *key == "b"), Some(("b", 3)));
        assert_eq!(queue.pop(), Some(("a", 1)));
        assert_eq!(queue.pop(), Some(("b", 4)));
        queue.try_push("c", 5).expect("item fits in queue");
        assert_eq!(queue.pop(), Some(("a", 2)));
        assert_eq!(queue.pop(), Some(("c", 5)));
        assert!(queue.is_empty());
    }
}
