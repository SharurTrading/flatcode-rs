//! Bounded graph distance.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Returns minimum hop counts up to and including the limit.
#[must_use]
pub fn bounded_distances<K: Ord + Copy>(
    edges: &BTreeMap<K, BTreeSet<K>>,
    seeds: impl IntoIterator<Item = K>,
    limit: usize,
) -> BTreeMap<K, usize> {
    let mut distance: BTreeMap<_, _> = seeds.into_iter().map(|seed| (seed, 0usize)).collect();
    let mut queue: VecDeque<_> = distance.keys().copied().map(|key| (key, 0usize)).collect();
    while let Some((node, hops)) = queue.pop_front() {
        if hops >= limit {
            continue;
        }
        let depth = hops.saturating_add(1);
        for &next in edges.get(&node).into_iter().flatten() {
            if let std::collections::btree_map::Entry::Vacant(entry) = distance.entry(next) {
                entry.insert(depth);
                queue.push_back((next, depth));
            }
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_traversal_to_requested_depth() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(
            bounded_distances(&edges, [4], 1),
            BTreeMap::from([(2, 1), (3, 1), (4, 0)])
        );
        assert_eq!(bounded_distances(&edges, [4], 0), BTreeMap::from([(4, 0)]));
    }

    #[test]
    fn assigns_zero_distance_to_each_start_node() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(
            bounded_distances(&edges, [4, 1], usize::MAX).get(&1),
            Some(&0)
        );
    }
}
