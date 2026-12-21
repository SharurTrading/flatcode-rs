//! Retain the largest values seen in a stream with a fixed memory bound.

use std::{cmp::Reverse, collections::BinaryHeap};

/// Bounded set of top-valued observations, including multiplicity.
pub struct StreamTopValues<T: Ord> {
    limit: usize,
    values: BinaryHeap<Reverse<T>>,
}

impl<T: Ord> StreamTopValues<T> {
    /// Create an empty bounded collection.
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            values: BinaryHeap::new(),
        }
    }

    /// Consider a new observation and retain only the configured top count.
    pub fn insert(&mut self, value: T) {
        if self.values.len() < self.limit {
            self.values.push(Reverse(value));
        } else if self
            .values
            .peek()
            .is_some_and(|Reverse(smallest)| &value > smallest)
            && let Some(mut smallest) = self.values.peek_mut()
        {
            *smallest = Reverse(value);
        }
    }

    /// Consume the collection and return largest-to-smallest values.
    #[must_use]
    pub fn into_descending(self) -> Vec<T> {
        self.values
            .into_sorted_vec()
            .into_iter()
            .map(|Reverse(value)| value)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_top_values_with_multiplicity() {
        let mut top = StreamTopValues::new(3);
        for value in [8, 2, 9, 8, 3, 0] {
            top.insert(value);
        }
        assert_eq!(top.into_descending(), [9, 8, 8]);
    }

    #[test]
    fn supports_zero_and_underfilled_limits() {
        let mut zero = StreamTopValues::new(0);
        zero.insert(9);
        assert_eq!(zero.into_descending(), Vec::<i32>::new());
        let mut top = StreamTopValues::new(4);
        top.insert(2);
        top.insert(5);
        assert_eq!(top.into_descending(), [5, 2]);
    }

    #[test]
    fn every_capacity_matches_a_descending_sort_with_duplicates() {
        let values = [5, 1, 4, 3, 5, 0, 2];
        let mut ranked = values;
        ranked.sort_unstable_by(|left, right| right.cmp(left));
        for limit in 0..=values.len() {
            let mut top = StreamTopValues::new(limit);
            for value in values {
                top.insert(value);
            }
            assert_eq!(top.into_descending(), ranked[..limit]);
        }
    }
}
