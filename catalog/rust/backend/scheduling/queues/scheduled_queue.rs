//! A bounded queue dispatching work only once its scheduled time arrives.

use std::num::NonZeroUsize;

use crate::priority_queue::PriorityQueue;

/// A queue ordered by absolute ready time, with FIFO ties.
#[derive(Debug)]
pub struct ScheduledQueue<T> {
    queue: PriorityQueue<u64, T>,
}

impl<T> ScheduledQueue<T> {
    /// Creates an empty scheduled queue.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            queue: PriorityQueue::new(capacity),
        }
    }

    /// Schedules an item at an absolute timestamp.
    ///
    /// # Errors
    /// Returns the original timestamp and item at capacity.
    pub fn schedule(&mut self, ready_at: u64, item: T) -> Result<(), (u64, T)> {
        self.queue.try_push(ready_at, item)
    }

    /// Returns the first scheduled timestamp, if any.
    #[must_use]
    pub fn next_due(&self) -> Option<u64> {
        self.queue.next_priority().copied()
    }

    /// Removes the earliest item if it is due at or before `now`.
    ///
    /// All timestamps use a common caller-supplied clock.
    pub fn pop_due(&mut self, now: u64) -> Option<(u64, T)> {
        if self.next_due()? <= now {
            self.queue.pop()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pops_only_due_items_and_preserves_order_for_equal_ticks() {
        let mut queue = ScheduledQueue::new(NonZeroUsize::new(3).expect("nonzero test input"));
        queue.schedule(10, "second").expect("queue has space");
        queue.schedule(1, "first").expect("queue has space");
        queue.schedule(10, "third").expect("queue has space");
        assert_eq!(queue.schedule(0, "full"), Err((0, "full")));
        assert_eq!(queue.next_due(), Some(1));
        assert_eq!(queue.pop_due(0), None);
        assert_eq!(queue.pop_due(1), Some((1, "first")));
        assert_eq!(queue.pop_due(9), None);
        assert_eq!(queue.pop_due(10), Some((10, "second")));
        assert_eq!(queue.pop_due(u64::MAX), Some((10, "third")));
        assert_eq!(queue.next_due(), None);
    }
}
