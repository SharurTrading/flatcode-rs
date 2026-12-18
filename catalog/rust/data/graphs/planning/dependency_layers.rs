//! Parallel dependency layers.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    missing_dependencies::missing_dependencies, reverse_dependencies::reverse_dependencies,
};

/// A graph cannot be executed as submitted.
#[derive(Debug, PartialEq, Eq)]
pub enum PlanError<K> {
    /// Undeclared inputs and their direct consumers.
    Missing(BTreeMap<K, BTreeSet<K>>),
    /// Tasks blocked by a cycle, including downstream dependents.
    Blocked(BTreeSet<K>),
}

/// Returns stable parallel waves, with prerequisites in earlier waves.
///
/// # Errors
/// Reports missing prerequisites first, then any tasks left blocked by cycles.
pub fn dependency_layers<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> Result<Vec<Vec<K>>, PlanError<K>> {
    let missing = missing_dependencies(requires);
    if !missing.is_empty() {
        return Err(PlanError::Missing(missing));
    }
    let dependents = reverse_dependencies(requires);
    let mut waiting: BTreeMap<_, _> = requires
        .iter()
        .map(|(&id, inputs)| (id, inputs.len()))
        .collect();
    let mut ready: BTreeSet<_> = waiting
        .iter()
        .filter_map(|(&id, &count)| (count == 0).then_some(id))
        .collect();
    let mut waves = Vec::new();
    while !ready.is_empty() {
        let wave: Vec<_> = std::mem::take(&mut ready).into_iter().collect();
        for id in &wave {
            waiting.remove(id);
            for consumer in dependents.get(id).into_iter().flatten() {
                if let Some(count) = waiting.get_mut(consumer) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        ready.insert(*consumer);
                    }
                }
            }
        }
        waves.push(wave);
    }
    if waiting.is_empty() {
        Ok(waves)
    } else {
        Err(PlanError::Blocked(waiting.into_keys().collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orders_nodes_in_dependency_layers() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(
            dependency_layers(&edges),
            Ok(vec![vec![1, 5], vec![2, 3], vec![4]])
        );
    }

    #[test]
    fn reports_blocked_nodes_and_missing_dependencies() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut changed = edges;
        changed.insert(2, BTreeSet::from([2]));
        assert_eq!(
            dependency_layers(&changed),
            Err(PlanError::Blocked(BTreeSet::from([2, 4])))
        );
        changed.remove(&3);
        assert!(matches!(
            dependency_layers(&changed),
            Err(PlanError::Missing(_))
        ));
    }
}
