//! Plan ordered message batches under independent count and weight limits.
use std::num::{NonZeroU64, NonZeroUsize};

/// Returns the greatest prefix length within both budgets. Returns `None`
/// when the first message alone is oversized, and zero for an empty queue.
#[must_use]
pub fn delivery_batch_prefix(
    costs: &[NonZeroU64],
    count: NonZeroUsize,
    budget: NonZeroU64,
) -> Option<usize> {
    if costs.first().is_some_and(|first| *first > budget) {
        return None;
    }
    let mut remaining = budget.get();
    Some(
        costs
            .iter()
            .take(count.get())
            .take_while(|cost| {
                if let Some(rest) = remaining.checked_sub(cost.get()) {
                    remaining = rest;
                    true
                } else {
                    false
                }
            })
            .count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stops_at_first_message_that_would_exceed_weight_budget() {
        let costs = [NonZeroU64::MIN, NonZeroU64::MAX, NonZeroU64::MIN];
        assert_eq!(
            delivery_batch_prefix(&costs, NonZeroUsize::MAX, NonZeroU64::MAX),
            Some(1)
        );
    }
    #[test]
    fn exact_fit_count_and_empty_batches_are_supported() {
        assert_eq!(
            delivery_batch_prefix(&[NonZeroU64::MIN; 3], NonZeroUsize::MIN, NonZeroU64::MIN),
            Some(1)
        );
        assert_eq!(
            delivery_batch_prefix(&[], NonZeroUsize::MIN, NonZeroU64::MIN),
            Some(0)
        );
    }
    #[test]
    fn oversized_head_is_reported_instead_of_skipped() {
        assert_eq!(
            delivery_batch_prefix(
                &[NonZeroU64::MAX, NonZeroU64::MIN],
                NonZeroUsize::MAX,
                NonZeroU64::MIN
            ),
            None
        );
    }
    #[test]
    fn count_limit_stops_batch_even_with_remaining_budget() {
        assert_eq!(
            delivery_batch_prefix(&[NonZeroU64::MIN; 3], NonZeroUsize::MIN, NonZeroU64::MAX),
            Some(1)
        );
    }
}
