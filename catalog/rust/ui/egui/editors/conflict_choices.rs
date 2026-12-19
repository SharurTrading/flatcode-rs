//! Explicit per-conflict resolution choices.
use std::collections::{BTreeMap, BTreeSet};
/// Choice for one unresolved conflict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictChoice {
    /// Keep local value.
    Local,
    /// Accept incoming value.
    Incoming,
}
/// Choices retained by stable conflict identity.
#[derive(Default, Debug)]
pub struct ConflictChoices {
    choices: BTreeMap<u64, ConflictChoice>,
    active: BTreeSet<u64>,
}
impl ConflictChoices {
    /// Reconciles changed conflicts, discarding choices for removed identities.
    pub fn reconcile(&mut self, ids: impl IntoIterator<Item = u64>) {
        self.active = ids.into_iter().collect();
        self.choices.retain(|id, _| self.active.contains(id));
    }
    /// Records a choice if the conflict is active.
    pub fn choose(&mut self, id: u64, choice: ConflictChoice) -> bool {
        if !self.active.contains(&id) {
            return false;
        }
        self.choices.insert(id, choice);
        true
    }
    /// Clears a choice to return a conflict to its unresolved state.
    pub fn clear(&mut self, id: u64) {
        self.choices.remove(&id);
    }
    /// Current choice for an identity.
    #[must_use]
    pub fn choice(&self, id: u64) -> Option<ConflictChoice> {
        self.choices.get(&id).copied()
    }
    /// Number of active conflicts requiring an explicit choice.
    #[must_use]
    pub fn unresolved(&self) -> usize {
        self.active.len().saturating_sub(self.choices.len())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removed_conflict_cannot_be_resolved_and_new_conflict_starts_unresolved() {
        let mut state = ConflictChoices::default();
        state.reconcile([1, 2]);
        state.choose(1, ConflictChoice::Local);
        state.choose(2, ConflictChoice::Incoming);
        assert_eq!(state.unresolved(), 0);
        state.reconcile([2, 3]);
        assert_eq!(state.choice(1), None);
        assert!(!state.choose(1, ConflictChoice::Local));
        assert_eq!(state.choice(2), Some(ConflictChoice::Incoming));
        assert_eq!(state.unresolved(), 1);
        state.clear(2);
        assert_eq!(state.unresolved(), 2);
    }
}
