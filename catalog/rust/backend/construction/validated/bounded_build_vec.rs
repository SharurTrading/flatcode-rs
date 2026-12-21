//! Construct a bounded ordered vector with a fallible per-position factory and recoverable partial results.

use std::collections::TryReserveError;

/// Failure constructing a bounded sequence.
#[derive(Debug)]
pub enum BuildVecError<T, E> {
    /// Requested item count exceeds the caller's limit.
    Budget {
        /// Requested count.
        requested: usize,
        /// Allowed count.
        maximum: usize,
    },
    /// Storage allocation failed before invoking any factory.
    Capacity(TryReserveError),
    /// Factory failed after earlier successful constructions.
    Factory {
        /// Original position of failed construction.
        index: usize,
        /// Owned results constructed before the failure.
        completed: Vec<T>,
        /// Original factory error.
        cause: E,
    },
}

/// Construct exactly count values in increasing position order.
///
/// # Errors
/// Returns exceeded budget, allocation failure, or factory error retaining earlier successes.
pub fn bounded_build_vec<T, E>(
    count: usize,
    max_count: usize,
    mut make: impl FnMut(usize) -> Result<T, E>,
) -> Result<Vec<T>, BuildVecError<T, E>> {
    if count > max_count {
        return Err(BuildVecError::Budget {
            requested: count,
            maximum: max_count,
        });
    }
    let mut completed = Vec::new();
    completed
        .try_reserve_exact(count)
        .map_err(BuildVecError::Capacity)?;
    for index in 0..count {
        match make(index) {
            Ok(value) => completed.push(value),
            Err(cause) => {
                return Err(BuildVecError::Factory {
                    index,
                    completed,
                    cause,
                });
            }
        }
    }
    Ok(completed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_budget_before_invoking_factory() {
        let result =
            bounded_build_vec::<u8, ()>(usize::MAX, 8, |_| panic!("budget must be checked first"));
        assert!(matches!(
            result,
            Err(BuildVecError::Budget {
                requested: usize::MAX,
                maximum: 8
            })
        ));
    }

    #[test]
    fn rejects_impossible_allocation_before_factory_invocation() {
        let result =
            bounded_build_vec::<u8, ()>(usize::MAX, usize::MAX, |_| panic!("capacity check"));
        assert!(matches!(result, Err(BuildVecError::Capacity(_))));
    }

    #[test]
    fn preserves_completed_resources_on_first_factory_failure() {
        let result = bounded_build_vec(4, 4, |index| {
            if index == 2 {
                Err("failed")
            } else {
                Ok(format!("resource-{index}"))
            }
        });
        match result {
            Err(BuildVecError::Factory {
                index,
                completed,
                cause,
            }) => {
                assert_eq!(index, 2);
                assert_eq!(completed, ["resource-0", "resource-1"]);
                assert_eq!(cause, "failed");
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn constructs_every_position_once_in_order() {
        let mut calls = Vec::new();
        let values = bounded_build_vec(3, 3, |index| {
            calls.push(index);
            Ok::<_, ()>(index)
        })
        .expect("success");
        assert_eq!(calls, [0, 1, 2]);
        assert_eq!(values, [0, 1, 2]);
    }
}
