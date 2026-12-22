//! Per-step workflow deadlines in caller-supplied clock ticks.

use std::collections::HashMap;
use std::hash::Hash;

/// Stores at most one deadline tick per workflow step.
#[derive(Debug)]
pub struct WorkflowDeadlines<K: Eq + Hash + Clone> {
    deadlines: HashMap<K, u64>,
}

impl<K: Eq + Hash + Clone> Default for WorkflowDeadlines<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> WorkflowDeadlines<K> {
    /// Creates an empty deadline table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            deadlines: HashMap::new(),
        }
    }

    /// Sets a step's deadline, returning the previous deadline if any.
    pub fn set_deadline(&mut self, step: K, deadline_tick: u64) -> Option<u64> {
        self.deadlines.insert(step, deadline_tick)
    }

    /// Removes a step's deadline, returning it if it existed.
    pub fn clear(&mut self, step: &K) -> Option<u64> {
        self.deadlines.remove(step)
    }

    /// Returns a step's deadline tick, if one is set.
    #[must_use]
    pub fn deadline(&self, step: &K) -> Option<u64> {
        self.deadlines.get(step).copied()
    }

    /// Returns ticks left until a step's deadline at `now_tick`.
    ///
    /// The result saturates at 0 once the deadline is reached or passed,
    /// and is `None` when the step has no deadline.
    #[must_use]
    pub fn remaining_ticks(&self, step: &K, now_tick: u64) -> Option<u64> {
        self.deadline(step)
            .map(|deadline| deadline.saturating_sub(now_tick))
    }

    /// Returns whether `now_tick` is strictly past a step's deadline.
    ///
    /// Exactly at the deadline is not overdue, and a step without a
    /// deadline is never overdue.
    #[must_use]
    pub fn is_overdue(&self, step: &K, now_tick: u64) -> bool {
        self.deadline(step)
            .is_some_and(|deadline| now_tick > deadline)
    }

    /// Returns every step whose deadline is strictly before `now_tick`.
    ///
    /// The order of the returned steps is unspecified.
    #[must_use]
    pub fn overdue_steps(&self, now_tick: u64) -> Vec<K> {
        self.deadlines
            .iter()
            .filter(|(_, deadline)| now_tick > **deadline)
            .map(|(step, _)| step.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_deadline_returns_previous_value() {
        let mut deadlines = WorkflowDeadlines::new();
        assert_eq!(deadlines.set_deadline("pay", 100), None);
        assert_eq!(deadlines.deadline(&"pay"), Some(100));
        assert_eq!(deadlines.set_deadline("pay", 150), Some(100));
        assert_eq!(deadlines.deadline(&"pay"), Some(150));
        assert_eq!(deadlines.deadline(&"other"), None);
    }

    #[test]
    fn clear_returns_and_removes_the_deadline() {
        let mut deadlines = WorkflowDeadlines::new();
        assert_eq!(deadlines.set_deadline("pay", 100), None);
        assert_eq!(deadlines.clear(&"pay"), Some(100));
        assert_eq!(deadlines.deadline(&"pay"), None);
        assert_eq!(deadlines.clear(&"pay"), None);
        assert!(!deadlines.is_overdue(&"pay", 1_000));
    }

    #[test]
    fn remaining_ticks_saturates_at_and_past_deadline() {
        let mut deadlines = WorkflowDeadlines::new();
        assert_eq!(deadlines.set_deadline("pay", 100), None);
        assert_eq!(deadlines.remaining_ticks(&"pay", 40), Some(60));
        assert_eq!(deadlines.remaining_ticks(&"pay", 100), Some(0));
        assert_eq!(deadlines.remaining_ticks(&"pay", 250), Some(0));
        assert_eq!(deadlines.remaining_ticks(&"missing", 10), None);
    }

    #[test]
    fn exactly_at_deadline_is_not_overdue() {
        let mut deadlines = WorkflowDeadlines::new();
        assert_eq!(deadlines.set_deadline("pay", 100), None);
        assert!(!deadlines.is_overdue(&"pay", 99));
        assert!(!deadlines.is_overdue(&"pay", 100));
        assert!(deadlines.is_overdue(&"pay", 101));
        assert!(!deadlines.is_overdue(&"missing", u64::MAX));
    }

    #[test]
    fn overdue_steps_lists_only_strictly_past_steps() {
        let mut deadlines = WorkflowDeadlines::new();
        assert_eq!(deadlines.set_deadline("early", 10), None);
        assert_eq!(deadlines.set_deadline("boundary", 50), None);
        assert_eq!(deadlines.set_deadline("late", 90), None);
        assert_eq!(deadlines.overdue_steps(5), Vec::<&str>::new());
        let mut overdue = deadlines.overdue_steps(50);
        overdue.sort_unstable();
        assert_eq!(overdue, vec!["early"]);
        let mut overdue = deadlines.overdue_steps(91);
        overdue.sort_unstable();
        assert_eq!(overdue, vec!["boundary", "early", "late"]);
    }

    #[test]
    fn steps_hold_independent_deadlines() {
        let mut deadlines = WorkflowDeadlines::new();
        assert_eq!(deadlines.set_deadline("a", 10), None);
        assert_eq!(deadlines.set_deadline("b", 20), None);
        assert_eq!(deadlines.clear(&"a"), Some(10));
        assert_eq!(deadlines.deadline(&"b"), Some(20));
        assert!(deadlines.is_overdue(&"b", 21));
        assert!(!deadlines.is_overdue(&"a", 21));
    }
}
