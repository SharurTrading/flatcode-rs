//! Bounded in-memory history with oldest-first eviction.

use std::collections::VecDeque;
use std::fmt;

/// A ring buffer must have positive capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ring buffer capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// A circular buffer that retains the most recent items in insertion order.
///
/// Capacity bounds the item count. Pushes may evict the oldest item, which
/// is returned to the caller. Storage uses standard collection allocation behavior.
///
/// ```
/// use app_components::ring_buffer::RingBuffer;
/// let mut history = RingBuffer::new(2)?;
/// assert_eq!(history.push(1), None);
/// assert_eq!(history.push(2), None);
/// assert_eq!(history.push(3), Some(1));
/// assert_eq!(history.iter().copied().collect::<Vec<_>>(), [2, 3]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct RingBuffer<T> {
    capacity: usize,
    items: VecDeque<T>,
}

impl<T> RingBuffer<T> {
    /// Creates an empty buffer with a positive item limit.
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

    /// Adds the newest item, returning the evicted oldest item if full.
    pub fn push(&mut self, item: T) -> Option<T> {
        let evicted = if self.items.len() == self.capacity {
            self.items.pop_front()
        } else {
            None
        };
        self.items.push_back(item);
        evicted
    }

    /// Removes the oldest item, returning `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    /// Returns an iterator over retained items from oldest to newest.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &T> + DoubleEndedIterator {
        self.items.iter()
    }

    /// Returns the number of retained items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether there are no retained items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        assert!(matches!(RingBuffer::<String>::new(0), Err(ZeroCapacity)));
        let mut history = RingBuffer::new(3).unwrap();
        assert!(history.is_empty());
        assert_eq!(history.pop(), None);
        assert_eq!(history.push(1), None);
        assert_eq!(history.push(2), None);
        assert_eq!(history.push(3), None);
        assert_eq!(history.len(), 3);
        assert_eq!(history.push(4), Some(1));
        assert_eq!(history.push(5), Some(2));
        assert_eq!(history.len(), 3);
        assert_eq!(history.iter().copied().collect::<Vec<_>>(), [3, 4, 5]);
        assert_eq!(history.iter().rev().copied().collect::<Vec<_>>(), [5, 4, 3]);
        assert_eq!(history.pop(), Some(3));
        assert_eq!(history.push(6), None);
        assert_eq!(history.pop(), Some(4));
        assert_eq!(history.pop(), Some(5));
        assert_eq!(history.pop(), Some(6));
        assert_eq!(history.pop(), None);
        assert!(history.is_empty());

        let mut single = RingBuffer::new(1).unwrap();
        assert_eq!(single.push(String::from("old")), None);
        assert_eq!(single.push(String::from("new")).as_deref(), Some("old"));
        assert_eq!(single.pop().as_deref(), Some("new"));
    }
}
