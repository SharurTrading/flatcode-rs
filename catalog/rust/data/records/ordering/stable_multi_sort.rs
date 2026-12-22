//! Deterministic multi-key sorting helpers with explicit direction and null placement.
//!
//! ```rust
//! use app_components::stable_multi_sort::cmp_opt_key;
//! type NullOrder = app_components::stable_multi_sort::NullOrder;
//! type SortDir = app_components::stable_multi_sort::SortDir;
//!
//! let mut rows = [
//!     (1_u64, Some(20_u32), "b"),
//!     (2, None, "a"),
//!     (3, Some(20), "a"),
//!     (4, Some(10), "z"),
//! ];
//! rows.sort_by(|a, b| {
//!     cmp_opt_key(a.1.as_ref(), b.1.as_ref(), SortDir::Asc, NullOrder::Last)
//!         .then_with(|| app_components::stable_multi_sort::cmp_with_dir(a.2, b.2, SortDir::Asc))
//!         .then_with(|| a.0.cmp(&b.0))
//! });
//! assert_eq!(
//!     rows.iter().map(|r| r.0).collect::<Vec<_>>(),
//!     vec![4, 3, 1, 2]
//! );
//! ```

use std::cmp::Ordering;

/// Sort direction for one key column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDir {
    /// Smaller values appear first.
    Asc,
    /// Larger values appear first.
    Desc,
}

/// Placement policy for missing (`None`) values independent of sort direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NullOrder {
    /// Missing values always sort before present values.
    First,
    /// Missing values always sort after present values.
    Last,
}

/// Compares two required values respecting `direction`.
#[must_use]
pub fn cmp_with_dir<T: Ord + ?Sized>(left: &T, right: &T, direction: SortDir) -> Ordering {
    match direction {
        SortDir::Asc => left.cmp(right),
        SortDir::Desc => right.cmp(left),
    }
}

/// Compares two optional values respecting both `direction` and explicit
/// `null_order` so `None` never drifts unexpectedly when toggling ascending/descending.
#[must_use]
pub fn cmp_opt_key<T: Ord + ?Sized>(
    left: Option<&T>,
    right: Option<&T>,
    direction: SortDir,
    null_order: NullOrder,
) -> Ordering {
    match (left, right) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => match null_order {
            NullOrder::First => Ordering::Less,
            NullOrder::Last => Ordering::Greater,
        },
        (Some(_), None) => match null_order {
            NullOrder::First => Ordering::Greater,
            NullOrder::Last => Ordering::Less,
        },
        (Some(l), Some(r)) => cmp_with_dir(l, r, direction),
    }
}

/// Computes a stable sort permutation (original indexes) using the caller's
/// multi-key comparator, breaking remaining ties by original row position.
#[must_use]
pub fn stable_sort_indices<T>(rows: &[T], mut cmp: impl FnMut(&T, &T) -> Ordering) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..rows.len()).collect();
    indices.sort_unstable_by(|&a, &b| cmp(&rows[a], &rows[b]).then_with(|| a.cmp(&b)));
    indices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_nulls_last_or_first_regardless_of_ascending_or_descending_direction() {
        let vals = [None, Some(30), Some(10), Some(20)];
        let asc_last = stable_sort_indices(&vals, |a, b| {
            cmp_opt_key(a.as_ref(), b.as_ref(), SortDir::Asc, NullOrder::Last)
        });
        assert_eq!(asc_last, vec![2, 3, 1, 0]);
        let asc_first = stable_sort_indices(&vals, |a, b| {
            cmp_opt_key(a.as_ref(), b.as_ref(), SortDir::Asc, NullOrder::First)
        });
        assert_eq!(asc_first, vec![0, 2, 3, 1]);
        let desc_last = stable_sort_indices(&vals, |a, b| {
            cmp_opt_key(a.as_ref(), b.as_ref(), SortDir::Desc, NullOrder::Last)
        });
        assert_eq!(desc_last, vec![1, 3, 2, 0]);
        let desc_first = stable_sort_indices(&vals, |a, b| {
            cmp_opt_key(a.as_ref(), b.as_ref(), SortDir::Desc, NullOrder::First)
        });
        assert_eq!(desc_first, vec![0, 1, 3, 2]);
        assert_eq!(cmp_with_dir("a", "b", SortDir::Asc), Ordering::Less);
        assert_eq!(cmp_with_dir("a", "b", SortDir::Desc), Ordering::Greater);
    }

    #[test]
    fn preserves_original_order_on_equal_keys_and_handles_empty_slice() {
        let rows = [(Some(5), 'a'), (Some(5), 'b'), (None, 'c'), (None, 'd')];
        let perm = stable_sort_indices(&rows, |a, b| {
            cmp_opt_key(a.0.as_ref(), b.0.as_ref(), SortDir::Asc, NullOrder::Last)
        });
        assert_eq!(perm, vec![0, 1, 2, 3]);
        assert_eq!(stable_sort_indices::<i32>(&[], Ord::cmp), []);
    }
}
