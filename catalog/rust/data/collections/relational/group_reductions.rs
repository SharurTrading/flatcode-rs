//! Fallible group-by reduction with original row diagnostics.

use std::collections::BTreeMap;

/// Reduction failed at an input row.
#[derive(Debug, PartialEq, Eq)]
pub struct ReductionFailure<E> {
    /// Original row position.
    pub position: usize,
    /// Caller-defined failure.
    pub error: E,
}

/// Applies a fold independently to each key's records.
///
/// # Errors
/// Returns the first reducer failure, discarding partial aggregates.
pub fn group_reductions<T, K: Ord, A, E>(
    rows: &[T],
    mut key: impl FnMut(&T) -> K,
    mut initial: impl FnMut() -> A,
    mut reduce: impl FnMut(&mut A, &T) -> Result<(), E>,
) -> Result<BTreeMap<K, A>, ReductionFailure<E>> {
    let mut aggregates = BTreeMap::new();
    for (position, row) in rows.iter().enumerate() {
        let accumulator = aggregates.entry(key(row)).or_insert_with(&mut initial);
        reduce(accumulator, row).map_err(|error| ReductionFailure { position, error })?;
    }
    Ok(aggregates)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_groups_independently() {
        let rows = [("one", 3_u8), ("two", 9), ("one", 4)];
        let totals = group_reductions(
            &rows,
            |r| r.0,
            || 0_u8,
            |sum, row| {
                *sum = sum.checked_add(row.1).ok_or("overflow")?;
                Ok::<(), &str>(())
            },
        );
        assert_eq!(totals, Ok(BTreeMap::from([("one", 7), ("two", 9)])));
    }

    #[test]
    fn reports_original_position_of_overflow() {
        let rows = [(1, 255_u8), (2, 2), (1, 1)];
        let totals = group_reductions(
            &rows,
            |r| r.0,
            || 0_u8,
            |sum, row| {
                *sum = sum.checked_add(row.1).ok_or("overflow")?;
                Ok::<(), &str>(())
            },
        );
        assert_eq!(
            totals,
            Err(ReductionFailure {
                position: 2,
                error: "overflow"
            })
        );
    }

    #[test]
    fn empty_input_never_initializes_a_group() {
        let mut called = false;
        let totals = group_reductions(
            &[] as &[u8],
            |r| *r,
            || {
                called = true;
                0_u8
            },
            |_, _| Ok::<(), ()>(()),
        );
        assert_eq!(totals, Ok(BTreeMap::new()));
        assert!(!called);
    }
}
