//! Transitive cascading deletion closure across parent-to-children maps.
//!
//! ```rust
//! use app_components::referential_closure::referential_closure;
//!
//! let mut graph = std::collections::BTreeMap::new();
//! graph.insert("org", std::collections::BTreeSet::from(["team"]));
//! graph.insert("team", std::collections::BTreeSet::from(["member"]));
//! assert_eq!(
//!     referential_closure(&graph, &["org"]),
//!     Ok(vec![&"member", &"team", &"org"])
//! );
//! ```

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Exact directed cycle discovered within the reachable closure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceCycleError<K> {
    /// Ordered cycle members with no leading non-cyclic stem nodes.
    pub members: Vec<K>,
}

impl<K: fmt::Display> fmt::Display for ReferenceCycleError<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cyclic foreign-key reference across ")?;
        for (idx, member) in self.members.iter().enumerate() {
            if idx > 0 {
                write!(f, " -> ")?;
            }
            write!(f, "{member}")?;
        }
        Ok(())
    }
}

impl<K: fmt::Display + fmt::Debug> Error for ReferenceCycleError<K> {}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisitState {
    Visiting,
    Done,
}

/// Computes the transitive closure of `roots` in `children_by_parent` and
/// returns a child-first deletion order where every child precedes its parents.
///
/// Unrelated nodes and unrelated cycles outside the closure of `roots` are
/// ignored. Traversal is iterative so deep chains cannot overflow the call stack.
///
/// # Errors
/// Returns [`ReferenceCycleError`] containing only the exact cycle members
/// when a cycle is reachable from `roots`.
pub fn referential_closure<'a, K: Ord>(
    children_by_parent: &'a BTreeMap<K, BTreeSet<K>>,
    roots: &'a [K],
) -> Result<Vec<&'a K>, ReferenceCycleError<&'a K>> {
    let mut state: BTreeMap<&'a K, VisitState> = BTreeMap::new();
    let mut order = Vec::new();
    let mut path: Vec<&'a K> = Vec::new();
    let mut stack: Vec<(&'a K, Vec<&'a K>)> = Vec::new();

    for root in roots {
        if state.contains_key(root) {
            continue;
        }
        let initial_children = children_by_parent
            .get(root)
            .map_or_else(Vec::new, |set| set.iter().collect());
        state.insert(root, VisitState::Visiting);
        path.push(root);
        stack.push((root, initial_children));

        while let Some((node, pending)) = stack.last_mut() {
            let current = *node;
            if let Some(next_child) = pending.pop() {
                let child_ref = children_by_parent
                    .get_key_value(next_child)
                    .map_or(next_child, |(key, _)| key);
                match state.get(child_ref).copied() {
                    Some(VisitState::Done) => {}
                    Some(VisitState::Visiting) => {
                        let start = path
                            .iter()
                            .position(|entry| *entry == child_ref)
                            .unwrap_or(0);
                        let members = path.get(start..).unwrap_or(&[]).to_vec();
                        return Err(ReferenceCycleError { members });
                    }
                    None => {
                        let grand_children = children_by_parent
                            .get(child_ref)
                            .map_or_else(Vec::new, |set| set.iter().collect());
                        state.insert(child_ref, VisitState::Visiting);
                        path.push(child_ref);
                        stack.push((child_ref, grand_children));
                    }
                }
            } else {
                stack.pop();
                path.pop();
                state.insert(current, VisitState::Done);
                order.push(current);
            }
        }
    }

    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_child_first_deletion_order_for_diamond_dag_and_ignores_unrelated_cycles() {
        let mut graph = BTreeMap::new();
        graph.insert("root", BTreeSet::from(["a", "b"]));
        graph.insert("a", BTreeSet::from(["shared"]));
        graph.insert("b", BTreeSet::from(["shared", "leaf"]));
        graph.insert("cyc1", BTreeSet::from(["cyc2"]));
        graph.insert("cyc2", BTreeSet::from(["cyc1"]));

        let order = referential_closure(&graph, &["root", "root"]).unwrap();
        let pos = |name: &str| order.iter().position(|&&k| k == name).unwrap();
        assert_eq!(order.len(), 5);
        assert!(pos("shared") < pos("a"));
        assert!(pos("shared") < pos("b"));
        assert!(pos("leaf") < pos("b"));
        assert!(pos("a") < pos("root"));
        assert!(pos("b") < pos("root"));
    }

    #[test]
    fn excludes_non_cyclic_stem_and_reports_self_cycles_and_missing_leaves() {
        let mut cyclic = BTreeMap::new();
        cyclic.insert("stem", BTreeSet::from(["x"]));
        cyclic.insert("x", BTreeSet::from(["y"]));
        cyclic.insert("y", BTreeSet::from(["x"]));
        let err = referential_closure(&cyclic, &["stem"]).unwrap_err();
        assert_eq!(err.members, vec![&"x", &"y"]);
        assert_eq!(
            err.to_string(),
            "cyclic foreign-key reference across x -> y"
        );

        let self_loop = BTreeMap::from([("solo", BTreeSet::from(["solo"]))]);
        assert_eq!(
            referential_closure(&self_loop, &["solo"]),
            Err(ReferenceCycleError {
                members: vec![&"solo"]
            })
        );

        let empty: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        assert_eq!(
            referential_closure(&empty, &["orphan"]),
            Ok(vec![&"orphan"])
        );
        assert_eq!(referential_closure(&empty, &[]), Ok(vec![]));
    }
}
