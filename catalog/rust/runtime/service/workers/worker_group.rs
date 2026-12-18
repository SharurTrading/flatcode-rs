//! A bounded, structured task group with explicit joining.

use std::{future::Future, num::NonZeroUsize};

use tokio::task::{AbortHandle, JoinError, JoinSet};

/// Owns at most the configured number of spawned, unjoined tasks.
///
/// Dropping the group requests cancellation of all remaining tasks.
/// Completed tasks still occupy slots until joined.
#[derive(Debug)]
pub struct WorkerGroup<T> {
    tasks: JoinSet<T>,
    limit: NonZeroUsize,
}

impl<T: 'static> WorkerGroup<T> {
    /// Creates an empty group with a positive task limit.
    #[must_use]
    pub fn new(limit: NonZeroUsize) -> Self {
        Self {
            tasks: JoinSet::new(),
            limit,
        }
    }

    /// Whether another task may be spawned without exceeding the limit.
    #[must_use]
    pub fn has_capacity(&self) -> bool {
        self.tasks.len() < self.limit.get()
    }

    /// Whether every spawned task has been joined.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    /// Attempts to spawn a task.
    ///
    /// # Errors
    /// Returns the untouched future if the group is at capacity.
    ///
    /// # Panics
    /// Tokio requires an active runtime.
    pub fn try_spawn<F>(&mut self, future: F) -> Result<AbortHandle, F>
    where
        T: Send,
        F: Future<Output = T> + Send + 'static,
    {
        if self.has_capacity() {
            Ok(self.tasks.spawn(future))
        } else {
            Err(future)
        }
    }

    /// Joins the next completed task. Cancellation does not consume a task.
    pub async fn join_next(&mut self) -> Option<Result<T, JoinError>> {
        self.tasks.join_next().await
    }

    /// Requests cancellation and joins every remaining task, preserving outcomes.
    pub async fn abort_and_join(&mut self) -> Vec<Result<T, JoinError>> {
        self.tasks.abort_all();
        let mut outcomes = Vec::new();
        while let Some(result) = self.tasks.join_next().await {
            outcomes.push(result);
        }
        outcomes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn contract() {
        let mut group = WorkerGroup::new(NonZeroUsize::new(1).unwrap());
        let task = group.try_spawn(std::future::ready(7)).unwrap();
        assert!(!task.is_finished());
        assert!(!group.has_capacity());
        assert!(group.try_spawn(std::future::ready(8)).is_err());
        assert_eq!(group.join_next().await.unwrap().unwrap(), 7);
        assert!(group.is_empty());
        assert!(group.has_capacity());
        let task = group.try_spawn(std::future::pending()).unwrap();
        task.abort();
        let outcomes = group.abort_and_join().await;
        assert_eq!(outcomes.len(), 1);
        assert!(
            outcomes
                .first()
                .unwrap()
                .as_ref()
                .unwrap_err()
                .is_cancelled()
        );
        assert!(group.join_next().await.is_none());
    }
}
