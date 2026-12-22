//! Diff two stable-ID parent maps into added, removed, reparented, and unchanged sets.
//!
//! ```rust
//! use app_components::forest_diff::forest_diff;
//!
//! let before = std::collections::BTreeMap::from([(1_u32, None), (2, Some(1)), (3, Some(1))]);
//! let after = std::collections::BTreeMap::from([(1_u32, None), (2, Some(4)), (4, None)]);
//! let diff = forest_diff(&before, &after);
//! assert_eq!(diff.added, vec![(4, None)]);
//! assert_eq!(diff.removed, vec![(3, Some(1))]);
//! assert_eq!(
//!     diff.reparented,
//!     vec![app_components::forest_diff::ReparentedNode {
//!         node: 2,
//!         from: Some(1),
//!         to: Some(4)
//!     }]
//! );
//! assert_eq!(diff.unchanged, vec![1]);
//! ```

use std::cmp::Ordering;
use std::collections::BTreeMap;

/// A node present in both forests whose parent link changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReparentedNode<K> {
    /// Stable node identifier.
    pub node: K,
    /// Previous parent (`None` when the node was a root).
    pub from: Option<K>,
    /// New parent (`None` when the node became a root).
    pub to: Option<K>,
}

/// Key-ordered structural diff between two stable-ID parent maps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForestDiff<K> {
    /// Nodes present only in `after`, paired with their new parent.
    pub added: Vec<(K, Option<K>)>,
    /// Nodes present only in `before`, paired with their previous parent.
    pub removed: Vec<(K, Option<K>)>,
    /// Nodes present in both maps whose parent changed.
    pub reparented: Vec<ReparentedNode<K>>,
    /// Nodes present in both maps with identical parent links.
    pub unchanged: Vec<K>,
    /// Number of added nodes.
    pub added_count: usize,
    /// Number of removed nodes.
    pub removed_count: usize,
    /// Number of reparented nodes.
    pub reparented_count: usize,
    /// Number of unchanged nodes.
    pub unchanged_count: usize,
}

/// Compares two stable-ID parent maps in ascending key order.
///
/// Treats `None` as a root sentinel: moving a root under a parent (`None` -> `Some(p)`)
/// or promoting a child to a root (`Some(p)` -> `None`) is classified as reparented.
/// Does not validate acyclicity of either map.
#[must_use]
pub fn forest_diff<K: Ord + Clone>(
    before: &BTreeMap<K, Option<K>>,
    after: &BTreeMap<K, Option<K>>,
) -> ForestDiff<K> {
    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut reparented = Vec::new();
    let mut unchanged = Vec::new();

    let mut left = before.iter().peekable();
    let mut right = after.iter().peekable();

    while let (Some(&(old_key, old_parent)), Some(&(new_key, new_parent))) =
        (left.peek(), right.peek())
    {
        match old_key.cmp(new_key) {
            Ordering::Less => {
                removed.push((old_key.clone(), old_parent.clone()));
                left.next();
            }
            Ordering::Greater => {
                added.push((new_key.clone(), new_parent.clone()));
                right.next();
            }
            Ordering::Equal => {
                if old_parent == new_parent {
                    unchanged.push(old_key.clone());
                } else {
                    reparented.push(ReparentedNode {
                        node: old_key.clone(),
                        from: old_parent.clone(),
                        to: new_parent.clone(),
                    });
                }
                left.next();
                right.next();
            }
        }
    }
    for (old_key, old_parent) in left {
        removed.push((old_key.clone(), old_parent.clone()));
    }
    for (new_key, new_parent) in right {
        added.push((new_key.clone(), new_parent.clone()));
    }

    let added_count = added.len();
    let removed_count = removed.len();
    let reparented_count = reparented.len();
    let unchanged_count = unchanged.len();
    ForestDiff {
        added,
        removed,
        reparented,
        unchanged,
        added_count,
        removed_count,
        reparented_count,
        unchanged_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_added_removed_reparented_and_unchanged_in_key_order() {
        let before = BTreeMap::from([
            ("a", None),
            ("b", Some("a")),
            ("c", None),
            ("d", Some("a")),
            ("e", Some("c")),
        ]);
        let after = BTreeMap::from([
            ("a", None),
            ("b", None),
            ("c", Some("a")),
            ("d", Some("b")),
            ("f", Some("b")),
        ]);
        let diff = forest_diff(&before, &after);
        assert_eq!(diff.added, [("f", Some("b"))]);
        assert_eq!(diff.removed, [("e", Some("c"))]);
        assert_eq!(
            diff.reparented,
            [
                ReparentedNode {
                    node: "b",
                    from: Some("a"),
                    to: None,
                },
                ReparentedNode {
                    node: "c",
                    from: None,
                    to: Some("a"),
                },
                ReparentedNode {
                    node: "d",
                    from: Some("a"),
                    to: Some("b"),
                },
            ]
        );
        assert_eq!(diff.unchanged, ["a"]);
        assert_eq!(diff.added_count, 1);
        assert_eq!(diff.removed_count, 1);
        assert_eq!(diff.reparented_count, 3);
        assert_eq!(diff.unchanged_count, 1);
    }

    #[test]
    fn handles_empty_and_disjoint_forests() {
        let empty: BTreeMap<u32, Option<u32>> = BTreeMap::new();
        let empty_diff = forest_diff(&empty, &empty);
        assert_eq!(empty_diff.added, []);
        assert_eq!(empty_diff.removed, []);
        assert_eq!(empty_diff.reparented, []);
        assert_eq!(empty_diff.unchanged, []);

        let only_before = BTreeMap::from([(1, None), (2, Some(1))]);
        let only_after = BTreeMap::from([(3, None)]);
        let diff = forest_diff(&only_before, &only_after);
        assert_eq!(diff.added_count, 1);
        assert_eq!(diff.removed_count, 2);
        assert_eq!(diff.reparented_count, 0);
        assert_eq!(diff.unchanged_count, 0);
    }
}
