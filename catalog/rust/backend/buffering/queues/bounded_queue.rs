//! Bounded first-in, first-out work queue with explicit backpressure.

use std::collections::VecDeque;
use std::fmt;

/// A queue must have positive capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("queue capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// An item rejected because the queue is full.
pub struct QueueFull<T> {
    item: T,
}

impl<T> QueueFull<T> {
    /// Recovers the rejected item for retry or alternative handling.
    pub fn into_item(self) -> T {
        self.item
    }
}

impl<T> fmt::Debug for QueueFull<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("QueueFull").finish_non_exhaustive()
    }
}

impl<T> fmt::Display for QueueFull<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("queue is full")
    }
}

impl<T> std::error::Error for QueueFull<T> {}

/// A FIFO queue that rejects new items at capacity.
///
/// Capacity bounds the number of stored items, independently of their size.
/// This in-memory queue uses exclusive mutable access and standard collection
/// allocation behavior.
///
/// ```
/// use app_components::bounded_queue::BoundedQueue;
/// let mut queue = BoundedQueue::new(1)?;
/// queue.try_push("first")?;
/// assert!(queue.try_push("second").is_err());
/// assert_eq!(queue.pop(), Some("first"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct BoundedQueue<T> {
    capacity: usize,
    items: VecDeque<T>,
}

impl<T> BoundedQueue<T> {
    /// Creates an empty queue with a positive item limit.
    ///
    /// # Errors
    /// Returns an error if capacity is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            items: VecDeque::new(),
        })
    }

    /// Appends an item to the queue.
    ///
    /// # Errors
    /// At capacity, returns the item inside the error without changing the queue.
    pub fn try_push(&mut self, item: T) -> Result<(), QueueFull<T>> {
        if self.items.len() == self.capacity {
            return Err(QueueFull { item });
        }
        self.items.push_back(item);
        Ok(())
    }

    /// Removes the oldest item, or returns `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    /// Returns the number of queued items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether there are no queued items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(BoundedQueue::<String>::new(0), Err(ZeroCapacity)));
    }

    #[test]
    fn new_queue_is_empty_and_pop_returns_none() {
        let mut queue = BoundedQueue::<String>::new(2).expect("positive capacity");
        assert!(queue.is_empty());
        assert_eq!(queue.pop(), None);
    }

    #[test]
    fn pops_items_in_insertion_order() {
        let mut queue = BoundedQueue::new(2).expect("positive capacity");
        queue
            .try_push(String::from("first"))
            .expect("first item fits");
        queue
            .try_push(String::from("second"))
            .expect("second item fits");

        assert_eq!(queue.len(), 2);
        assert_eq!(queue.pop().as_deref(), Some("first"));
        assert_eq!(queue.pop().as_deref(), Some("second"));
        assert_eq!(queue.pop(), None);
        assert!(queue.is_empty());
    }

    #[test]
    fn full_queue_returns_original_owned_item_for_retry() {
        let mut queue = BoundedQueue::new(2).expect("positive capacity");
        queue
            .try_push(String::from("first"))
            .expect("first item fits");
        queue
            .try_push(String::from("second"))
            .expect("second item fits");
        let third = String::from("third");
        let original_allocation = third.as_ptr();
        let rejected = queue.try_push(third).expect_err("queue is full");

        assert_eq!(queue.len(), 2);
        assert_eq!(queue.pop().as_deref(), Some("first"));

        let retry_item = rejected.into_item();
        assert_eq!(retry_item, "third");
        assert_eq!(retry_item.as_ptr(), original_allocation);
        queue
            .try_push(retry_item)
            .expect("space is available after pop");

        assert_eq!(queue.len(), 2);
        assert_eq!(queue.pop().as_deref(), Some("second"));
        assert_eq!(queue.pop().as_deref(), Some("third"));
        assert_eq!(queue.pop(), None);
        assert!(queue.is_empty());
    }

    #[test]
    fn single_slot_can_be_reused_after_pop() {
        let mut queue = BoundedQueue::new(1).expect("positive capacity");
        queue.try_push(1).expect("only slot is empty");
        assert_eq!(
            queue
                .try_push(2)
                .expect_err("only slot is occupied")
                .into_item(),
            2
        );
        assert_eq!(queue.pop(), Some(1));

        queue.try_push(3).expect("pop makes the slot available");
        assert_eq!(queue.pop(), Some(3));
    }
}
