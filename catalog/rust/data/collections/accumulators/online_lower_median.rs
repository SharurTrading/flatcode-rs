//! Maintain a lower median for an incrementally growing sequence.

use std::{cmp::Reverse, collections::BinaryHeap};

/// Incremental lower median backed by two balanced heaps.
pub struct OnlineLowerMedian<T: Ord> {
    lower: BinaryHeap<T>,
    upper: BinaryHeap<Reverse<T>>,
}

impl<T: Ord> Default for OnlineLowerMedian<T> {
    fn default() -> Self {
        Self {
            lower: BinaryHeap::new(),
            upper: BinaryHeap::new(),
        }
    }
}

impl<T: Ord> OnlineLowerMedian<T> {
    /// Insert an observation and restore the lower-middle partition.
    pub fn insert(&mut self, value: T) {
        if self.lower.peek().is_none_or(|median| &value <= median) {
            self.lower.push(value);
        } else {
            self.upper.push(Reverse(value));
        }
        if self.lower.len() < self.upper.len() {
            if let Some(Reverse(value)) = self.upper.pop() {
                self.lower.push(value);
            }
        } else if self.lower.len().saturating_sub(self.upper.len()) > 1
            && let Some(value) = self.lower.pop()
        {
            self.upper.push(Reverse(value));
        }
    }

    /// Borrow the current lower median, if any value has arrived.
    #[must_use]
    pub fn median(&self) -> Option<&T> {
        self.lower.peek()
    }

    /// Return number of stored values.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lower.len().saturating_add(self.upper.len())
    }

    /// Check whether no values have been inserted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lower.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_lower_median_for_odd_and_even_prefixes() {
        let mut median = OnlineLowerMedian::default();
        let mut observed = Vec::new();
        for value in [9, 1, 7, 3, 3, 10] {
            median.insert(value);
            observed.push(*median.median().expect("nonempty"));
        }
        assert_eq!(observed, [9, 1, 7, 3, 3, 3]);
        assert_eq!(median.len(), 6);
    }

    #[test]
    fn matches_sorted_reference_for_small_prefixes() {
        for encoded in 0..243_u32 {
            let mut median = OnlineLowerMedian::default();
            let mut sorted = Vec::new();
            let mut digits = encoded;
            for _ in 0..5 {
                let value = digits % 3;
                digits /= 3;
                median.insert(value);
                sorted.push(value);
                sorted.sort_unstable();
                assert_eq!(median.median(), sorted.get((sorted.len() - 1) / 2));
            }
        }
    }

    #[test]
    fn represents_empty_state_without_fabricated_median() {
        let median = OnlineLowerMedian::<i32>::default();
        assert!(median.is_empty());
        assert_eq!(median.median(), None);
    }
}
