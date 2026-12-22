//! Flatten a collapsible parent-index forest into virtual-table-ready display rows.
//!
//! ```rust
//! use app_components::forest_flatten_rows::forest_flatten_rows;
//!
//! let parents = [None, Some(0), Some(1), Some(0)];
//! let collapsed = [false, true, false, false];
//! assert_eq!(
//!     forest_flatten_rows(&parents, &collapsed),
//!     Some(vec![
//!         app_components::forest_flatten_rows::FlattenedForestRow {
//!             node: 0,
//!             depth: 0,
//!             has_children: true,
//!             is_expanded: true,
//!             is_last_sibling: true
//!         },
//!         app_components::forest_flatten_rows::FlattenedForestRow {
//!             node: 1,
//!             depth: 1,
//!             has_children: true,
//!             is_expanded: false,
//!             is_last_sibling: false
//!         },
//!         app_components::forest_flatten_rows::FlattenedForestRow {
//!             node: 3,
//!             depth: 1,
//!             has_children: false,
//!             is_expanded: true,
//!             is_last_sibling: true
//!         },
//!     ])
//! );
//! ```

use crate::forest_preorder::forest_preorder;

/// Display metadata for one visible row in a flattened hierarchical forest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlattenedForestRow {
    /// Original node index in `parents`.
    pub node: usize,
    /// Zero-based depth (`0` for roots).
    pub depth: usize,
    /// Whether `node` has at least one child in the full forest (even when collapsed).
    pub has_children: bool,
    /// Negation of `collapsed[node]`; callers inspect `has_children` for leaf disclosure UI.
    pub is_expanded: bool,
    /// Whether `node` is the final root or final child of its parent in ascending index order.
    pub is_last_sibling: bool,
}

/// Flattens visible nodes of a collapsible parent-index forest in ascending preorder.
///
/// Returns `None` when `parents.len() != collapsed.len()` or when `parents` contains
/// out-of-bounds parent links or a cycle.
#[must_use]
pub fn forest_flatten_rows(
    parents: &[Option<usize>],
    collapsed: &[bool],
) -> Option<Vec<FlattenedForestRow>> {
    if parents.len() != collapsed.len() {
        return None;
    }
    let order = forest_preorder(parents)?;
    let count = parents.len();
    let mut has_children = vec![false; count];
    let mut last_child = vec![None; count];
    let mut last_root = None;

    for (node, parent) in parents.iter().copied().enumerate() {
        if let Some(parent_idx) = parent {
            has_children[parent_idx] = true;
            last_child[parent_idx] = Some(node);
        } else {
            last_root = Some(node);
        }
    }

    let mut visible = vec![false; count];
    let mut depths = vec![0_usize; count];
    let mut rows = Vec::new();

    for node in order {
        let is_visible = match parents[node] {
            None => true,
            Some(parent_idx) => visible[parent_idx] && !collapsed[parent_idx],
        };
        visible[node] = is_visible;
        if !is_visible {
            continue;
        }
        let depth = match parents[node] {
            None => 0,
            Some(parent_idx) => depths[parent_idx].checked_add(1)?,
        };
        depths[node] = depth;
        let is_last_sibling = match parents[node] {
            None => last_root == Some(node),
            Some(parent_idx) => last_child[parent_idx] == Some(node),
        };
        rows.push(FlattenedForestRow {
            node,
            depth,
            has_children: has_children[node],
            is_expanded: !collapsed[node],
            is_last_sibling,
        });
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_depth_children_expansion_and_last_sibling_flags() {
        let parents = [Some(2), None, Some(1), Some(1), None];
        let collapsed = [false, false, false, false, true];
        assert_eq!(
            forest_flatten_rows(&parents, &collapsed),
            Some(vec![
                FlattenedForestRow {
                    node: 1,
                    depth: 0,
                    has_children: true,
                    is_expanded: true,
                    is_last_sibling: false,
                },
                FlattenedForestRow {
                    node: 2,
                    depth: 1,
                    has_children: true,
                    is_expanded: true,
                    is_last_sibling: false,
                },
                FlattenedForestRow {
                    node: 0,
                    depth: 2,
                    has_children: false,
                    is_expanded: true,
                    is_last_sibling: true,
                },
                FlattenedForestRow {
                    node: 3,
                    depth: 1,
                    has_children: false,
                    is_expanded: true,
                    is_last_sibling: true,
                },
                FlattenedForestRow {
                    node: 4,
                    depth: 0,
                    has_children: false,
                    is_expanded: false,
                    is_last_sibling: true,
                },
            ])
        );
    }

    #[test]
    fn hides_descendants_of_collapsed_parent_and_keeps_has_children() {
        let parents = [None, Some(0), Some(1)];
        let collapsed = [true, false, false];
        assert_eq!(
            forest_flatten_rows(&parents, &collapsed),
            Some(vec![FlattenedForestRow {
                node: 0,
                depth: 0,
                has_children: true,
                is_expanded: false,
                is_last_sibling: true,
            }])
        );
    }

    #[test]
    fn rejects_mismatch_cycles_and_out_of_bounds_parents() {
        assert_eq!(forest_flatten_rows(&[None], &[]), None);
        assert_eq!(
            forest_flatten_rows(&[Some(1), Some(0)], &[false, false]),
            None
        );
        assert_eq!(forest_flatten_rows(&[Some(9)], &[false]), None);
        assert_eq!(forest_flatten_rows(&[], &[]), Some(vec![]));
    }
}
