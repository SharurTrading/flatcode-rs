//! Compose lifecycle fencing with reverse-order compensation.
use crate::compensation_stack::CompensationStack;

/// A workflow that transitions from forward execution to rollback once.
#[derive(Debug)]
pub struct CompensatingWorkflow<K, T> {
    rollback: CompensationStack<K, T>,
    failed: bool,
}
impl<K: Eq, T> Default for CompensatingWorkflow<K, T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Eq, T> CompensatingWorkflow<K, T> {
    /// Creates a forward-running workflow.
    #[must_use]
    pub fn new() -> Self {
        Self {
            rollback: CompensationStack::new(),
            failed: false,
        }
    }
    /// Records one completed forward action's compensation.
    /// # Errors
    /// Returns the action and key after failure or for a duplicate key.
    pub fn completed(&mut self, key: K, compensation: T) -> Result<(), (K, T)> {
        if self.failed {
            return Err((key, compensation));
        }
        self.rollback.record(key, compensation)
    }
    /// Stops forward execution and enables rollback.
    pub fn fail(&mut self) {
        self.failed = true;
    }
    /// Borrows the next required rollback action after failure.
    #[must_use]
    pub fn next_compensation(&self) -> Option<(&K, &T)> {
        if self.failed {
            self.rollback.next_action()
        } else {
            None
        }
    }
    /// Acknowledges successful compensation of the latest failed-workflow action.
    pub fn compensate(&mut self, key: &K) -> Option<T> {
        if self.failed {
            self.rollback.acknowledge(key)
        } else {
            None
        }
    }
    /// Indicates the failure has been followed by all required compensations.
    #[must_use]
    pub fn recovered(&self) -> bool {
        self.failed && self.rollback.next_action().is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failure_enables_lifo_compensation_and_blocks_new_forward_steps() {
        let mut workflow = CompensatingWorkflow::new();
        assert_eq!(workflow.completed(1, "refund"), Ok(()));
        assert_eq!(workflow.completed(2, "release"), Ok(()));
        assert_eq!(workflow.next_compensation(), None);
        assert_eq!(workflow.compensate(&2), None);
        workflow.fail();
        assert_eq!(workflow.completed(3, "undo"), Err((3, "undo")));
        assert_eq!(workflow.next_compensation(), Some((&2, &"release")));
        assert_eq!(workflow.compensate(&2), Some("release"));
        assert_eq!(workflow.compensate(&1), Some("refund"));
        assert!(workflow.recovered());
    }
    #[test]
    fn failing_before_forward_effects_needs_no_rollback() {
        let mut workflow = CompensatingWorkflow::<u8, u8>::new();
        assert!(!workflow.recovered());
        workflow.fail();
        assert!(workflow.recovered());
    }
    #[test]
    fn out_of_order_rollback_and_retry_preserve_required_action() {
        let mut workflow = CompensatingWorkflow::new();
        assert_eq!(workflow.completed(1, "refund"), Ok(()));
        assert_eq!(workflow.completed(2, "release"), Ok(()));
        workflow.fail();
        assert_eq!(workflow.compensate(&1), None);
        workflow.fail();
        assert_eq!(workflow.next_compensation(), Some((&2, &"release")));
        assert!(!workflow.recovered());
    }
}
