//! Exact zero-or-one resource selection.
//!
//! ```rust
//! use app_components::knapsack_selection::knapsack_selection;
//! let items = [(4, 8), (3, 6), (2, 5)];
//! let capacity = 5;
//! let cells = (items.len() + 1) * (capacity + 1);
//! let plan = knapsack_selection(&items, capacity, cells);
//! assert!(matches!(plan, Ok(p) if p.item_indices == [1, 2] && p.used_weight == 5 && p.total_value == 11));
//! ```

use std::alloc::Layout;

/// Failure to compute the resource selection within its configured budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnapsackError {
    /// The dynamic-programming table exceeds its cell budget or index range.
    TableLimit,
    /// Total value exceeds its representation.
    ValueOverflow,
}

/// An optimal subset of input items.
#[derive(Debug, PartialEq, Eq)]
pub struct KnapsackSelection {
    /// Chosen input indices in ascending order.
    pub item_indices: Vec<usize>,
    /// Total resource consumption of the selected items.
    pub used_weight: usize,
    /// Exact accumulated value.
    pub total_value: u128,
}

/// Maximizes total value within a resource capacity, choosing each item at most once.
///
/// Each item is `(weight, value)`. Zero-weight items are permitted. When
/// a new item yields the same value as the best previous subset, omit it.
/// The caller budgets `(items.len() + 1) * (capacity + 1)` u128 table cells
/// and their row overhead. Work also scales with the table size.
///
/// # Errors
/// Returns an error when the table exceeds the cell budget or representable
/// dimensions, or accumulated value overflows.
pub fn knapsack_selection(
    items: &[(usize, u64)],
    capacity: usize,
    max_cells: usize,
) -> Result<KnapsackSelection, KnapsackError> {
    let width = capacity.checked_add(1).ok_or(KnapsackError::TableLimit)?;
    let height = items
        .len()
        .checked_add(1)
        .ok_or(KnapsackError::TableLimit)?;
    let cells = width.checked_mul(height).ok_or(KnapsackError::TableLimit)?;
    if cells > max_cells {
        return Err(KnapsackError::TableLimit);
    }
    Layout::array::<u128>(width).map_err(|_| KnapsackError::TableLimit)?;
    Layout::array::<Vec<u128>>(height).map_err(|_| KnapsackError::TableLimit)?;
    let mut rows = Vec::with_capacity(height);
    rows.push(vec![0_u128; width]);
    for (index, &(weight, value)) in items.iter().enumerate() {
        let previous = &rows[index];
        let mut row = Vec::with_capacity(width);
        for (available, &without) in previous.iter().enumerate() {
            let best = if let Some(remainder) = available.checked_sub(weight) {
                let included = previous[remainder]
                    .checked_add(u128::from(value))
                    .ok_or(KnapsackError::ValueOverflow)?;
                without.max(included)
            } else {
                without
            };
            row.push(best);
        }
        rows.push(row);
    }
    let total_value = rows[items.len()][capacity];
    let mut remaining = capacity;
    let mut item_indices = Vec::new();
    for (index, &(weight, _)) in items.iter().enumerate().rev() {
        if rows[index.saturating_add(1)][remaining] != rows[index][remaining] {
            item_indices.push(index);
            remaining = remaining.saturating_sub(weight);
        }
    }
    item_indices.reverse();
    Ok(KnapsackSelection {
        item_indices,
        used_weight: capacity.saturating_sub(remaining),
        total_value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_the_best_combination_instead_of_the_largest_item() {
        let items = [(4, 8), (3, 6), (2, 5)];
        assert_eq!(
            knapsack_selection(&items, 5, 24),
            Ok(KnapsackSelection {
                item_indices: vec![1, 2],
                used_weight: 5,
                total_value: 11
            })
        );
    }

    #[test]
    fn includes_positive_zero_weight_items_once_and_skips_valueless_items() {
        assert_eq!(
            knapsack_selection(&[(0, 6), (1, 2), (0, 0), (0, 4)], 0, 5),
            Ok(KnapsackSelection {
                item_indices: vec![0, 3],
                used_weight: 0,
                total_value: 10
            })
        );
    }

    #[test]
    fn tie_retains_the_earlier_subset_and_does_not_repeat_items() {
        assert_eq!(
            knapsack_selection(&[(2, 7), (2, 7)], 3, 12),
            Ok(KnapsackSelection {
                item_indices: vec![0],
                used_weight: 2,
                total_value: 7
            })
        );
    }

    #[test]
    fn rejects_an_insufficient_table_budget_before_allocating() {
        assert_eq!(
            knapsack_selection(&[(1, 1)], 3, 7),
            Err(KnapsackError::TableLimit)
        );
        assert_eq!(
            knapsack_selection(&[(1, 1)], usize::MAX, usize::MAX),
            Err(KnapsackError::TableLimit)
        );
    }

    #[test]
    fn rejects_rows_that_fit_the_cell_budget_but_exceed_the_byte_limit() {
        let capacity = usize::MAX / size_of::<u128>();
        assert_eq!(
            knapsack_selection(&[], capacity, usize::MAX),
            Err(KnapsackError::TableLimit)
        );
    }

    #[test]
    fn empty_selection_and_widened_value_arithmetic_are_exact() {
        assert_eq!(
            knapsack_selection(&[], 5, 6),
            Ok(KnapsackSelection {
                item_indices: vec![],
                used_weight: 0,
                total_value: 0
            })
        );
        assert_eq!(
            knapsack_selection(&[(0, u64::MAX), (0, u64::MAX)], 0, 3),
            Ok(KnapsackSelection {
                item_indices: vec![0, 1],
                used_weight: 0,
                total_value: u128::from(u64::MAX).saturating_mul(2),
            })
        );
    }

    #[test]
    fn compares_maximum_value_against_all_subsets_of_small_inputs() {
        let items = [(0, 2), (1, 3), (2, 6), (2, 5)];
        for capacity in 0..=5_usize {
            let mut best = 0_u128;
            for mask in 0..16_u8 {
                let included = items
                    .iter()
                    .zip([1, 2, 4, 8])
                    .filter(|(_, bit)| mask & bit != 0);
                let (weight, value) =
                    included.fold((0_usize, 0_u128), |(weight, value), (&(w, v), _)| {
                        (
                            weight.saturating_add(w),
                            value.saturating_add(u128::from(v)),
                        )
                    });
                if weight <= capacity {
                    best = best.max(value);
                }
            }
            let selection = knapsack_selection(&items, capacity, 30).expect("small table");
            assert_eq!(selection.total_value, best);
            assert!(
                selection
                    .item_indices
                    .windows(2)
                    .all(|pair| pair[0] < pair[1])
            );
            assert_eq!(
                selection.used_weight,
                selection
                    .item_indices
                    .iter()
                    .map(|&index| items[index].0)
                    .sum::<usize>()
            );
            assert!(selection.used_weight <= capacity);
            assert_eq!(
                selection.total_value,
                selection
                    .item_indices
                    .iter()
                    .map(|&index| u128::from(items[index].1))
                    .sum::<u128>()
            );
        }
    }
}
