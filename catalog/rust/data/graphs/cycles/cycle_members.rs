//! Exact cycle members.

use crate::strong_components::strong_components;
use std::collections::{BTreeMap, BTreeSet};
/// Identify nodes that belong to directed cycles, excluding downstream consumers.
/// Count self loops. Missing targets have no outgoing edges.
#[must_use]
pub fn cycle_members<K: Ord + Copy>(edges: &BTreeMap<K, BTreeSet<K>>) -> BTreeSet<K> {
    strong_components(edges)
        .into_iter()
        .filter(|group| {
            group.len() > 1
                || group
                    .iter()
                    .any(|n| edges.get(n).is_some_and(|next| next.contains(n)))
        })
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_a_cycle_and_self_loop_from_blocked_consumers() {
        let edges = BTreeMap::from([
            (1, BTreeSet::from([2])),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([2])),
            (4, BTreeSet::from([4])),
        ]);
        assert_eq!(cycle_members(&edges), BTreeSet::from([1, 2, 4]));
    }

    #[test]
    fn a_dangling_edge_cannot_complete_a_cycle() {
        assert_eq!(
            cycle_members(&BTreeMap::from([(1, BTreeSet::from([2]))])),
            BTreeSet::new()
        );
    }
}
