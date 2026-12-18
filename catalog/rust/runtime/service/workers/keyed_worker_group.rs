//! A bounded task group that admits at most one outstanding task per key.

use std::{collections::HashMap, future::Future, num::NonZeroUsize};

use tokio::task::{AbortHandle, Id, JoinError, JoinSet};

/// A task rejected before spawning, with its key and untouched future.
#[derive(Debug)]
pub enum RejectedTask<K, F> {
    /// The key already has an outstanding task.
    Duplicate(K, F),
    /// All task slots remain occupied.
    Full(K, F),
}

/// The outcome of a joined keyed task.
#[derive(Debug)]
pub struct KeyedOutcome<K, T> {
    /// The key that was bound at admission.
    pub key: Option<K>,
    /// Task output or explicit join failure.
    pub result: Result<T, JoinError>,
}

/// Owns keyed tasks until joined, including failed and completed tasks.
///
/// Use small equality-comparable keys. Admission scans currently occupied keys;
/// no task may be admitted with the same key until its predecessor is joined.
/// Dropping the group aborts outstanding tasks.
#[derive(Debug)]
pub struct KeyedWorkerGroup<K, T> {
    tasks: JoinSet<T>,
    keys: HashMap<Id, K>,
    limit: NonZeroUsize,
}

impl<K: Eq, T: Send + 'static> KeyedWorkerGroup<K, T> {
    /// Creates an empty keyed task group.
    #[must_use]
    pub fn new(limit: NonZeroUsize) -> Self {
        Self {
            tasks: JoinSet::new(),
            keys: HashMap::new(),
            limit,
        }
    }

    /// Attempts to spawn the task if its key and a slot are available.
    ///
    /// # Errors
    /// Returns the untouched task and key on duplicate or full admission.
    ///
    /// # Panics
    /// Requires an active Tokio runtime to spawn.
    pub fn try_spawn<F>(&mut self, key: K, future: F) -> Result<AbortHandle, RejectedTask<K, F>>
    where
        F: Future<Output = T> + Send + 'static,
    {
        if self.keys.values().any(|active| active == &key) {
            return Err(RejectedTask::Duplicate(key, future));
        }
        if self.keys.len() >= self.limit.get() {
            return Err(RejectedTask::Full(key, future));
        }
        let handle = self.tasks.spawn(future);
        self.keys.insert(handle.id(), key);
        Ok(handle)
    }

    /// Joins the next task and releases its key even if the task failed.
    ///
    /// Cancellation of the join wait leaves the key reserved.
    pub async fn join_next(&mut self) -> Option<KeyedOutcome<K, T>> {
        let (id, result) = match self.tasks.join_next_with_id().await? {
            Ok((id, output)) => (id, Ok(output)),
            Err(error) => (error.id(), Err(error)),
        };
        Some(KeyedOutcome {
            key: self.keys.remove(&id),
            result,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn contract() {
        let mut workers = KeyedWorkerGroup::new(NonZeroUsize::new(1).unwrap());
        let first = workers
            .try_spawn("x", std::future::pending::<u32>())
            .unwrap();
        assert!(matches!(
            workers.try_spawn("x", std::future::ready(2)),
            Err(RejectedTask::Duplicate("x", _))
        ));
        assert!(matches!(
            workers.try_spawn("y", std::future::ready(3)),
            Err(RejectedTask::Full("y", _))
        ));
        first.abort();
        let result = workers.join_next().await.unwrap();
        assert_eq!(result.key, Some("x"));
        assert!(result.result.unwrap_err().is_cancelled());
        workers.try_spawn("x", std::future::ready(4)).unwrap();
        let result = workers.join_next().await.unwrap();
        assert_eq!(result.key, Some("x"));
        assert_eq!(result.result.unwrap(), 4);
        assert!(workers.join_next().await.is_none());
    }
}
