//! Bounded parallel mapping that preserves input order.

use std::{collections::BTreeMap, future::Future, num::NonZeroUsize};

use tokio::task::{JoinError, JoinSet};

/// The ordered map failed to produce a complete result.
#[derive(Debug)]
pub enum ParallelMapError<E> {
    /// A mapping operation returned an error.
    Operation(E),
    /// A task panicked or was cancelled.
    Join(JoinError),
}

/// Runs at most `parallelism` operations concurrently and returns input-order results.
///
/// The iterator is consumed progressively. On the first observed operation or
/// join error, cancels and joins outstanding tasks and returns that error.
/// The input must be finite and the futures must tolerate cancellation.
/// Dropping the map future requests cancellation of outstanding tasks.
///
/// # Errors
/// Returns the first observed operation failure or task join error.
///
/// # Panics
/// Requires an active Tokio runtime to spawn tasks.
pub async fn ordered_parallel_map<I, T, E, F>(
    inputs: I,
    parallelism: NonZeroUsize,
    mut map: impl FnMut(I::Item) -> F,
) -> Result<Vec<T>, ParallelMapError<E>>
where
    I: IntoIterator,
    T: Send + 'static,
    E: Send + 'static,
    F: Future<Output = Result<T, E>> + Send + 'static,
{
    let mut inputs = inputs.into_iter().fuse().enumerate();
    let mut tasks = JoinSet::new();
    let mut output = BTreeMap::new();
    loop {
        while tasks.len() < parallelism.get() {
            let Some((index, input)) = inputs.next() else {
                break;
            };
            let future = map(input);
            tasks.spawn(async move { (index, future.await) });
        }
        let Some(result) = tasks.join_next().await else {
            break;
        };
        let (index, result) = match result {
            Ok((index, Ok(value))) => (index, value),
            Ok((_, Err(error))) => {
                tasks.shutdown().await;
                return Err(ParallelMapError::Operation(error));
            }
            Err(error) => {
                tasks.shutdown().await;
                return Err(ParallelMapError::Join(error));
            }
        };
        output.insert(index, result);
    }
    Ok(output.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[tokio::test(flavor = "current_thread")]
    async fn preserves_input_order_when_results_finish_out_of_order() {
        let parallelism = NonZeroUsize::new(2).expect("nonzero test input");
        let (first_send, first) = oneshot::channel::<u32>();
        let (second_send, second) = oneshot::channel::<u32>();
        let (third_send, third) = oneshot::channel::<u32>();
        second_send.send(20).expect("receiver is still active");
        third_send.send(30).expect("receiver is still active");
        let operation = tokio::spawn(ordered_parallel_map(
            [first, second, third],
            parallelism,
            |receiver| receiver,
        ));
        first_send.send(10).expect("receiver is still active");
        assert_eq!(
            operation
                .await
                .expect("map task joins successfully")
                .expect("all input operations succeed"),
            [10, 20, 30]
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn returns_operation_failure() {
        let parallelism = NonZeroUsize::new(2).expect("positive parallelism");
        let failure =
            ordered_parallel_map([Ok(1), Err("failed")], parallelism, std::future::ready).await;
        assert!(matches!(
            failure,
            Err(ParallelMapError::Operation("failed"))
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn empty_input_returns_empty_results() {
        let parallelism = NonZeroUsize::new(2).expect("positive parallelism");
        assert_eq!(
            ordered_parallel_map(
                std::iter::empty::<Result<u32, ()>>(),
                parallelism,
                std::future::ready
            )
            .await
            .expect("empty input produces a successful empty result"),
            [] as [u32; 0]
        );
    }
}
