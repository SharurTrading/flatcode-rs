//! Incremental readiness tracking over a fixed acyclic workflow.
use std::collections::{BTreeMap, BTreeSet};

/// Rejection of a prerequisite graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyError {
    /// A prerequisite is missing from the workflow.
    Unknown,
    /// Prerequisites contain a cycle.
    Cycle,
}

/// Tracks unfinished steps and their remaining prerequisite identities.
#[derive(Debug)]
pub struct StepDependencies<K> {
    pending: BTreeMap<K, BTreeSet<K>>,
}
impl<K: Ord + Clone> StepDependencies<K> {
    /// Creates a workflow after checking prerequisite completeness and acyclicity.
    /// # Errors
    /// Returns an error if any prerequisite is unknown or the graph is cyclic.
    pub fn new(prerequisites: BTreeMap<K, BTreeSet<K>>) -> Result<Self, DependencyError> {
        if prerequisites
            .values()
            .flatten()
            .any(|key| !prerequisites.contains_key(key))
        {
            return Err(DependencyError::Unknown);
        }
        let mut remaining = prerequisites.clone();
        while !remaining.is_empty() {
            let ready: BTreeSet<_> = remaining
                .iter()
                .filter(|(_, needs)| needs.is_empty())
                .map(|(key, _)| key.clone())
                .collect();
            if ready.is_empty() {
                return Err(DependencyError::Cycle);
            }
            remaining.retain(|key, needs| {
                needs.retain(|need| !ready.contains(need));
                !ready.contains(key)
            });
        }
        Ok(Self {
            pending: prerequisites,
        })
    }
    /// Returns runnable unfinished keys in order.
    pub fn ready(&self) -> impl Iterator<Item = &K> {
        self.pending
            .iter()
            .filter(|(_, needs)| needs.is_empty())
            .map(|(key, _)| key)
    }
    /// Completes one ready key exactly once, releasing its dependencies.
    pub fn complete(&mut self, key: &K) -> bool {
        if !self.pending.get(key).is_some_and(BTreeSet::is_empty) {
            return false;
        }
        self.pending.remove(key);
        for needs in self.pending.values_mut() {
            needs.remove(key);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joined_step_waits_for_every_predecessor() {
        let mut steps = StepDependencies::new(BTreeMap::from([
            ("a", BTreeSet::new()),
            ("b", BTreeSet::new()),
            ("c", BTreeSet::from(["a", "b"])),
        ]))
        .expect("acyclic");
        assert_eq!(steps.ready().copied().collect::<Vec<_>>(), vec!["a", "b"]);
        assert!(steps.complete(&"a"));
        assert_eq!(steps.ready().copied().collect::<Vec<_>>(), vec!["b"]);
        assert!(steps.complete(&"b"));
        assert_eq!(steps.ready().copied().collect::<Vec<_>>(), vec!["c"]);
        assert!(steps.complete(&"c"));
        assert_eq!(steps.ready().count(), 0);
    }
    #[test]
    fn unready_and_unknown_completion_have_no_effect() {
        let mut steps = StepDependencies::new(BTreeMap::from([
            ("a", BTreeSet::new()),
            ("b", BTreeSet::from(["a"])),
        ]))
        .expect("acyclic");
        assert!(!steps.complete(&"b"));
        assert!(!steps.complete(&"missing"));
        assert!(steps.complete(&"a"));
        assert!(!steps.complete(&"a"));
        assert_eq!(steps.ready().copied().collect::<Vec<_>>(), vec!["b"]);
    }
    #[test]
    fn rejects_unknown_prerequisites_and_cycles() {
        assert!(matches!(
            StepDependencies::new(BTreeMap::from([("a", BTreeSet::from(["missing"]))])),
            Err(DependencyError::Unknown)
        ));
        assert!(matches!(
            StepDependencies::new(BTreeMap::from([
                ("a", BTreeSet::from(["b"])),
                ("b", BTreeSet::from(["a"]))
            ])),
            Err(DependencyError::Cycle)
        ));
    }
}
