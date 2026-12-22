//! Per-step attempt counting with a shared maximum per step.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// A ledger must allow at least one attempt per step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroMaxAttempts;

impl fmt::Display for ZeroMaxAttempts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("max attempts per step must be positive")
    }
}

impl std::error::Error for ZeroMaxAttempts {}

/// A step that has used every allowed attempt.
#[derive(PartialEq, Eq)]
pub struct AttemptsExhausted<K> {
    step: K,
    max_attempts: usize,
}

impl<K> AttemptsExhausted<K> {
    /// Returns the step whose attempts are exhausted.
    #[must_use]
    pub fn step(&self) -> &K {
        &self.step
    }

    /// Returns the per-step attempt limit that was reached.
    #[must_use]
    pub fn max_attempts(&self) -> usize {
        self.max_attempts
    }

    /// Recovers the step key for alternative handling.
    pub fn into_step(self) -> K {
        self.step
    }
}

impl<K> fmt::Debug for AttemptsExhausted<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AttemptsExhausted")
            .finish_non_exhaustive()
    }
}

impl<K> fmt::Display for AttemptsExhausted<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("step attempts exhausted")
    }
}

impl<K> std::error::Error for AttemptsExhausted<K> {}

/// Counts attempts per step against one shared per-step maximum.
#[derive(Debug)]
pub struct StepAttemptLedger<K: Eq + Hash + Clone> {
    max_attempts: usize,
    counts: HashMap<K, usize>,
}

impl<K: Eq + Hash + Clone> StepAttemptLedger<K> {
    /// Creates an empty ledger with a positive per-step attempt limit.
    ///
    /// # Errors
    /// Returns an error if `max_attempts_per_step` is zero.
    pub fn new(max_attempts_per_step: usize) -> Result<Self, ZeroMaxAttempts> {
        if max_attempts_per_step == 0 {
            return Err(ZeroMaxAttempts);
        }
        Ok(Self {
            max_attempts: max_attempts_per_step,
            counts: HashMap::new(),
        })
    }

    /// Records one attempt for a step, returning its 1-based number.
    ///
    /// # Errors
    /// Returns the step key inside the error, without changing any count,
    /// once the step has reached the per-step maximum.
    pub fn record_attempt(&mut self, step: K) -> Result<usize, AttemptsExhausted<K>> {
        let next = self.attempts(&step).saturating_add(1);
        if next > self.max_attempts {
            return Err(AttemptsExhausted {
                step,
                max_attempts: self.max_attempts,
            });
        }
        self.counts.insert(step, next);
        Ok(next)
    }

    /// Returns how many attempts a step has recorded; unknown steps read 0.
    #[must_use]
    pub fn attempts(&self, step: &K) -> usize {
        self.counts.get(step).map_or(0, |&count| count)
    }

    /// Returns how many attempts a step may still record.
    #[must_use]
    pub fn remaining_attempts(&self, step: &K) -> usize {
        self.max_attempts.saturating_sub(self.attempts(step))
    }

    /// Clears one step's count, returning whether it had any attempts.
    pub fn reset_step(&mut self, step: &K) -> bool {
        self.counts.remove(step).is_some()
    }

    /// Clears every step's count.
    pub fn reset_all(&mut self) {
        self.counts.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_max_attempts() {
        assert!(matches!(
            StepAttemptLedger::<String>::new(0),
            Err(ZeroMaxAttempts)
        ));
    }

    #[test]
    fn attempts_are_numbered_from_one() {
        let mut ledger = StepAttemptLedger::new(3).expect("positive maximum");
        assert_eq!(ledger.record_attempt("fetch"), Ok(1));
        assert_eq!(ledger.record_attempt("fetch"), Ok(2));
        assert_eq!(ledger.attempts(&"fetch"), 2);
        assert_eq!(ledger.remaining_attempts(&"fetch"), 1);
        assert_eq!(ledger.record_attempt("fetch"), Ok(3));
        assert_eq!(ledger.remaining_attempts(&"fetch"), 0);
    }

    #[test]
    fn exhaustion_reports_step_and_maximum_without_counting() {
        let mut ledger = StepAttemptLedger::new(1).expect("positive maximum");
        assert_eq!(ledger.record_attempt("fetch"), Ok(1));
        let error = ledger
            .record_attempt("fetch")
            .expect_err("second attempt exceeds maximum of one");
        assert_eq!(*error.step(), "fetch");
        assert_eq!(error.max_attempts(), 1);
        assert_eq!(error.into_step(), "fetch");
        assert_eq!(ledger.attempts(&"fetch"), 1);
        assert_eq!(ledger.remaining_attempts(&"fetch"), 0);
    }

    #[test]
    fn steps_are_counted_independently() {
        let mut ledger = StepAttemptLedger::new(2).expect("positive maximum");
        assert_eq!(ledger.record_attempt("a"), Ok(1));
        assert_eq!(ledger.record_attempt("a"), Ok(2));
        assert_eq!(ledger.record_attempt("b"), Ok(1));
        assert_eq!(ledger.attempts(&"a"), 2);
        assert_eq!(ledger.attempts(&"b"), 1);
        assert_eq!(ledger.attempts(&"never"), 0);
        assert_eq!(ledger.remaining_attempts(&"never"), 2);
    }

    #[test]
    fn reset_step_restores_attempts_for_that_step_only() {
        let mut ledger = StepAttemptLedger::new(1).expect("positive maximum");
        assert_eq!(ledger.record_attempt("a"), Ok(1));
        assert_eq!(ledger.record_attempt("b"), Ok(1));
        assert!(ledger.reset_step(&"a"));
        assert!(!ledger.reset_step(&"a"));
        assert!(!ledger.reset_step(&"never"));
        assert_eq!(ledger.record_attempt("a"), Ok(1));
        assert_eq!(ledger.attempts(&"b"), 1);
        assert_eq!(ledger.remaining_attempts(&"b"), 0);
    }

    #[test]
    fn reset_all_restores_every_step() {
        let mut ledger = StepAttemptLedger::new(1).expect("positive maximum");
        assert_eq!(ledger.record_attempt("a"), Ok(1));
        assert_eq!(ledger.record_attempt("b"), Ok(1));
        ledger.reset_all();
        assert_eq!(ledger.attempts(&"a"), 0);
        assert_eq!(ledger.attempts(&"b"), 0);
        assert_eq!(ledger.record_attempt("a"), Ok(1));
        assert_eq!(ledger.record_attempt("b"), Ok(1));
    }
}
