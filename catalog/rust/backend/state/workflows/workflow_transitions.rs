//! State transitions guarded against undeclared edges and stale commands.
use std::collections::{BTreeMap, BTreeSet};

/// Rejection reason for a proposed transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    /// Expected state no longer matches current state.
    Stale,
    /// Edge is not declared in the transition table.
    Forbidden,
}

/// A single workflow state governed by a fixed directed edge set.
#[derive(Debug)]
pub struct WorkflowTransitions<S> {
    state: S,
    allowed: BTreeMap<S, BTreeSet<S>>,
}
impl<S: Ord> WorkflowTransitions<S> {
    /// Creates a workflow at its initial state with the supplied edges.
    #[must_use]
    pub fn new(state: S, allowed: BTreeSet<(S, S)>) -> Self {
        let mut edges = BTreeMap::<_, BTreeSet<_>>::new();
        for (from, to) in allowed {
            edges.entry(from).or_default().insert(to);
        }
        Self {
            state,
            allowed: edges,
        }
    }
    /// Borrows current workflow state.
    #[must_use]
    pub fn state(&self) -> &S {
        &self.state
    }
    /// Applies a declared edge if the expected state matches.
    /// # Errors
    /// Returns proposed state and rejection reason without changing the workflow.
    pub fn transition(&mut self, expected: &S, next: S) -> Result<(), (S, TransitionError)> {
        if expected != &self.state {
            return Err((next, TransitionError::Stale));
        }
        if !self
            .allowed
            .get(&self.state)
            .is_some_and(|targets| targets.contains(&next))
        {
            return Err((next, TransitionError::Forbidden));
        }
        self.state = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn executes_only_declared_edges() {
        let mut workflow = WorkflowTransitions::new(
            "queued",
            BTreeSet::from([("queued", "running"), ("running", "done")]),
        );
        assert_eq!(workflow.transition(&"queued", "running"), Ok(()));
        assert_eq!(workflow.transition(&"running", "done"), Ok(()));
        assert_eq!(workflow.state(), &"done");
    }
    #[test]
    fn explicit_self_transition_allowed_and_terminal_state_is_stable() {
        let mut workflow = WorkflowTransitions::new(
            "queued",
            BTreeSet::from([("queued", "queued"), ("queued", "done")]),
        );
        assert_eq!(workflow.transition(&"queued", "queued"), Ok(()));
        assert_eq!(workflow.transition(&"queued", "done"), Ok(()));
        assert_eq!(
            workflow.transition(&"done", "queued"),
            Err(("queued", TransitionError::Forbidden))
        );
    }
    #[test]
    fn stale_command_or_forbidden_jump_leaves_state_intact() {
        let mut workflow =
            WorkflowTransitions::new("queued", BTreeSet::from([("queued", "running")]));
        assert_eq!(
            workflow.transition(&"running", "done"),
            Err(("done", TransitionError::Stale))
        );
        assert_eq!(
            workflow.transition(&"queued", "done"),
            Err(("done", TransitionError::Forbidden))
        );
        assert_eq!(workflow.state(), &"queued");
    }
}
