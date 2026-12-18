//! Contiguous batches whose total item cost does not exceed a shared budget.

use std::{num::NonZeroUsize, ops::Range};

/// An item cannot fit even into an empty batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OversizedItem {
    /// Position of the first oversized item.
    pub index: usize,
    /// Its declared weight.
    pub weight: usize,
}

/// Greedily partitions item weights into maximal contiguous budgeted ranges.
///
/// Zero weights are allowed. If any single item exceeds the budget, returns
/// its index and weight without emitting a partial partition.
///
/// # Errors
/// Returns the first item individually exceeding the budget.
pub fn budgeted_chunks(
    weights: &[usize],
    budget: NonZeroUsize,
) -> Result<Vec<Range<usize>>, OversizedItem> {
    if let Some((index, &weight)) = weights
        .iter()
        .enumerate()
        .find(|(_, weight)| **weight > budget.get())
    {
        return Err(OversizedItem { index, weight });
    }
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut total = 0_usize;
    for (index, &weight) in weights.iter().enumerate() {
        if weight > budget.get().saturating_sub(total) {
            ranges.push(start..index);
            start = index;
            total = 0;
        }
        total = total.saturating_add(weight);
    }
    if start < weights.len() {
        ranges.push(start..weights.len());
    }
    Ok(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_contiguous_items_within_budget_and_rejects_oversized_items() {
        let budget = NonZeroUsize::new(5).expect("nonzero test input");
        assert_eq!(
            budgeted_chunks(&[2, 3, 0, 1, 4, 2], budget).expect("all item weights fit"),
            [0..3, 3..5, 5..6]
        );
        assert_eq!(
            budgeted_chunks(&[0, 0], budget).expect("zero-weight items fit"),
            std::slice::from_ref(&(0..2))
        );
        assert_eq!(
            budgeted_chunks(&[1, 6, 7], budget),
            Err(OversizedItem {
                index: 1,
                weight: 6
            })
        );
        assert_eq!(budgeted_chunks(&[], budget), Ok(Vec::new()));
        assert_eq!(
            budgeted_chunks(
                &[usize::MAX, 1],
                NonZeroUsize::new(usize::MAX).expect("nonzero test input")
            )
            .expect("valid test configuration"),
            [0..1, 1..2]
        );
    }
}
