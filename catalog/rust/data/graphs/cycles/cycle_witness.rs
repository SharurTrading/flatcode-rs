//! Cycle path through a chosen node.

use crate::shortest_chain::shortest_chain;
use std::collections::{BTreeMap, BTreeSet};
/// Show a shortest directed path back to the same task in a dependency cycle.
/// Return both endpoints. Break ties by smallest successor. No cycle gives None.
#[must_use]
pub fn cycle_witness<K: Ord + Copy>(edges: &BTreeMap<K, BTreeSet<K>>, start: K) -> Option<Vec<K>> {
    let tail = edges
        .get(&start)?
        .iter()
        .filter_map(|&next| shortest_chain(edges, next, start))
        .min_by_key(Vec::len)?;
    Some(std::iter::once(start).chain(tail).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_the_shorter_return_route_even_when_visited_later() {
        let edges = BTreeMap::from([
            (1, BTreeSet::from([2, 3])),
            (2, BTreeSet::from([3])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([3])),
        ]);
        assert_eq!(cycle_witness(&edges, 1), Some(vec![1, 3, 1]));
        assert_eq!(cycle_witness(&edges, 4), None);
    }

    #[test]
    fn self_loop_is_one_edge() {
        assert_eq!(
            cycle_witness(&BTreeMap::from([(7, BTreeSet::from([7]))]), 7),
            Some(vec![7, 7])
        );
    }
}
