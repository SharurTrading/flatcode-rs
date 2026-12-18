//! Change impact across dependencies.

use std::collections::{BTreeMap, BTreeSet};

use crate::{reachable_nodes::reachable_nodes, reverse_dependencies::reverse_dependencies};
/// Includes changed IDs and every transitive dependent.
#[must_use]
pub fn affected_consumers<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    changes: impl IntoIterator<Item = K>,
) -> BTreeSet<K> {
    reachable_nodes(&reverse_dependencies(requires), changes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_transitive_consumers_including_changed_nodes() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(affected_consumers(&edges, [2]), BTreeSet::from([2, 4]));
        assert_eq!(
            affected_consumers(&edges, [1, 6]),
            BTreeSet::from([1, 2, 3, 4, 6])
        );
    }

    #[test]
    fn no_changes_have_no_affected_consumers() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);
        assert!(affected_consumers(&edges, []).is_empty());
    }
}
