//! Per-loop iteration counting with a shared maximum per loop.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// A loop bound must allow at least one iteration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroMaxIterations;

impl fmt::Display for ZeroMaxIterations {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("max iterations per loop must be positive")
    }
}

impl std::error::Error for ZeroMaxIterations {}

/// A loop that has used every allowed iteration.
#[derive(PartialEq, Eq)]
pub struct LoopLimitExceeded<K> {
    loop_key: K,
    max_iterations: usize,
}

impl<K> LoopLimitExceeded<K> {
    /// Returns the loop whose iteration limit was exceeded.
    #[must_use]
    pub fn loop_key(&self) -> &K {
        &self.loop_key
    }

    /// Returns the per-loop iteration limit that was reached.
    #[must_use]
    pub fn max_iterations(&self) -> usize {
        self.max_iterations
    }

    /// Recovers the loop key for alternative handling.
    pub fn into_key(self) -> K {
        self.loop_key
    }
}

impl<K> fmt::Debug for LoopLimitExceeded<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LoopLimitExceeded")
            .finish_non_exhaustive()
    }
}

impl<K> fmt::Display for LoopLimitExceeded<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("loop iteration limit exceeded")
    }
}

impl<K> std::error::Error for LoopLimitExceeded<K> {}

/// Bounds how many times each named workflow loop may be entered.
#[derive(Debug)]
pub struct BoundedLoop<K: Eq + Hash + Clone> {
    max_iterations: usize,
    counts: HashMap<K, usize>,
}

impl<K: Eq + Hash + Clone> BoundedLoop<K> {
    /// Creates a loop bound with a positive per-loop iteration limit.
    ///
    /// # Errors
    /// Returns an error if `max_iterations_per_loop` is zero.
    pub fn new(max_iterations_per_loop: usize) -> Result<Self, ZeroMaxIterations> {
        if max_iterations_per_loop == 0 {
            return Err(ZeroMaxIterations);
        }
        Ok(Self {
            max_iterations: max_iterations_per_loop,
            counts: HashMap::new(),
        })
    }

    /// Records entering a loop, returning its 1-based iteration number.
    ///
    /// # Errors
    /// Returns the loop key inside the error, without changing any count,
    /// once the loop has reached the per-loop maximum.
    pub fn enter(&mut self, loop_key: K) -> Result<usize, LoopLimitExceeded<K>> {
        let next = self.iterations(&loop_key).saturating_add(1);
        if next > self.max_iterations {
            return Err(LoopLimitExceeded {
                loop_key,
                max_iterations: self.max_iterations,
            });
        }
        self.counts.insert(loop_key, next);
        Ok(next)
    }

    /// Returns how many times a loop was entered; unknown loops read 0.
    #[must_use]
    pub fn iterations(&self, loop_key: &K) -> usize {
        self.counts.get(loop_key).map_or(0, |&count| count)
    }

    /// Clears one loop's count, returning whether it had any iterations.
    pub fn reset_loop(&mut self, loop_key: &K) -> bool {
        self.counts.remove(loop_key).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_max_iterations() {
        assert!(matches!(
            BoundedLoop::<String>::new(0),
            Err(ZeroMaxIterations)
        ));
    }

    #[test]
    fn iterations_are_numbered_from_one() {
        let mut bounded = BoundedLoop::new(3).expect("positive maximum");
        assert_eq!(bounded.enter("retry"), Ok(1));
        assert_eq!(bounded.enter("retry"), Ok(2));
        assert_eq!(bounded.iterations(&"retry"), 2);
        assert_eq!(bounded.enter("retry"), Ok(3));
        assert_eq!(bounded.iterations(&"retry"), 3);
    }

    #[test]
    fn limit_error_reports_key_and_maximum_without_counting() {
        let mut bounded = BoundedLoop::new(1).expect("positive maximum");
        assert_eq!(bounded.enter("retry"), Ok(1));
        let error = bounded
            .enter("retry")
            .expect_err("second entry exceeds maximum of one");
        assert_eq!(*error.loop_key(), "retry");
        assert_eq!(error.max_iterations(), 1);
        assert_eq!(error.into_key(), "retry");
        assert_eq!(bounded.iterations(&"retry"), 1);
    }

    #[test]
    fn loops_are_counted_independently() {
        let mut bounded = BoundedLoop::new(2).expect("positive maximum");
        assert_eq!(bounded.enter("outer"), Ok(1));
        assert_eq!(bounded.enter("outer"), Ok(2));
        assert_eq!(bounded.enter("inner"), Ok(1));
        assert_eq!(bounded.iterations(&"outer"), 2);
        assert_eq!(bounded.iterations(&"inner"), 1);
        assert_eq!(bounded.iterations(&"never"), 0);
    }

    #[test]
    fn reset_loop_restores_that_loop_only() {
        let mut bounded = BoundedLoop::new(1).expect("positive maximum");
        assert_eq!(bounded.enter("outer"), Ok(1));
        assert_eq!(bounded.enter("inner"), Ok(1));
        assert!(bounded.reset_loop(&"outer"));
        assert!(!bounded.reset_loop(&"outer"));
        assert!(!bounded.reset_loop(&"never"));
        assert_eq!(bounded.enter("outer"), Ok(1));
        assert_eq!(bounded.iterations(&"inner"), 1);
    }

    #[test]
    fn rejected_entry_can_succeed_after_reset() {
        let mut bounded = BoundedLoop::new(2).expect("positive maximum");
        assert_eq!(bounded.enter("poll"), Ok(1));
        assert_eq!(bounded.enter("poll"), Ok(2));
        let error = bounded.enter("poll").expect_err("third entry is rejected");
        assert_eq!(bounded.iterations(&"poll"), 2);
        assert!(bounded.reset_loop(error.loop_key()));
        assert_eq!(bounded.enter("poll"), Ok(1));
    }
}
