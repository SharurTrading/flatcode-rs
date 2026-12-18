//! Bounded FIFO admission based on caller-defined item weights.

use std::{collections::VecDeque, num::NonZeroUsize};

/// A rejected weighted item retains its weight and payload.
#[derive(Debug, PartialEq, Eq)]
pub enum WeightRejected<T> {
    /// The single item can never fit this queue.
    TooHeavy(NonZeroUsize, T),
    /// The item could fit when current occupancy decreases.
    Full(NonZeroUsize, T),
}

/// A FIFO whose total pending weight is bounded independently of item sizes.
#[derive(Debug)]
pub struct WeightedQueue<T> {
    entries: VecDeque<(NonZeroUsize, T)>,
    total: usize,
    capacity: NonZeroUsize,
}

impl<T> WeightedQueue<T> {
    /// Creates an empty queue with a positive weight budget.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            entries: VecDeque::new(),
            total: 0,
            capacity,
        }
    }

    /// Appends work if its weight fits the remaining budget.
    ///
    /// # Errors
    /// Returns the original weight and payload on either rejection.
    pub fn try_push(&mut self, weight: NonZeroUsize, item: T) -> Result<(), WeightRejected<T>> {
        if weight > self.capacity {
            return Err(WeightRejected::TooHeavy(weight, item));
        }
        if weight.get() > self.capacity.get().saturating_sub(self.total) {
            return Err(WeightRejected::Full(weight, item));
        }
        self.entries.push_back((weight, item));
        self.total = self.total.saturating_add(weight.get());
        Ok(())
    }

    /// Removes the oldest entry, freeing its weight.
    pub fn pop(&mut self) -> Option<(NonZeroUsize, T)> {
        let (weight, item) = self.entries.pop_front()?;
        self.total = self.total.saturating_sub(weight.get());
        Some((weight, item))
    }

    /// Total admitted weight.
    #[must_use]
    pub fn weight(&self) -> usize {
        self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let weight = |n| NonZeroUsize::new(n).unwrap();
        let mut queue = WeightedQueue::new(weight(5));
        queue.try_push(weight(2), "first").unwrap();
        queue.try_push(weight(3), "second").unwrap();
        assert_eq!(queue.weight(), 5);
        assert_eq!(
            queue.try_push(weight(1), "retry"),
            Err(WeightRejected::Full(weight(1), "retry"))
        );
        assert_eq!(
            queue.try_push(weight(6), "oversized"),
            Err(WeightRejected::TooHeavy(weight(6), "oversized"))
        );
        assert_eq!(queue.pop(), Some((weight(2), "first")));
        assert_eq!(queue.weight(), 3);
        queue.try_push(weight(2), "third").unwrap();
        assert_eq!(queue.pop(), Some((weight(3), "second")));
        assert_eq!(queue.pop(), Some((weight(2), "third")));
        assert_eq!(queue.weight(), 0);
        assert_eq!(queue.pop(), None);
        let mut queue = WeightedQueue::new(weight(usize::MAX));
        queue.try_push(weight(usize::MAX), ()).unwrap();
        assert!(matches!(
            queue.try_push(weight(1), ()),
            Err(WeightRejected::Full(..))
        ));
    }
}
