//! Restartable dependency execution.

use std::collections::{BTreeMap, BTreeSet};

use crate::dependency_layers::{PlanError, dependency_layers};

/// An invalid task graph or checkpoint.
#[derive(Debug, PartialEq, Eq)]
pub enum FrontierError<K> {
    /// Invalid graph.
    Graph(PlanError<K>),
    /// Too many active tasks.
    Capacity,
    /// Unknown, conflicting or premature task.
    Checkpoint(K),
}
/// Proposes new tasks in ascending key order up to remaining capacity.
///
/// # Errors
/// Rejects invalid graphs, running beyond capacity or inconsistent state.
pub fn execution_frontier<K: Copy + Ord>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    done: &BTreeSet<K>,
    running: &BTreeSet<K>,
    capacity: usize,
) -> Result<Vec<K>, FrontierError<K>> {
    dependency_layers(requires).map_err(FrontierError::Graph)?;
    let slots = capacity
        .checked_sub(running.len())
        .ok_or(FrontierError::Capacity)?;
    for node in done.union(running) {
        if (done.contains(node) && running.contains(node))
            || !requires
                .get(node)
                .is_some_and(|inputs| inputs.is_subset(done))
        {
            return Err(FrontierError::Checkpoint(*node));
        }
    }
    Ok(requires
        .iter()
        .filter_map(|(&id, inputs)| {
            (!done.contains(&id) && !running.contains(&id) && inputs.is_subset(done)).then_some(id)
        })
        .take(slots)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_ready_nodes_within_remaining_capacity() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let done = BTreeSet::from([1]);
        assert_eq!(
            execution_frontier(&edges, &done, &BTreeSet::from([2]), 2),
            Ok(vec![3])
        );
    }

    #[test]
    fn rejects_invalid_checkpoint_or_capacity() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let done = BTreeSet::from([1]);
        assert_eq!(
            execution_frontier(&edges, &done, &BTreeSet::from([4]), 2),
            Err(FrontierError::Checkpoint(4))
        );
        assert_eq!(
            execution_frontier(&edges, &done, &done, 2),
            Err(FrontierError::Checkpoint(1))
        );
        assert_eq!(
            execution_frontier(&edges, &done, &BTreeSet::from([2]), 0),
            Err(FrontierError::Capacity)
        );
    }
}
