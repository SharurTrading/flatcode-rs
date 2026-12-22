//! Bottom-up checked rollup across a validated parent-index forest.
//!
//! ```rust
//! use app_components::hierarchical_rollup::hierarchical_rollup_u64;
//!
//! // Node 0 is root with children 1 and 2; node 3 is a child of 1.
//! let parents = [None, Some(0), Some(0), Some(1)];
//! let own_values = [10, 20, 30, 5];
//! assert_eq!(hierarchical_rollup_u64(&parents, &own_values), Ok(vec![65, 25, 30, 5]));
//! ```

use crate::forest_postorder::forest_postorder;
use std::{error::Error, fmt};

/// Errors returned by [`hierarchical_rollup_u64`] and [`hierarchical_rollup_i128`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollupError {
    /// `values.len()` did not match `parents.len()`.
    LengthMismatch {
        /// Number of nodes in `parents`.
        expected: usize,
        /// Number of entries in `values`.
        actual: usize,
    },
    /// Parent array contained an out-of-bounds link or cycle.
    InvalidForest,
    /// Adding a child subtree total into its parent exceeded the output integer range.
    Overflow {
        /// Node index whose subtree sum overflowed.
        node: usize,
    },
}

impl fmt::Display for RollupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, actual } => {
                write!(f, "expected {expected} values, received {actual}")
            }
            Self::InvalidForest => write!(f, "parent links do not form a valid acyclic forest"),
            Self::Overflow { node } => write!(f, "subtree sum overflowed at node {node}"),
        }
    }
}

impl Error for RollupError {}

fn rollup_with<T: Copy>(
    parents: &[Option<usize>],
    values: &[T],
    checked_add: impl Fn(T, T) -> Option<T>,
) -> Result<Vec<T>, RollupError> {
    if parents.len() != values.len() {
        return Err(RollupError::LengthMismatch {
            expected: parents.len(),
            actual: values.len(),
        });
    }
    let order = forest_postorder(parents).ok_or(RollupError::InvalidForest)?;
    let mut totals = values.to_vec();
    for node in order {
        if let Some(parent) = parents[node] {
            totals[parent] = checked_add(totals[parent], totals[node])
                .ok_or(RollupError::Overflow { node: parent })?;
        }
    }
    Ok(totals)
}

/// Computes inclusive subtree totals for unsigned node weights using checked addition.
///
/// Children are accumulated sequentially in ascending child-index postorder.
///
/// # Errors
/// Returns [`RollupError`] on length mismatch, cyclic/invalid forest or `u64` overflow.
pub fn hierarchical_rollup_u64(
    parents: &[Option<usize>],
    values: &[u64],
) -> Result<Vec<u64>, RollupError> {
    rollup_with(parents, values, u64::checked_add)
}

/// Computes inclusive subtree totals for signed node weights using checked `i128` addition.
///
/// Children are accumulated sequentially in ascending child-index postorder, so
/// intermediate partial sums must fit in `i128`.
///
/// # Errors
/// Returns [`RollupError`] on length mismatch, cyclic/invalid forest or `i128` overflow.
pub fn hierarchical_rollup_i128(
    parents: &[Option<usize>],
    values: &[i128],
) -> Result<Vec<i128>, RollupError> {
    rollup_with(parents, values, i128::checked_add)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolls_up_arbitrary_node_numbering_and_disjoint_roots() {
        let parents = [Some(2), Some(0), None, None];
        let values = [10, 5, 1, 7];
        assert_eq!(
            hierarchical_rollup_u64(&parents, &values),
            Ok(vec![15, 5, 16, 7])
        );
        assert_eq!(
            hierarchical_rollup_i128(&parents, &[-10, 4, 1, -2]),
            Ok(vec![-6, 4, -5, -2])
        );
    }

    #[test]
    fn rejects_mismatch_cycle_self_loop_oob_and_overflow_on_both_variants() {
        assert_eq!(
            hierarchical_rollup_u64(&[None], &[1, 2]),
            Err(RollupError::LengthMismatch {
                expected: 1,
                actual: 2
            })
        );
        assert_eq!(
            hierarchical_rollup_i128(&[None], &[1, 2]),
            Err(RollupError::LengthMismatch {
                expected: 1,
                actual: 2
            })
        );
        assert_eq!(
            hierarchical_rollup_u64(&[Some(1), Some(0)], &[1, 1]),
            Err(RollupError::InvalidForest)
        );
        assert_eq!(
            hierarchical_rollup_i128(&[Some(0)], &[1]),
            Err(RollupError::InvalidForest)
        );
        assert_eq!(
            hierarchical_rollup_i128(&[Some(5)], &[1]),
            Err(RollupError::InvalidForest)
        );
        assert_eq!(
            hierarchical_rollup_u64(&[None, Some(0)], &[u64::MAX, 1]),
            Err(RollupError::Overflow { node: 0 })
        );
        assert_eq!(
            hierarchical_rollup_i128(&[None, Some(0)], &[i128::MAX, 1]),
            Err(RollupError::Overflow { node: 0 })
        );
        assert_eq!(
            hierarchical_rollup_i128(&[None, Some(0)], &[i128::MIN, -1]),
            Err(RollupError::Overflow { node: 0 })
        );
        assert_eq!(hierarchical_rollup_u64(&[], &[]).unwrap(), []);
    }
}
