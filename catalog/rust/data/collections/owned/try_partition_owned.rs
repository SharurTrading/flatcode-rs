//! Partition uniquely owned records using a fallible predicate without losing or moving records until every decision succeeds.

use std::collections::TryReserveError;

/// Why owned partitioning failed.
#[derive(Debug)]
pub enum PartitionIssue<E> {
    /// Input count exceeds the caller's limit.
    Budget,
    /// Working or result storage could not be allocated.
    Capacity(TryReserveError),
    /// Predicate failed at an original item position.
    Predicate {
        /// Original input index.
        index: usize,
        /// Predicate error.
        cause: E,
    },
}

/// Partition failure retaining every original owned record.
#[derive(Debug)]
pub struct PartitionFailure<T, E> {
    /// Original input sequence in unchanged order.
    pub values: Vec<T>,
    /// Reason the partition did not complete.
    pub issue: PartitionIssue<E>,
}

/// Preflight every partition decision, then move items into the two ordered partitions.
///
/// The predicate must not mutate borrowed records through interior mutability.
///
/// # Errors
/// Returns all original values on budget, allocation or predicate error.
pub fn try_partition_owned<T, E>(
    values: Vec<T>,
    max_items: usize,
    mut predicate: impl FnMut(&T) -> Result<bool, E>,
) -> Result<(Vec<T>, Vec<T>), PartitionFailure<T, E>> {
    if values.len() > max_items {
        return Err(PartitionFailure {
            values,
            issue: PartitionIssue::Budget,
        });
    }
    let mut decisions = Vec::new();
    if let Err(error) = decisions.try_reserve_exact(values.len()) {
        return Err(PartitionFailure {
            values,
            issue: PartitionIssue::Capacity(error),
        });
    }
    for (index, value) in values.iter().enumerate() {
        match predicate(value) {
            Ok(decision) => decisions.push(decision),
            Err(cause) => {
                return Err(PartitionFailure {
                    values,
                    issue: PartitionIssue::Predicate { index, cause },
                });
            }
        }
    }
    let accepted_count = decisions.iter().filter(|&&accepted| accepted).count();
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    if let Err(error) = accepted.try_reserve_exact(accepted_count) {
        return Err(PartitionFailure {
            values,
            issue: PartitionIssue::Capacity(error),
        });
    }
    if let Err(error) = rejected.try_reserve_exact(values.len().saturating_sub(accepted_count)) {
        return Err(PartitionFailure {
            values,
            issue: PartitionIssue::Capacity(error),
        });
    }
    for (value, decision) in values.into_iter().zip(decisions) {
        if decision {
            accepted.push(value);
        } else {
            rejected.push(value);
        }
    }
    Ok((accepted, rejected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_ownership_and_order_in_both_partitions() {
        let values = vec![
            String::from("a"),
            String::from("long"),
            String::from("b"),
            String::from("wide"),
        ];
        let (short, long) =
            try_partition_owned(values, 4, |value| Ok::<_, ()>(value.len() == 1)).expect("valid");
        assert_eq!(short, ["a", "b"]);
        assert_eq!(long, ["long", "wide"]);
    }

    #[test]
    fn predicate_failure_returns_complete_original_sequence() {
        let values = vec![String::from("a"), String::from("bad"), String::from("c")];
        let result = try_partition_owned(values, 3, |value| {
            if value == "bad" {
                Err("invalid")
            } else {
                Ok(false)
            }
        });
        let failure = result.expect_err("invalid");
        assert_eq!(failure.values, ["a", "bad", "c"]);
        assert!(matches!(
            failure.issue,
            PartitionIssue::Predicate {
                index: 1,
                cause: "invalid"
            }
        ));
    }
}
