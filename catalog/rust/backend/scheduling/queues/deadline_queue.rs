//! Bounded ready-time and expiration scheduling with earliest-deadline dispatch.

use std::{collections::VecDeque, num::NonZeroUsize};

/// A scheduled item and its half-open eligibility window.
#[derive(Debug, PartialEq, Eq)]
pub struct DeadlineItem<T> {
    /// Inclusive earliest dispatch time.
    pub ready_at: u64,
    /// Exclusive expiration time.
    pub expires_at: u64,
    /// Work payload.
    pub value: T,
}

/// Dispatch result; expired work never leaves through the ready route.
#[derive(Debug, PartialEq, Eq)]
pub enum DeadlineDispatch<T> {
    /// Work eligible for execution.
    Ready(T),
    /// Work expired before dispatch.
    Expired(T),
}

/// Bounded queue that chooses expired items before ready ones, then earliest deadline.
#[derive(Debug)]
pub struct DeadlineQueue<T> {
    entries: VecDeque<DeadlineItem<T>>,
    capacity: NonZeroUsize,
}

impl<T> DeadlineQueue<T> {
    /// Creates a queue with a fixed item capacity.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            entries: VecDeque::new(),
            capacity,
        }
    }

    /// Schedules work within a nonempty half-open eligibility window.
    ///
    /// # Errors
    /// Returns the item if the window is empty/reversed or capacity is exhausted.
    pub fn try_push(&mut self, item: DeadlineItem<T>) -> Result<(), DeadlineItem<T>> {
        if item.ready_at >= item.expires_at || self.entries.len() == self.capacity.get() {
            return Err(item);
        }
        self.entries.push_back(item);
        Ok(())
    }

    /// Removes the eligible item with the earliest deadline, or an expired item first.
    ///
    /// Deadlines are exclusive, using the same caller-provided clock.
    pub fn pop(&mut self, now: u64) -> Option<DeadlineDispatch<T>> {
        let index = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, item)| item.ready_at <= now)
            .min_by_key(|(_, item)| item.expires_at)
            .map(|(index, _)| index)?;
        let item = self.entries.remove(index)?;
        if now >= item.expires_at {
            Some(DeadlineDispatch::Expired(item.value))
        } else {
            Some(DeadlineDispatch::Ready(item.value))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_ready_items_by_deadline_and_reports_expired_items() {
        let mut queue = DeadlineQueue::new(NonZeroUsize::new(4).expect("nonzero test input"));
        let item = |ready_at, expires_at, value| DeadlineItem {
            ready_at,
            expires_at,
            value,
        };
        assert_eq!(
            queue.try_push(item(9, 9, "empty")),
            Err(item(9, 9, "empty"))
        );
        queue
            .try_push(item(1, 20, "later"))
            .expect("item fits in queue");
        queue
            .try_push(item(2, 7, "urgent"))
            .expect("item fits in queue");
        queue
            .try_push(item(3, 7, "urgent tie"))
            .expect("item fits in queue");
        queue
            .try_push(item(9, 10, "future"))
            .expect("item fits in queue");
        assert_eq!(queue.try_push(item(0, 1, "full")), Err(item(0, 1, "full")));
        assert_eq!(queue.pop(0), None);
        assert_eq!(queue.pop(3), Some(DeadlineDispatch::Ready("urgent")));
        assert_eq!(queue.pop(7), Some(DeadlineDispatch::Expired("urgent tie")));
        assert_eq!(queue.pop(8), Some(DeadlineDispatch::Ready("later")));
        assert_eq!(queue.pop(8), None);
        assert_eq!(queue.pop(10), Some(DeadlineDispatch::Expired("future")));
        assert_eq!(queue.pop(u64::MAX), None);
    }
}
