//! Deterministic union-find entity clustering over pairwise duplicate links.
//!
//! ```rust
//! use app_components::duplicate_cluster_union::duplicate_cluster_union;
//!
//! let clusters = duplicate_cluster_union(
//!     &[10, 20, 30, 40],
//!     &[(30, 10), (20, 30)],
//! );
//! assert_eq!(clusters.get(&10), Some(&vec![10, 20, 30]));
//! assert_eq!(clusters.get(&40), Some(&vec![40]));
//! ```

use std::collections::{BTreeMap, BTreeSet};

fn find_root(parent: &mut [usize], mut node: usize) -> usize {
    let mut root = node;
    while parent[root] != root {
        root = parent[root];
    }
    while parent[node] != root {
        let next = parent[node];
        parent[node] = root;
        node = next;
    }
    root
}

fn union_sets(
    parent: &mut [usize],
    size: &mut [usize],
    min_member: &mut [usize],
    a: usize,
    b: usize,
) {
    let root_a = find_root(parent, a);
    let root_b = find_root(parent, b);
    if root_a == root_b {
        return;
    }
    let (keep, merge) = if size[root_a] >= size[root_b] {
        (root_a, root_b)
    } else {
        (root_b, root_a)
    };
    parent[merge] = keep;
    size[keep] = size[keep].saturating_add(size[merge]);
    min_member[keep] = min_member[keep].min(min_member[merge]);
}

/// Clusters entities from isolated `nodes` and pairwise duplicate `links`.
///
/// Each returned cluster is keyed by its minimum member ID according to `Ord`,
/// and every cluster's member list is sorted in ascending order without duplicates.
/// IDs appearing in `links` are included even if omitted from `nodes`.
#[must_use]
pub fn duplicate_cluster_union<K: Ord + Clone>(
    nodes: &[K],
    links: &[(K, K)],
) -> BTreeMap<K, Vec<K>> {
    let mut unique = BTreeSet::new();
    for node in nodes {
        unique.insert(node);
    }
    for (left, right) in links {
        unique.insert(left);
        unique.insert(right);
    }
    let sorted: Vec<&K> = unique.into_iter().collect();
    let index_of: BTreeMap<&K, usize> = sorted
        .iter()
        .enumerate()
        .map(|(index, &key)| (key, index))
        .collect();

    let count = sorted.len();
    let mut parent: Vec<usize> = (0..count).collect();
    let mut size = vec![1_usize; count];
    let mut min_member: Vec<usize> = (0..count).collect();

    for (left, right) in links {
        let a = index_of[left];
        let b = index_of[right];
        union_sets(&mut parent, &mut size, &mut min_member, a, b);
    }

    let mut clusters: BTreeMap<K, Vec<K>> = BTreeMap::new();
    for (index, &key) in sorted.iter().enumerate() {
        let root = find_root(&mut parent, index);
        let rep = sorted[min_member[root]].clone();
        clusters.entry(rep).or_default().push(key.clone());
    }
    clusters
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_transitive_links_and_keeps_isolated_nodes() {
        let clusters = duplicate_cluster_union(
            &["d", "a", "c", "b", "solo"],
            &[("d", "b"), ("c", "d"), ("b", "c"), ("a", "a")],
        );
        assert_eq!(
            clusters,
            BTreeMap::from([
                ("a", vec!["a"]),
                ("b", vec!["b", "c", "d"]),
                ("solo", vec!["solo"]),
            ])
        );
    }

    #[test]
    fn includes_link_endpoints_not_listed_in_nodes() {
        let clusters = duplicate_cluster_union(&[] as &[u32], &[(50, 10), (20, 50), (9, 8)]);
        assert_eq!(
            clusters,
            BTreeMap::from([(8, vec![8, 9]), (10, vec![10, 20, 50])])
        );
    }

    #[test]
    fn empty_input_returns_empty_clusters() {
        let clusters = duplicate_cluster_union(&[] as &[u32], &[]);
        assert_eq!(clusters, BTreeMap::new());
    }

    #[test]
    fn handles_long_chain_iteratively_without_stack_overflow() {
        let links: Vec<(usize, usize)> = (0_usize..500)
            .filter_map(|i| i.checked_add(1).map(|next| (i, next)))
            .collect();
        let clusters = duplicate_cluster_union(&[] as &[usize], &links);
        let expected: Vec<usize> = (0..=500).collect();
        assert_eq!(clusters, BTreeMap::from([(0, expected)]));
    }
}
