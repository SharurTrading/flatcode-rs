//! Move an existing node and its subtree to a new parent while preserving forest acyclicity.

/// Move an existing node and its subtree to a new parent while preserving forest acyclicity.
///
/// Returns false without mutating when the forest or node is invalid or the proposed parent is inside its own subtree.
#[must_use]
pub fn forest_move_subtree(
    parents: &mut [Option<usize>],
    node: usize,
    destination: Option<usize>,
) -> bool {
    if node >= parents.len() || crate::forest_depths::forest_depths(parents).is_none() {
        return false;
    }
    let mut cursor = destination;
    while let Some(index) = cursor {
        if index == node {
            return false;
        }
        let Some(parent) = parents.get(index) else {
            return false;
        };
        cursor = *parent;
    }
    parents[node] = destination;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_subtree_without_reparenting_descendants() {
        let mut parents = [None, Some(0), Some(1), None];
        assert!(forest_move_subtree(&mut parents, 1, Some(3)));
        assert_eq!(parents, [None, Some(3), Some(1), None]);
    }

    #[test]
    fn rejects_cycle_atomically() {
        let mut parents = [None, Some(0), Some(1)];
        assert!(!forest_move_subtree(&mut parents, 0, Some(2)));
        assert_eq!(parents, [None, Some(0), Some(1)]);
    }

    #[test]
    fn invalid_destination_leaves_existing_links_intact() {
        let mut parents = [None, Some(0)];
        assert!(!forest_move_subtree(&mut parents, 1, Some(2)));
        assert_eq!(parents, [None, Some(0)]);
    }

    #[test]
    fn accepts_exactly_the_moves_that_leave_a_valid_forest() {
        let original = [None, Some(0), Some(1), Some(1), None];
        for node in 0..original.len() {
            for destination in (0..original.len()).map(Some).chain([None]) {
                let mut proposed = original;
                proposed[node] = destination;
                let valid = crate::forest_depths::forest_depths(&proposed).is_some();
                let mut actual = original;
                assert_eq!(forest_move_subtree(&mut actual, node, destination), valid);
                assert_eq!(actual, if valid { proposed } else { original });
            }
        }
    }
}
