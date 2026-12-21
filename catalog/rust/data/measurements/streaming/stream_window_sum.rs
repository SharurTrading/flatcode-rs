//! Maintain the exact sum of a fixed-count rolling window over incoming signed observations.

use std::{collections::VecDeque, num::NonZeroUsize};

/// Rolling signed sum over at most the configured observation count.
pub struct StreamWindowSum {
    samples: VecDeque<i64>,
    capacity: NonZeroUsize,
    sum: i128,
}

impl StreamWindowSum {
    /// Create an empty rolling window.
    #[must_use]
    pub const fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            samples: VecDeque::new(),
            sum: 0,
        }
    }

    /// Add a sample and evict the earliest one when the window is full.
    // The sum of at most usize::MAX i64 values fits i128 on supported hosts.
    #[allow(clippy::arithmetic_side_effects)]
    pub fn push(&mut self, sample: i64) {
        if self.samples.len() == self.capacity.get()
            && let Some(prior) = self.samples.pop_front()
        {
            self.sum -= i128::from(prior);
        }
        self.samples.push_back(sample);
        self.sum += i128::from(sample);
    }

    /// Return the exact sum of retained observations.
    #[must_use]
    pub const fn sum(&self) -> i128 {
        self.sum
    }

    /// Return the current observation count.
    #[must_use]
    pub fn count(&self) -> usize {
        self.samples.len()
    }

    /// Return whether the configured observation count has been reached.
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.samples.len() == self.capacity.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_oldest_after_window_fills() {
        let mut window = StreamWindowSum::new(NonZeroUsize::new(2).expect("positive"));
        window.push(5);
        assert_eq!(
            (window.sum(), window.count(), window.is_full()),
            (5, 1, false)
        );
        window.push(-2);
        assert_eq!(
            (window.sum(), window.count(), window.is_full()),
            (3, 2, true)
        );
        window.push(4);
        assert_eq!((window.sum(), window.count()), (2, 2));
    }

    #[test]
    fn widens_sum_of_extreme_samples() {
        let mut window = StreamWindowSum::new(NonZeroUsize::new(2).expect("positive"));
        window.push(i64::MAX);
        window.push(i64::MAX);
        assert_eq!(window.sum(), i128::from(i64::MAX) * 2);
    }
}
