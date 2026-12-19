//! Graph from dependency records.

use std::collections::{BTreeMap, BTreeSet};
/// Build an adjacency map from caller records and report duplicate task IDs.
/// Set semantics for repeated edges. Keep missing inputs for a separate graph validation pass.
///
/// # Errors
/// Returns all duplicated IDs without choosing one definition.
pub fn dependency_rows<T, K: Ord + Copy, I: IntoIterator<Item = K>>(
    rows: &[T],
    id: impl Fn(&T) -> K,
    inputs: impl Fn(&T) -> I,
) -> Result<BTreeMap<K, BTreeSet<K>>, BTreeSet<K>> {
    let mut graph = BTreeMap::new();
    let mut duplicate = BTreeSet::new();
    for row in rows {
        let node = id(row);
        if graph
            .insert(node, inputs(row).into_iter().collect())
            .is_some()
        {
            duplicate.insert(node);
        }
    }
    if duplicate.is_empty() {
        Ok(graph)
    } else {
        Err(duplicate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_unknown_prerequisites_and_collapses_repeated_edges() {
        let rows = [(1, vec![2, 2]), (3, vec![])];
        assert_eq!(
            dependency_rows(&rows, |r| r.0, |r| r.1.clone()),
            Ok(BTreeMap::from([
                (1, BTreeSet::from([2])),
                (3, BTreeSet::new())
            ]))
        );
    }

    #[test]
    fn reports_all_repeated_identifiers() {
        assert_eq!(
            dependency_rows(&[1, 2, 2, 1, 1], |r| *r, |_| []),
            Err(BTreeSet::from([1, 2]))
        );
    }
}
