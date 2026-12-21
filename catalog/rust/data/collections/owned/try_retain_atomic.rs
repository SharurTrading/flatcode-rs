//! Evaluate every fallible retain decision before removing any owned vector item.

use std::collections::TryReserveError;

/// Failure planning a vector retention operation.
#[derive(Debug)]
pub enum RetainIssue<E> {
    /// Item count exceeds caller budget.
    Budget,
    /// Decision storage could not be allocated.
    Capacity(TryReserveError),
    /// Predicate failed at an original input position.
    Predicate {
        /// Original input position.
        index: usize,
        /// Original predicate error.
        cause: E,
    },
}

/// Evaluate all retain decisions before changing the vector.
///
/// The predicate must not mutate source records through interior mutability. External callback side effects are outside this transaction.
///
/// # Errors
/// Reports budget, decision allocation failure or predicate failure; no item has been removed.
pub fn try_retain_atomic<T, E>(
    values: &mut Vec<T>,
    max_items: usize,
    mut predicate: impl FnMut(&T) -> Result<bool, E>,
) -> Result<(), RetainIssue<E>> {
    if values.len() > max_items {
        return Err(RetainIssue::Budget);
    }
    let mut decisions = Vec::new();
    decisions
        .try_reserve_exact(values.len())
        .map_err(RetainIssue::Capacity)?;
    for (index, value) in values.iter().enumerate() {
        decisions.push(predicate(value).map_err(|cause| RetainIssue::Predicate { index, cause })?);
    }
    let mut position = 0_usize;
    // retain visits each original value exactly once in order.
    values.retain(|_| {
        let keep = decisions[position];
        position = position.saturating_add(1);
        keep
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predicate_failure_does_not_remove_earlier_rejected_items() {
        let mut values = vec![1, 2, 3];
        let result = try_retain_atomic(&mut values, 3, |value| {
            if *value == 2 {
                Err("failed")
            } else {
                Ok(false)
            }
        });
        assert!(matches!(
            result,
            Err(RetainIssue::Predicate {
                index: 1,
                cause: "failed"
            })
        ));
        assert_eq!(values, [1, 2, 3]);
    }

    #[test]
    fn successful_filter_preserves_survivor_order_and_ownership() {
        let mut values = vec![String::from("a"), String::from("long"), String::from("b")];
        try_retain_atomic(&mut values, 3, |value| Ok::<_, ()>(value.len() == 1)).expect("valid");
        assert_eq!(values, ["a", "b"]);
    }
}
