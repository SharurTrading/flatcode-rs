//! A shared deque with owner pops at one end and stealing at the other.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A thread-safe work deque: the owner pushes and pops at the back while
/// other workers steal the oldest items from the front.
///
/// Owner pops are last-in, first-out, which keeps the owner's newest work
/// hot; steals are first-in, first-out, which takes the oldest and usually
/// largest remaining work. A mutex serializes every operation, so each item
/// leaves the deque exactly once. Poisoned state is recovered because the
/// deque holds plain data and no caller code runs under the lock.
#[derive(Debug)]
pub struct WorkDeque<T> {
    items: Mutex<VecDeque<T>>,
}

impl<T> Default for WorkDeque<T> {
    fn default() -> Self {
        Self {
            items: Mutex::new(VecDeque::new()),
        }
    }
}

impl<T> WorkDeque<T> {
    /// Creates an empty deque.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes an item onto the owner end (the back).
    pub fn push(&self, item: T) {
        self.lock().push_back(item);
    }

    /// Pops the newest item from the owner end, or `None` if empty.
    pub fn pop(&self) -> Option<T> {
        self.lock().pop_back()
    }

    /// Steals the oldest item from the front, or `None` if empty.
    pub fn steal(&self) -> Option<T> {
        self.lock().pop_front()
    }

    /// Returns the number of items currently in the deque.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    /// Returns whether the deque holds no items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    fn lock(&self) -> MutexGuard<'_, VecDeque<T>> {
        // Plain deque data stays valid after a panicked holder; recover it.
        self.items.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn new_deque_is_empty_at_both_ends() {
        let deque = WorkDeque::<u32>::new();
        assert!(deque.is_empty());
        assert_eq!(deque.len(), 0);
        assert_eq!(deque.pop(), None);
        assert_eq!(deque.steal(), None);
    }

    #[test]
    fn owner_pop_takes_newest_first() {
        let deque = WorkDeque::new();
        deque.push(1);
        deque.push(2);
        deque.push(3);

        assert_eq!(deque.pop(), Some(3));
        assert_eq!(deque.pop(), Some(2));
        assert_eq!(deque.pop(), Some(1));
        assert_eq!(deque.pop(), None);
    }

    #[test]
    fn steal_takes_oldest_first() {
        let deque = WorkDeque::new();
        deque.push(1);
        deque.push(2);
        deque.push(3);

        assert_eq!(deque.steal(), Some(1));
        assert_eq!(deque.steal(), Some(2));
        assert_eq!(deque.steal(), Some(3));
        assert_eq!(deque.steal(), None);
    }

    #[test]
    fn pop_and_steal_meet_in_the_middle_without_overlap() {
        let deque = WorkDeque::new();
        for value in 1_u32..=5 {
            deque.push(value);
        }

        assert_eq!(deque.pop(), Some(5));
        assert_eq!(deque.steal(), Some(1));
        assert_eq!(deque.len(), 3);
        assert_eq!(deque.pop(), Some(4));
        assert_eq!(deque.steal(), Some(2));
        assert_eq!(deque.pop(), Some(3));
        assert!(deque.is_empty());
        assert_eq!(deque.steal(), None);
    }

    #[test]
    fn single_item_can_be_taken_from_either_end_once() {
        let deque = WorkDeque::new();
        deque.push(7);
        assert_eq!(deque.steal(), Some(7));
        assert_eq!(deque.pop(), None);

        deque.push(8);
        assert_eq!(deque.pop(), Some(8));
        assert_eq!(deque.steal(), None);
    }

    #[test]
    fn two_threads_steal_every_item_exactly_once() {
        let deque = Arc::new(WorkDeque::new());
        for value in 0_u32..100 {
            deque.push(value);
        }
        let collected = Arc::new(Mutex::new(Vec::new()));

        let handles: Vec<_> = (0..2)
            .map(|_| {
                let deque = Arc::clone(&deque);
                let collected = Arc::clone(&collected);
                std::thread::spawn(move || {
                    while let Some(value) = deque.steal() {
                        collected
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push(value);
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("stealer finishes");
        }

        let mut stolen = collected
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        stolen.sort_unstable();
        let expected: Vec<u32> = (0_u32..100).collect();
        assert_eq!(stolen, expected);
        assert!(deque.is_empty());
    }
}
