//! Concurrency limited dependency rounds.

use crate::{
    dependency_layers::{PlanError, dependency_layers},
    reverse_dependencies::reverse_dependencies,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
};
/// Plan deterministic unit duration waves subject to a worker limit.
/// At each barrier prefer the smallest ready IDs. A greedy schedule need not finish in the fewest rounds.
///
/// # Errors
/// Rejects missing inputs and cyclic dependencies.
pub fn limited_waves<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    workers: NonZeroUsize,
) -> Result<Vec<Vec<K>>, PlanError<K>> {
    dependency_layers(requires)?;
    let mut waiting: BTreeMap<_, _> = requires
        .iter()
        .map(|(&n, inputs)| (n, inputs.len()))
        .collect();
    let mut ready: BTreeSet<_> = waiting
        .iter()
        .filter_map(|(&n, &count)| (count == 0).then_some(n))
        .collect();
    let downstream = reverse_dependencies(requires);
    let mut plan = Vec::new();
    while !ready.is_empty() {
        let wave: Vec<_> = std::iter::from_fn(|| ready.pop_first())
            .take(workers.get())
            .collect();
        for node in &wave {
            for consumer in &downstream[node] {
                if let Some(count) = waiting.get_mut(consumer) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        ready.insert(*consumer);
                    }
                }
            }
        }
        plan.push(wave);
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newly_ready_tasks_compete_with_waiting_tasks_at_the_next_barrier() {
        let graph = BTreeMap::from([
            (3, BTreeSet::new()),
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
        ]);
        assert_eq!(
            limited_waves(&graph, NonZeroUsize::MIN),
            Ok(vec![vec![1], vec![2], vec![3]])
        );
        assert_eq!(
            limited_waves(&graph, NonZeroUsize::MAX),
            Ok(vec![vec![1, 3], vec![2]])
        );
    }

    #[test]
    fn blocks_a_partial_plan_when_a_cycle_remains() {
        let graph = BTreeMap::from([(1, BTreeSet::new()), (2, BTreeSet::from([2]))]);
        assert_eq!(
            limited_waves(&graph, NonZeroUsize::MIN),
            Err(PlanError::Blocked(BTreeSet::from([2])))
        );
    }
}
