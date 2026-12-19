//! Shared transitive prerequisites.

use crate::reachable_nodes::reachable_nodes;
use std::collections::{BTreeMap, BTreeSet};
/// Find prerequisites reachable from every requested graph root.
/// Each root counts as reachable from itself. No roots yield an empty set.
#[must_use]
pub fn common_inputs<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    roots: impl IntoIterator<Item = K>,
) -> BTreeSet<K> {
    let mut sets = roots
        .into_iter()
        .map(|root| reachable_nodes(requires, [root]));
    let mut shared = sets.next().unwrap_or_default();
    for set in sets {
        shared.retain(|node| set.contains(node));
        if shared.is_empty() {
            break;
        }
    }
    shared
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_transitive_edges_and_keeps_shared_missing_inputs() {
        let edges = BTreeMap::from([
            (1, BTreeSet::from([2, 3])),
            (2, BTreeSet::from([4])),
            (5, BTreeSet::from([4])),
        ]);
        assert_eq!(common_inputs(&edges, [1, 5, 2]), BTreeSet::from([4]));
    }

    #[test]
    fn no_roots_selects_nothing() {
        assert_eq!(common_inputs::<u8>(&BTreeMap::new(), []), BTreeSet::new());
    }
}
