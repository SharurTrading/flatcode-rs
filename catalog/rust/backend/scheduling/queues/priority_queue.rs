//! Bounded minimum-priority scheduling with FIFO tie handling.

use std::{
    collections::{BTreeMap, VecDeque},
    num::NonZeroUsize,
};

/// A fixed-capacity priority queue, with smaller priorities dispatched first.
///
/// Equal priorities are dequeued in insertion order.
#[derive(Debug)]
pub struct PriorityQueue<P, T> {
    buckets: BTreeMap<P, VecDeque<T>>,
    count: usize,
    capacity: NonZeroUsize,
}

impl<P: Ord + Clone, T> PriorityQueue<P, T> {
    /// Creates a bounded priority queue.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            buckets: BTreeMap::new(),
            count: 0,
            capacity,
        }
    }

    /// Inserts a prioritized item.
    ///
    /// # Errors
    /// Returns the original priority and item at capacity.
    pub fn try_push(&mut self, priority: P, item: T) -> Result<(), (P, T)> {
        if self.count == self.capacity.get() {
            return Err((priority, item));
        }
        self.buckets.entry(priority).or_default().push_back(item);
        self.count = self.count.saturating_add(1);
        Ok(())
    }

    /// Inspects the next priority without removing a value.
    #[must_use]
    pub fn next_priority(&self) -> Option<&P> {
        self.buckets.first_key_value().map(|(priority, _)| priority)
    }

    /// Removes the next priority and its oldest item.
    pub fn pop(&mut self) -> Option<(P, T)> {
        let mut entry = self.buckets.first_entry()?;
        let item = entry.get_mut().pop_front()?;
        let priority = if entry.get().is_empty() {
            entry.remove_entry().0
        } else {
            entry.key().clone()
        };
        self.count = self.count.saturating_sub(1);
        Some((priority, item))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pops_lowest_priority_first_and_preserves_order_for_ties() {
        let mut queue = PriorityQueue::new(NonZeroUsize::new(3).expect("nonzero test input"));
        queue.try_push(2, "later").expect("item fits in queue");
        queue.try_push(1, "first").expect("item fits in queue");
        queue.try_push(1, "second").expect("item fits in queue");
        assert_eq!(queue.try_push(0, "full"), Err((0, "full")));
        assert_eq!(queue.next_priority(), Some(&1));
        assert_eq!(queue.pop(), Some((1, "first")));
        assert_eq!(queue.pop(), Some((1, "second")));
        assert_eq!(queue.pop(), Some((2, "later")));
        assert_eq!(queue.pop(), None);
        assert_eq!(queue.next_priority(), None);
    }
}
