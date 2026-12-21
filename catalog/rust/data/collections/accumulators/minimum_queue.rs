//! Maintain a FIFO queue with an inexpensive minimum query.

struct Entry<T> {
    value: T,
    minimum: usize,
}

/// FIFO queue with cached stack minimum positions.
pub struct MinimumQueue<T: Ord> {
    incoming: Vec<Entry<T>>,
    outgoing: Vec<Entry<T>>,
}

impl<T: Ord> Default for MinimumQueue<T> {
    fn default() -> Self {
        Self {
            incoming: Vec::new(),
            outgoing: Vec::new(),
        }
    }
}

fn insert<T: Ord>(stack: &mut Vec<Entry<T>>, value: T) {
    let minimum = stack.last().map_or(stack.len(), |entry| {
        if value <= stack[entry.minimum].value {
            stack.len()
        } else {
            entry.minimum
        }
    });
    stack.push(Entry { value, minimum });
}

impl<T: Ord> MinimumQueue<T> {
    /// Append a value to the queue.
    pub fn push(&mut self, value: T) {
        insert(&mut self.incoming, value);
    }

    /// Remove and return the earliest inserted value that remains queued.
    pub fn pop(&mut self) -> Option<T> {
        if self.outgoing.is_empty() {
            while let Some(entry) = self.incoming.pop() {
                insert(&mut self.outgoing, entry.value);
            }
        }
        self.outgoing.pop().map(|entry| entry.value)
    }

    /// Borrow a minimum value among currently queued items.
    #[must_use]
    pub fn minimum(&self) -> Option<&T> {
        let incoming = self
            .incoming
            .last()
            .map(|entry| &self.incoming[entry.minimum].value);
        let outgoing = self
            .outgoing
            .last()
            .map(|entry| &self.outgoing[entry.minimum].value);
        match (incoming, outgoing) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        }
    }

    /// Count queued values.
    #[must_use]
    pub fn len(&self) -> usize {
        self.incoming.len().saturating_add(self.outgoing.len())
    }

    /// Check whether the queue contains no values.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.incoming.is_empty() && self.outgoing.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_fifo_and_minimum_through_stack_transfer() {
        let mut queue = MinimumQueue::default();
        for value in [4, 1, 3] {
            queue.push(value);
        }
        assert_eq!(queue.minimum(), Some(&1));
        assert_eq!(queue.pop(), Some(4));
        queue.push(0);
        assert_eq!(queue.minimum(), Some(&0));
        assert_eq!(queue.pop(), Some(1));
        assert_eq!(queue.pop(), Some(3));
        assert_eq!(queue.pop(), Some(0));
        assert!(queue.is_empty());
    }

    #[test]
    fn retains_duplicate_minima() {
        let mut queue = MinimumQueue::default();
        queue.push(1);
        queue.push(1);
        assert_eq!(queue.pop(), Some(1));
        assert_eq!(queue.minimum(), Some(&1));
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.pop(), Some(1));
        assert_eq!(queue.minimum(), None);
    }

    #[test]
    fn running_minimum_matches_a_fifo_scan_after_each_operation() {
        let mut queue = MinimumQueue::default();
        let mut reference = std::collections::VecDeque::new();
        for operation in [
            None,
            Some(4),
            Some(2),
            None,
            Some(3),
            Some(1),
            None,
            None,
            None,
        ] {
            if let Some(value) = operation {
                queue.push(value);
                reference.push_back(value);
            } else {
                assert_eq!(queue.pop(), reference.pop_front());
            }
            assert_eq!(queue.minimum(), reference.iter().min());
            assert_eq!(queue.len(), reference.len());
        }
    }
}
