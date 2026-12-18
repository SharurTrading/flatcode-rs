//! Reverse dependency index.

use std::collections::{BTreeMap, BTreeSet};

/// Reverses every dependency and retains all mentioned nodes.
#[must_use]
pub fn reverse_dependencies<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> BTreeMap<K, BTreeSet<K>> {
    let mut result = BTreeMap::<K, BTreeSet<K>>::new();
    for (&node, inputs) in requires {
        result.entry(node).or_default();
        for &input in inputs {
            result.entry(input).or_default().insert(node);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reverses_edges_and_recovers_original_graph_when_reversed_again() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let reverse = reverse_dependencies(&edges);
        assert_eq!(reverse.get(&1), Some(&BTreeSet::from([2, 3])));
        assert_eq!(reverse_dependencies(&reverse), edges);
    }

    #[test]
    fn includes_dependency_without_its_own_graph_entry() {
        assert_eq!(
            reverse_dependencies(&BTreeMap::from([(1, BTreeSet::from([2]))])).get(&2),
            Some(&BTreeSet::from([1]))
        );
    }
}
