//! Spawn owned tasks through a shared concurrency permit gate.

use std::fmt;
use std::future::Future;
use std::sync::Arc;

use tokio::sync::Semaphore;

use crate::owned_task::OwnedTask;

/// A spawn gate requires a limit supported by the Tokio semaphore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnLimitError {
    /// A gate with no permits could never spawn a task.
    Zero,
    /// The requested permit count exceeds Tokio's semaphore limit.
    TooMany,
}

impl fmt::Display for SpawnLimitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Zero => "max concurrent tasks must be positive",
            Self::TooMany => "max concurrent tasks exceeds the semaphore limit",
        })
    }
}

impl std::error::Error for SpawnLimitError {}

/// Cheaply cloneable gate bounding how many spawned tasks run at once.
///
/// Every clone shares one semaphore. A spawned task holds its permit
/// inside its own future, so the permit is freed when that future ends
/// or is dropped: after an abort, the permit frees once the aborted
/// future has been dropped, which joining the abort
/// ([`OwnedTask::abort_and_join`]) guarantees. Aborting without joining
/// leaves the release to the runtime's task teardown. The semaphore is
/// never closed, so waiting for a permit can only be cancelled by
/// dropping the spawn future itself.
#[derive(Debug, Clone)]
pub struct BoundedSpawnGate {
    semaphore: Arc<Semaphore>,
}

impl BoundedSpawnGate {
    /// Creates a gate allowing `max_concurrent` tasks at once.
    ///
    /// A zero limit is rejected rather than honored: such a gate could
    /// never spawn, so it can only be a configuration error.
    ///
    /// # Errors
    /// Returns [`SpawnLimitError`] outside `1..=Semaphore::MAX_PERMITS`.
    pub fn new(max_concurrent: usize) -> Result<Self, SpawnLimitError> {
        if max_concurrent == 0 {
            return Err(SpawnLimitError::Zero);
        }
        if max_concurrent > Semaphore::MAX_PERMITS {
            return Err(SpawnLimitError::TooMany);
        }
        Ok(Self {
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
        })
    }

