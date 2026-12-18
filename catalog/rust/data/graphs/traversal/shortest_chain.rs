//! Shortest dependency chain.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Returns a shortest path including start and target, or none for an unreachable target.
#[must_use]
pub fn shortest_chain<K: Ord + Copy>(
    edges: &BTreeMap<K, BTreeSet<K>>,
    start: K,
    target: K,
) -> Option<Vec<K>> {
    let mut pending = VecDeque::from([start]);
    let mut parents = BTreeMap::from([(start, start)]);
    while let Some(node) = pending.pop_front() {
        if node == target {
            let mut path = vec![target];
            let mut cursor = target;
            while cursor != start {
                cursor = *parents.get(&cursor)?;
                path.push(cursor);
            }
            path.reverse();
            return Some(path);
        }
        for &next in edges.get(&node).into_iter().flatten() {
            if let std::collections::btree_map::Entry::Vacant(entry) = parents.entry(next) {
                entry.insert(node);
                pending.push_back(next);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_deterministic_shortest_chain_and_handles_absent_paths() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(shortest_chain(&edges, 4, 1), Some(vec![4, 2, 1]));
        assert_eq!(shortest_chain(&edges, 1, 4), None);
    }

    #[test]
    fn start_equal_to_destination_has_single_node_chain_even_if_unknown() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);
        assert_eq!(shortest_chain(&edges, 7, 7), Some(vec![7]));
    }
}
