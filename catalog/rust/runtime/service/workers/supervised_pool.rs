//! A bounded pool that retains spawned tasks until they are joined or aborted.
//!
//! Tasks enter through a [`BoundedSpawnGate`], so at most a fixed number
//! run at once, and every spawned task is retained as an [`OwnedTask`]
//! until the caller joins or aborts the pool. Dropping the pool aborts
//! every retained task.

use std::collections::VecDeque;
use std::future::Future;

use tokio::task::JoinError;

use crate::bounded_spawn_gate::{BoundedSpawnGate, SpawnLimitError};
use crate::owned_task::OwnedTask;

/// A concurrency-bounded collection of owned tasks with one output type.
///
/// Submission waits for a gate permit, so `submit` itself applies
/// backpressure at the cap. Completed tasks stay retained (and keep
/// counting as active) until [`join_all`](Self::join_all) or
/// [`abort_all`](Self::abort_all) drains them: [`OwnedTask`] exposes no
/// finished check, so the pool never prunes silently and no outcome is
/// ever discarded without being returned to the caller.
#[derive(Debug)]
pub struct SupervisedPool<T> {
    gate: BoundedSpawnGate,
    tasks: VecDeque<OwnedTask<T>>,
    completed: Vec<Result<T, JoinError>>,
}

