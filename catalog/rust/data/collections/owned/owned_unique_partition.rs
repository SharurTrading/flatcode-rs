//! Partition owned rows into first occurrences and duplicate rows with original-position diagnostics.

use std::collections::TryReserveError;

/// One duplicate row with original key-conflict coordinates.
#[derive(Debug, PartialEq, Eq)]
pub struct OwnedDuplicate<T> {
    /// Duplicate row's original input index.
    pub index: usize,
    /// Original index of first row with this key.
    pub first: usize,
    /// Duplicate owned row.
    pub value: T,
}

/// Partition into distinct first rows and duplicate rows.
#[derive(Debug, PartialEq, Eq)]
pub struct UniquePartition<T> {
    /// First occurrence of every distinct key, in original order.
    pub unique: Vec<T>,
    /// Duplicate input rows, in original order.
    pub duplicates: Vec<OwnedDuplicate<T>>,
}

/// Failure preparing the complete ownership partition.
#[derive(Debug)]
pub enum UniquePartitionIssue<E> {
    /// Item count exceeds caller budget.
    Budget,
    /// Working or output storage allocation failed.
    Capacity(TryReserveError),
    /// Caller key projection failed.
    Projection {
        /// Original row position.
        index: usize,
        /// Caller projection failure.
        cause: E,
    },
}

/// Failed partition preserving the original input.
#[derive(Debug)]
pub struct UniquePartitionError<T, E> {
    /// Original ordered row values.
    pub values: Vec<T>,
    /// Reason partitioning did not complete.
    pub issue: UniquePartitionIssue<E>,
}

/// Project all keys before moving records into first-occurrence and duplicate collections.
///
/// Projection must leave the borrowed records and ordering-relevant key state unchanged.
///
/// # Errors
/// Returns the original records on budget, capacity or key-projection error.
pub fn owned_unique_partition<T, K: Ord, E>(
    values: Vec<T>,
    max_items: usize,
    mut key: impl FnMut(&T) -> Result<K, E>,
) -> Result<UniquePartition<T>, UniquePartitionError<T, E>> {
    if values.len() > max_items {
        return Err(UniquePartitionError {
            values,
            issue: UniquePartitionIssue::Budget,
        });
    }
    let mut keys = Vec::new();
    let mut duplicates_of = Vec::new();
    if let Err(error) = keys.try_reserve_exact(values.len()) {
        return Err(UniquePartitionError {
            values,
            issue: UniquePartitionIssue::Capacity(error),
        });
    }
    if let Err(error) = duplicates_of.try_reserve_exact(values.len()) {
        return Err(UniquePartitionError {
            values,
            issue: UniquePartitionIssue::Capacity(error),
        });
    }
    duplicates_of.resize(values.len(), None);
    for (index, value) in values.iter().enumerate() {
        match key(value) {
            Ok(key) => keys.push((key, index)),
            Err(cause) => {
                return Err(UniquePartitionError {
                    values,
                    issue: UniquePartitionIssue::Projection { index, cause },
                });
            }
        }
    }
    keys.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    for group in keys.chunk_by(|a, b| a.0 == b.0) {
        if let Some((first, rest)) = group.split_first() {
            for (_, index) in rest {
                duplicates_of[*index] = Some(first.1);
            }
        }
    }
    let duplicates_count = duplicates_of.iter().flatten().count();
    let mut unique = Vec::new();
    let mut duplicates = Vec::new();
    if let Err(error) = unique.try_reserve_exact(values.len().saturating_sub(duplicates_count)) {
        return Err(UniquePartitionError {
            values,
            issue: UniquePartitionIssue::Capacity(error),
        });
    }
    if let Err(error) = duplicates.try_reserve_exact(duplicates_count) {
        return Err(UniquePartitionError {
            values,
            issue: UniquePartitionIssue::Capacity(error),
        });
    }
    for (index, (value, first)) in values.into_iter().zip(duplicates_of).enumerate() {
        if let Some(first) = first {
            duplicates.push(OwnedDuplicate {
                index,
                first,
                value,
            });
        } else {
            unique.push(value);
        }
    }
    Ok(UniquePartition { unique, duplicates })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_first_rows_and_returns_duplicates_with_conflict_positions() {
        let values = vec![
            (2, String::from("a")),
            (1, String::from("b")),
            (2, String::from("c")),
            (2, String::from("d")),
        ];
        let result =
            owned_unique_partition(values, 4, |value| Ok::<_, ()>(value.0)).expect("valid");
        assert_eq!(
            result.unique,
            [(2, String::from("a")), (1, String::from("b"))]
        );
        assert_eq!(
            result.duplicates,
            [
                OwnedDuplicate {
                    index: 2,
                    first: 0,
                    value: (2, String::from("c"))
                },
                OwnedDuplicate {
                    index: 3,
                    first: 0,
                    value: (2, String::from("d"))
                }
            ]
        );
    }

    #[test]
    fn projection_failure_retains_every_original_owned_row() {
        let values = vec![String::from("1"), String::from("bad")];
        let error =
            owned_unique_partition(values, 2, |value| value.parse::<u32>()).expect_err("bad key");
        assert_eq!(error.values, ["1", "bad"]);
        assert!(matches!(
            error.issue,
            UniquePartitionIssue::Projection { index: 1, .. }
        ));
    }
}
