//! Unresolved dependency diagnostics.

use std::collections::{BTreeMap, BTreeSet};

use crate::reverse_dependencies::reverse_dependencies;
/// Maps undeclared dependencies to all nodes directly requiring them.
#[must_use]
pub fn missing_dependencies<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> BTreeMap<K, BTreeSet<K>> {
    let mut references = reverse_dependencies(requires);
    references.retain(|id, _| !requires.contains_key(id));
    references
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_graph_has_no_missing_dependencies() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert!(missing_dependencies(&edges).is_empty());
    }

    #[test]
    fn reports_consumers_of_missing_dependency() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut broken = edges;
        broken.remove(&1);
        assert_eq!(
            missing_dependencies(&broken),
            BTreeMap::from([(1, BTreeSet::from([2, 3]))])
        );
    }
}