impl<T: Send + 'static> SupervisedPool<T> {
    /// Creates an empty pool running at most `max_concurrent` tasks at once.
    ///
    /// # Errors
    /// Returns [`SpawnLimitError`] if the limit is zero or exceeds Tokio's maximum.
    pub fn new(max_concurrent: usize) -> Result<Self, SpawnLimitError> {
        Ok(Self {
            gate: BoundedSpawnGate::new(max_concurrent)?,
            tasks: VecDeque::new(),
            completed: Vec::new(),
        })
    }

    /// Waits for a free permit, spawns `future`, and retains its handle.
    ///
    /// At the concurrency cap this waits until a running task finishes.
    /// Cancelling the wait drops `future` without running it and retains
    /// nothing.
    ///
    /// # Panics
    /// Requires an active Tokio runtime once a permit is acquired.
    pub async fn submit(&mut self, future: impl Future<Output = T> + Send + 'static) {
        let task = self.gate.spawn(future).await;
        self.tasks.push_back(task);
    }

    /// Joins every retained task in submission order and empties the pool.
    ///
    /// Cancelling the wait keeps completed outcomes and pending tasks for the next join.
    /// Each retained task contributes exactly one outcome: its value, or
    /// the join error if it was cancelled or panicked. The pool stays
    /// usable afterwards, and joining an empty pool returns an empty list.
    pub async fn join_all(&mut self) -> Vec<Result<T, JoinError>> {
        while let Some(task) = self.tasks.front_mut() {
            if let Some(outcome) = task.join().await {
                self.completed.push(outcome);
            }
            self.tasks.pop_front();
        }
        std::mem::take(&mut self.completed)
    }

    /// Aborts every retained task, then joins them in submission order.
    ///
    /// All aborts are requested before any join, so tasks wind down
    /// concurrently. A task that finished before its abort took effect
    /// still reports its value. The pool is empty afterwards.
    pub async fn abort_all(&mut self) -> Vec<Result<T, JoinError>> {
        for task in &self.tasks {
            task.abort();
        }
        self.join_all().await
    }

    /// Returns how many submitted outcomes the caller has yet to collect.
    ///
    /// A task that has finished but not been joined still counts; its
    /// outcome is waiting to be observed through `join_all`.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.tasks.len().saturating_add(self.completed.len())
    }

    /// Returns whether no tasks are retained.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty() && self.completed.is_empty()
    }

    /// Returns how many more tasks could start without waiting.
    #[must_use]
    pub fn available_permits(&self) -> usize {
        self.gate.available_permits()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[tokio::test(flavor = "current_thread")]
    async fn interrupted_join_preserves_completed_results_and_pending_work() {
        let mut pool = SupervisedPool::new(1).expect("one worker");
        pool.submit(std::future::ready(1)).await;
        let (finish, pending) = oneshot::channel();
        pool.submit(async move { pending.await.expect("finish signalled") })
            .await;
        tokio::select! {
            biased;
            _ = pool.join_all() => panic!("second task is waiting"),
            () = std::future::ready(()) => {}
        }
        assert_eq!(pool.active_count(), 2);
        assert_eq!(pool.completed.len(), 1);
        finish.send(2).expect("second task retained");
        let results = pool
            .join_all()
            .await
            .into_iter()
            .collect::<Result<Vec<_>, _>>();
        assert_eq!(results.expect("both tasks joined"), [1, 2]);
        assert!(pool.is_empty());
    }

    #[test]
    fn rejects_zero_concurrency() {
        assert!(matches!(
            SupervisedPool::<()>::new(0),
            Err(SpawnLimitError::Zero)
        ));
        assert!(matches!(
            SupervisedPool::<()>::new(usize::MAX),
            Err(SpawnLimitError::TooMany)
        ));
        let pool = SupervisedPool::<()>::new(2).expect("positive limit");
        assert_eq!(pool.available_permits(), 2);
        assert_eq!(pool.active_count(), 0);
        assert!(pool.is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn join_all_returns_values_in_submission_order() {
        let mut pool = SupervisedPool::new(3).expect("positive limit");
        pool.submit(std::future::ready(1)).await;
        pool.submit(std::future::ready(2)).await;
        pool.submit(std::future::ready(3)).await;
        assert_eq!(pool.active_count(), 3);
        let outcomes = pool.join_all().await;
        let values: Vec<i32> = outcomes
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .expect("every task completes");
        assert_eq!(values, vec![1, 2, 3]);
        assert_eq!(pool.active_count(), 0);
        assert!(pool.is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn join_all_on_an_empty_pool_returns_no_outcomes() {
        let mut pool = SupervisedPool::<i32>::new(1).expect("positive limit");
        assert_eq!(pool.join_all().await.len(), 0);
        pool.submit(std::future::ready(9)).await;
        assert_eq!(pool.join_all().await.len(), 1);
        assert_eq!(pool.join_all().await.len(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn submit_at_the_cap_waits_until_a_running_task_finishes() {
        let mut pool = SupervisedPool::new(1).expect("positive limit");
        let (release, held) = oneshot::channel::<()>();
        pool.submit(async move {
            let _ignored = held.await;
            1
        })
        .await;
        assert_eq!(pool.available_permits(), 0);
        {
            let mut second_submit = std::pin::pin!(pool.submit(std::future::ready(2)));
            assert!(
                std::future::poll_fn(|context| std::task::Poll::Ready(
                    second_submit.as_mut().poll(context).is_pending()
                ))
                .await
            );
            release.send(()).expect("first task is gated");
            second_submit.await;
        }
        let outcomes = pool.join_all().await;
        let values: Vec<i32> = outcomes
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .expect("every task completes");
        assert_eq!(values, vec![1, 2]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn abort_all_cancels_pending_tasks_and_empties_the_pool() {
        let mut pool = SupervisedPool::new(2).expect("positive limit");
        pool.submit(std::future::ready(1)).await;
        pool.submit(std::future::pending::<i32>()).await;
        let outcomes = pool.abort_all().await;
        assert_eq!(outcomes.len(), 2);
        assert!(matches!(outcomes[1], Err(ref error) if error.is_cancelled()));
        assert_eq!(pool.active_count(), 0);
        assert_eq!(pool.available_permits(), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn pool_accepts_new_work_after_join_all() {
        let mut pool = SupervisedPool::new(1).expect("positive limit");
        pool.submit(std::future::ready("first")).await;
        assert_eq!(pool.join_all().await.len(), 1);
        pool.submit(std::future::ready("second")).await;
        let outcomes = pool.join_all().await;
        assert_eq!(
            outcomes
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .expect("task completes"),
            vec!["second"]
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_the_pool_aborts_retained_tasks() {
        let (sender, receiver) = oneshot::channel::<()>();
        let mut pool = SupervisedPool::new(1).expect("positive limit");
        pool.submit(async move {
            let _sender = sender;
            std::future::pending::<()>().await;
        })
        .await;
        drop(pool);
        assert!(receiver.await.is_err());
    }
}
