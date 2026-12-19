//! Reverse-order compensation with explicit successful acknowledgement.
/// A stack of compensation actions for already-completed forward work.
#[derive(Debug)]
pub struct CompensationStack<K, T> {
    actions: Vec<(K, T)>,
}
impl<K: Eq, T> Default for CompensationStack<K, T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Eq, T> CompensationStack<K, T> {
    /// Creates an empty compensation stack.
    #[must_use]
    pub fn new() -> Self {
        Self {
            actions: Vec::new(),
        }
    }
    /// Records a completed forward action's compensation.
    /// # Errors
    /// Returns the key and action if the key is already pending.
    pub fn record(&mut self, key: K, action: T) -> Result<(), (K, T)> {
        if self.actions.iter().any(|(existing, _)| *existing == key) {
            return Err((key, action));
        }
        self.actions.push((key, action));
        Ok(())
    }
    /// Borrows the newest uncompensated action, retaining it on failure.
    #[must_use]
    pub fn next_action(&self) -> Option<(&K, &T)> {
        self.actions.last().map(|(key, action)| (key, action))
    }
    /// Removes an action only if it is the current rollback step.
    pub fn acknowledge(&mut self, key: &K) -> Option<T> {
        if self
            .actions
            .last()
            .is_some_and(|(current, _)| current == key)
        {
            self.actions.pop().map(|(_, action)| action)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compensates_completed_steps_in_reverse_order() {
        let mut stack = CompensationStack::new();
        assert_eq!(stack.record(1, "release"), Ok(()));
        assert_eq!(stack.record(2, "remove"), Ok(()));
        assert_eq!(stack.next_action(), Some((&2, &"remove")));
        assert_eq!(stack.acknowledge(&2), Some("remove"));
        assert_eq!(stack.next_action(), Some((&1, &"release")));
        assert_eq!(stack.acknowledge(&1), Some("release"));
    }
    #[test]
    fn action_remains_available_until_acknowledged() {
        let mut stack = CompensationStack::new();
        assert_eq!(stack.record(1, "release"), Ok(()));
        assert_eq!(stack.next_action(), Some((&1, &"release")));
        assert_eq!(stack.next_action(), Some((&1, &"release")));
        assert_eq!(stack.acknowledge(&1), Some("release"));
        assert_eq!(stack.next_action(), None);
    }
    #[test]
    fn duplicate_and_out_of_order_acknowledgement_preserve_stack() {
        let mut stack = CompensationStack::new();
        assert_eq!(stack.record(1, "release"), Ok(()));
        assert_eq!(stack.record(2, "remove"), Ok(()));
        assert_eq!(stack.record(1, "other"), Err((1, "other")));
        assert_eq!(stack.acknowledge(&1), None);
        assert_eq!(stack.next_action(), Some((&2, &"remove")));
    }
}