    /// Waits for a free permit, then spawns `future` as an owned task.
    ///
    /// The waiting caller holds no permit; cancelling this future before
    /// it spawns drops `future` without running it.
    ///
    /// # Panics
    /// Requires an active Tokio runtime once a permit is acquired.
    pub async fn spawn<T: Send + 'static>(
        &self,
        future: impl Future<Output = T> + Send + 'static,
    ) -> OwnedTask<T> {
        let permit = Arc::clone(&self.semaphore).acquire_owned().await.ok();
        OwnedTask::spawn(async move {
            let _permit = permit;
            future.await
        })
    }

    /// Spawns `future` only if a permit is immediately available.
    ///
    /// Returns `None` at the concurrency cap, dropping `future` without
    /// running it.
    ///
    /// # Panics
    /// Requires an active Tokio runtime when a permit is available.
    pub fn try_spawn<T: Send + 'static>(
        &self,
        future: impl Future<Output = T> + Send + 'static,
    ) -> Option<OwnedTask<T>> {
        let permit = Arc::clone(&self.semaphore).try_acquire_owned().ok()?;
        Some(OwnedTask::spawn(async move {
            let _permit = permit;
            future.await
        }))
    }

    /// Returns how many permits can be acquired without waiting.
    #[must_use]
    pub fn available_permits(&self) -> usize {
        self.semaphore.available_permits()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[test]
    fn accepts_tokios_maximum_and_rejects_unrepresentable_limits() {
        assert!(BoundedSpawnGate::new(Semaphore::MAX_PERMITS).is_ok());
        assert!(matches!(
            BoundedSpawnGate::new(usize::MAX),
            Err(SpawnLimitError::TooMany)
        ));
    }

    #[test]
    fn rejects_zero_permits() {
        assert!(matches!(
            BoundedSpawnGate::new(0),
            Err(SpawnLimitError::Zero)
        ));
        let gate = BoundedSpawnGate::new(2).expect("positive limit");
        assert_eq!(gate.available_permits(), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn spawn_runs_the_task_and_returns_its_value() {
        let gate = BoundedSpawnGate::new(1).expect("positive limit");
        let mut task = gate.spawn(std::future::ready(42)).await;
        assert_eq!(
            task.join()
                .await
                .expect("task can be joined")
                .expect("task completes"),
            42
        );
        assert_eq!(gate.available_permits(), 1);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn spawn_at_the_cap_waits_until_a_task_completes() {
        let gate = BoundedSpawnGate::new(2).expect("positive limit");
        let (first_release, first_gate) = oneshot::channel::<()>();
        let (_second_release, second_gate) = oneshot::channel::<()>();
        let mut first = gate
            .spawn(async move {
                let _ignored = first_gate.await;
                1
            })
            .await;
        let mut second = gate
            .spawn(async move {
                let _ignored = second_gate.await;
                2
            })
            .await;
        assert_eq!(gate.available_permits(), 0);
        let mut third_spawn = std::pin::pin!(gate.spawn(std::future::ready(3)));
        assert!(
            std::future::poll_fn(|context| std::task::Poll::Ready(
                third_spawn.as_mut().poll(context).is_pending()
            ))
            .await
        );
        first_release.send(()).expect("first task is gated");
        assert_eq!(
            first
                .join()
                .await
                .expect("task can be joined")
                .expect("task completes"),
            1
        );
        let mut third = third_spawn.await;
        assert_eq!(
            third
                .join()
                .await
                .expect("task can be joined")
                .expect("task completes"),
            3
        );
        assert!(matches!(second.abort_and_join().await, Some(Err(error)) if error.is_cancelled()));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn try_spawn_returns_none_at_the_cap_and_some_after_a_join() {
        let gate = BoundedSpawnGate::new(1).expect("positive limit");
        let (release, held) = oneshot::channel::<()>();
        let mut first = gate
            .try_spawn(async move {
                let _ignored = held.await;
                10
            })
            .expect("first permit is available");
        assert_eq!(gate.available_permits(), 0);
        assert!(gate.try_spawn(std::future::ready(20)).is_none());
        release.send(()).expect("first task is gated");
        assert_eq!(
            first
                .join()
                .await
                .expect("task can be joined")
                .expect("task completes"),
            10
        );
        assert_eq!(gate.available_permits(), 1);
        let mut second = gate
            .try_spawn(std::future::ready(20))
            .expect("permit freed by the join");
        assert_eq!(
            second
                .join()
                .await
                .expect("task can be joined")
                .expect("task completes"),
            20
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn permit_is_freed_after_an_abort_is_joined() {
        let gate = BoundedSpawnGate::new(1).expect("positive limit");
        let mut task = gate.spawn(std::future::pending::<()>()).await;
        assert_eq!(gate.available_permits(), 0);
        assert!(matches!(task.abort_and_join().await, Some(Err(error)) if error.is_cancelled()));
        assert_eq!(gate.available_permits(), 1);
        let mut next = gate
            .try_spawn(std::future::ready("after"))
            .expect("aborted task freed its permit");
        assert_eq!(
            next.join()
                .await
                .expect("task can be joined")
                .expect("task completes"),
            "after"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn clones_share_the_same_permits() {
        let gate = BoundedSpawnGate::new(1).expect("positive limit");
        let clone = gate.clone();
        let (release, held) = oneshot::channel::<()>();
        let mut task = gate
            .try_spawn(async move {
                let _ignored = held.await;
            })
            .expect("first permit is available");
        assert_eq!(clone.available_permits(), 0);
        assert!(clone.try_spawn(std::future::ready(())).is_none());
        release.send(()).expect("task is gated");
        assert!(matches!(task.join().await, Some(Ok(()))));
        assert_eq!(clone.available_permits(), 1);
    }
}
