//! Map owned items on scoped worker threads and fold them into one value.

use std::fmt;
use std::thread;

/// Why a parallel reduction could not produce a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReduceError {
    /// At least one worker is required.
    ZeroWorkers,
    /// A worker thread panicked, so its partial result is lost.
    WorkerPanicked,
}

impl fmt::Display for ReduceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroWorkers => formatter.write_str("parallel reduce needs at least one worker"),
            Self::WorkerPanicked => formatter.write_str("a reduce worker panicked"),
        }
    }
}

impl std::error::Error for ReduceError {}

/// Maps each item and folds the results with `combine`, in input order.
///
/// Items split into at most `workers` contiguous chunks. Each scoped
/// worker folds its chunk from a clone of `identity`, combining left to
/// right, and the caller then combines the chunk results in chunk order,
/// so the result is deterministic for a fixed input even when `combine`
/// is not commutative, as long as it is associative and `identity` is its
/// neutral element. Empty input returns `identity` without spawning.
///
/// ```
/// use app_components::parallel_reduce::parallel_reduce;
/// let total = parallel_reduce(vec![1_u64, 2, 3, 4], 2, 0_u64, |n| n, u64::saturating_add)?;
/// assert_eq!(total, 10);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
/// Returns [`ReduceError::ZeroWorkers`] when `workers` is 0 and
/// [`ReduceError::WorkerPanicked`] when any worker thread panics.
pub fn parallel_reduce<T, R, Map, Combine>(
    items: Vec<T>,
    workers: usize,
    identity: R,
    map: Map,
    combine: Combine,
) -> Result<R, ReduceError>
where
    T: Send,
    R: Send + Clone,
    Map: Fn(T) -> R + Sync,
    Combine: Fn(R, R) -> R + Sync,
{
    if workers == 0 {
        return Err(ReduceError::ZeroWorkers);
    }
    if items.is_empty() {
        return Ok(identity);
    }
    let chunk_size = items.len().div_ceil(workers);
    let mut rest = items;
    let mut chunks: Vec<Vec<T>> = Vec::new();
    while !rest.is_empty() {
        let take = chunk_size.min(rest.len());
        chunks.push(rest.drain(..take).collect());
    }
    let partials = thread::scope(|scope| {
        let map = &map;
        let combine = &combine;
        let mut handles = Vec::new();
        for chunk in chunks {
            let seed = identity.clone();
            handles.push(scope.spawn(move || {
                let mut accumulator = seed;
                for item in chunk {
                    accumulator = combine(accumulator, map(item));
                }
                accumulator
            }));
        }
        let mut results = Vec::new();
        let mut failure = None;
        for handle in handles {
            match handle.join() {
                Ok(partial) => results.push(partial),
                Err(_) => {
                    if failure.is_none() {
                        failure = Some(ReduceError::WorkerPanicked);
                    }
                }
            }
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(results),
        }
    })?;
    let mut total = identity;
    for partial in partials {
        total = combine(total, partial);
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_items_across_workers() {
        let items: Vec<u64> = (1..=10).collect();
        let total = parallel_reduce(items, 3, 0_u64, |n| n, u64::saturating_add)
            .expect("reduction succeeds");
        assert_eq!(total, 55);
        let doubled = parallel_reduce(
            vec![1_u64, 2, 3],
            2,
            0_u64,
            |n| n.saturating_mul(2),
            u64::saturating_add,
        )
        .expect("reduction succeeds");
        assert_eq!(doubled, 12);
    }

    #[test]
    fn string_concatenation_order_is_worker_count_independent() {
        let words = || {
            vec![
                String::from("a"),
                String::from("b"),
                String::from("c"),
                String::from("d"),
                String::from("e"),
            ]
        };
        let join = |mut left: String, right: String| {
            left.push_str(&right);
            left
        };
        for workers in [1_usize, 2, 3, 5, 8] {
            let text = parallel_reduce(words(), workers, String::new(), |word| word, join)
                .expect("reduction succeeds");
            assert_eq!(text, "abcde");
        }
    }

    #[test]
    fn empty_input_returns_the_identity() {
        let total = parallel_reduce(Vec::<u64>::new(), 4, 41_u64, |n| n, u64::saturating_add)
            .expect("empty reduction succeeds");
        assert_eq!(total, 41);
    }

    #[test]
    fn zero_workers_are_rejected() {
        let result = parallel_reduce(vec![1_u64], 0, 0_u64, |n| n, u64::saturating_add);
        assert_eq!(result, Err(ReduceError::ZeroWorkers));
        let empty = parallel_reduce(Vec::<u64>::new(), 0, 0_u64, |n| n, u64::saturating_add);
        assert_eq!(empty, Err(ReduceError::ZeroWorkers));
    }

    #[test]
    fn more_workers_than_items_still_reduces() {
        let total = parallel_reduce(vec![5_u64, 7], 16, 0_u64, |n| n, u64::saturating_add)
            .expect("reduction succeeds");
        assert_eq!(total, 12);
    }

    #[test]
    fn worker_panic_is_reported_not_propagated() {
        let result = parallel_reduce(
            vec![1_u64, 2, 3],
            2,
            0_u64,
            |n| {
                assert_ne!(n, 2, "worker failure");
                n
            },
            u64::saturating_add,
        );
        assert_eq!(result, Err(ReduceError::WorkerPanicked));
    }
}
