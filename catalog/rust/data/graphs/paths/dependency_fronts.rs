//! Prerequisite depth layers.

use crate::bounded_distances::bounded_distances;
use std::collections::{BTreeMap, BTreeSet};

/// Find all prerequisites by minimum edge distance from a set of goals.
/// First layer is the deduplicated goals. Missing inputs are leaves. Visit cyclic nodes once.
#[must_use]
pub fn dependency_fronts<K: Ord + Copy>(
    edges: &BTreeMap<K, BTreeSet<K>>,
    goals: impl IntoIterator<Item = K>,
) -> Vec<BTreeSet<K>> {
    let mut fronts = BTreeMap::<usize, BTreeSet<K>>::new();
    for (node, hops) in bounded_distances(edges, goals, usize::MAX) {
        fronts.entry(hops).or_default().insert(node);
    }
    fronts.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorter_path_wins_even_when_a_cycle_reaches_the_same_task() {
        let graph = BTreeMap::from([
            (1, BTreeSet::from([2, 3])),
            (2, BTreeSet::from([3, 4])),
            (3, BTreeSet::from([1])),
        ]);
        assert_eq!(
            dependency_fronts(&graph, [1, 1]),
            [
                BTreeSet::from([1]),
                BTreeSet::from([2, 3]),
                BTreeSet::from([4])
            ]
        );
    }

    #[test]
    fn no_goals_produce_no_empty_layer() {
        assert_eq!(
            dependency_fronts::<u8>(&BTreeMap::new(), []),
            Vec::<BTreeSet<u8>>::new()
        );
    }
}
