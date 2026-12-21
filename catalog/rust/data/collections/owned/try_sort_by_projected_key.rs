//! Sort owned records stably by fallible projected keys without changing original order until every projection succeeds.

use std::collections::TryReserveError;

/// Why the fallible sorting operation could not proceed.
#[derive(Debug)]
pub enum SortIssue<E> {
    /// Input length exceeds caller budget.
    Budget,
    /// Working storage could not be reserved.
    Capacity(TryReserveError),
    /// Key projection failed at this original input position.
    Projection {
        /// Original position.
        index: usize,
        /// Projection failure.
        cause: E,
    },
}

/// Sorting failure retaining the original input values and order.
#[derive(Debug)]
pub struct SortFailure<T, E> {
    /// Original owned input.
    pub values: Vec<T>,
    /// Reason sorting was rejected.
    pub issue: SortIssue<E>,
}

/// Project each key, then perform an allocation-preflighted stable reorder.
///
/// Projection must not mutate the borrowed records, and keys must maintain stable lawful ordering.
///
/// # Errors
/// Returns original values on budget, storage or projection failure.
pub fn try_sort_by_projected_key<T, K: Ord, E>(
    mut values: Vec<T>,
    max_items: usize,
    mut project: impl FnMut(&T) -> Result<K, E>,
) -> Result<Vec<T>, SortFailure<T, E>> {
    if values.len() > max_items {
        return Err(SortFailure {
            values,
            issue: SortIssue::Budget,
        });
    }
    let mut order = Vec::new();
    if let Err(error) = order.try_reserve_exact(values.len()) {
        return Err(SortFailure {
            values,
            issue: SortIssue::Capacity(error),
        });
    }
    let mut visited = Vec::new();
    if let Err(error) = visited.try_reserve_exact(values.len()) {
        return Err(SortFailure {
            values,
            issue: SortIssue::Capacity(error),
        });
    }
    visited.resize(values.len(), false);
    for (index, value) in values.iter().enumerate() {
        match project(value) {
            Ok(key) => order.push((key, index)),
            Err(cause) => {
                return Err(SortFailure {
                    values,
                    issue: SortIssue::Projection { index, cause },
                });
            }
        }
    }
    order.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    for start in 0..values.len() {
        if visited[start] {
            continue;
        }
        let mut current = start;
        while order[current].1 != start {
            let next = order[current].1;
            values.swap(current, next);
            visited[current] = true;
            current = next;
        }
        visited[current] = true;
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_sort_projects_keys_once_and_preserves_tied_input_order() {
        let values = vec![
            (2, String::from("a")),
            (1, String::from("b")),
            (2, String::from("c")),
        ];
        let mut calls = 0;
        let sorted = try_sort_by_projected_key(values, 3, |row| {
            calls += 1;
            Ok::<_, ()>(row.0)
        })
        .expect("sorted");
        assert_eq!(calls, 3);
        assert_eq!(
            sorted.into_iter().map(|row| row.1).collect::<Vec<_>>(),
            ["b", "a", "c"]
        );
    }

    #[test]
    fn projection_failure_returns_original_unsorted_records() {
        let values = vec![String::from("3"), String::from("bad"), String::from("1")];
        let result = try_sort_by_projected_key(values, 3, |value| value.parse::<u32>());
        let failure = result.expect_err("bad key");
        assert_eq!(failure.values, ["3", "bad", "1"]);
        assert!(matches!(
            failure.issue,
            SortIssue::Projection { index: 1, .. }
        ));
    }

    #[test]
    fn validates_budget_before_projecting_keys() {
        let result =
            try_sort_by_projected_key(vec![1, 2], 1, |_| -> Result<u8, ()> { panic!("budget") });
        assert!(matches!(
            result,
            Err(SortFailure {
                issue: SortIssue::Budget,
                ..
            })
        ));
    }
}
