//! Strongly connected components.

use crate::reverse_dependencies::reverse_dependencies;
use std::collections::{BTreeMap, BTreeSet};
/// Partition a directed graph into maximal mutually reachable groups without recursion.
/// Include isolated and target-only nodes. Groups follow source to sink order.
#[must_use]
pub fn strong_components<K: Ord + Copy>(edges: &BTreeMap<K, BTreeSet<K>>) -> Vec<BTreeSet<K>> {
    let reverse = reverse_dependencies(edges);
    let mut order = Vec::new();
    let mut visited = BTreeSet::new();
    for &root in reverse.keys() {
        let mut work = vec![(root, false)];
        while let Some((node, exiting)) = work.pop() {
            if exiting {
                order.push(node);
            } else if visited.insert(node) {
                work.push((node, true));
                work.extend(
                    edges
                        .get(&node)
                        .into_iter()
                        .flatten()
                        .map(|&next| (next, false)),
                );
            }
        }
    }
    let mut groups = Vec::new();
    for root in order.into_iter().rev() {
        if !visited.contains(&root) {
            continue;
        }
        let mut pending = vec![root];
        let mut group = BTreeSet::new();
        while let Some(node) = pending.pop() {
            if visited.remove(&node) {
                group.insert(node);
                pending.extend(reverse.get(&node).into_iter().flatten());
            }
        }
        groups.push(group);
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_target_only_nodes_and_isolates_separate() {
        let edges = BTreeMap::from([
            (1, BTreeSet::from([2])),
            (2, BTreeSet::from([1, 3])),
            (4, BTreeSet::new()),
        ]);
        let groups = strong_components(&edges);
        assert_eq!(groups.len(), 3);
        assert!(groups.contains(&BTreeSet::from([4])));
        let connected = groups.iter().position(|x| x.contains(&1)).unwrap();
        let terminal = groups.iter().position(|x| x.contains(&3)).unwrap();
        assert_eq!(groups[connected], BTreeSet::from([1, 2]));
        assert!(connected < terminal);
    }

    #[test]
    fn compares_every_three_node_graph_with_mutual_reachability() {
        for mask in 0..512_u16 {
            let mut edges = BTreeMap::new();
            for (node, shift) in [(0, 0), (1, 3), (2, 6)] {
                edges.insert(
                    node,
                    (0..3)
                        .filter(|&next| ((mask >> shift) >> next) & 1 == 1)
                        .collect::<BTreeSet<_>>(),
                );
            }
            let groups = strong_components(&edges);
            assert_eq!(groups.iter().map(BTreeSet::len).sum::<usize>(), 3);
            for a in 0..3 {
                for b in 0..3 {
                    let reaches = |x, y| {
                        x == y
                            || edges[&x].contains(&y)
                            || edges[&x].iter().any(|z| edges[z].contains(&y))
                    };
                    assert_eq!(
                        groups.iter().any(|g| g.contains(&a) && g.contains(&b)),
                        reaches(a, b) && reaches(b, a),
                        "graph {mask}, {a}, {b}"
                    );
                }
            }
        }
    }
}
