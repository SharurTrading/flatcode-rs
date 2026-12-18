//! A spawned task that cannot silently detach from its owner.

use std::future::Future;

use tokio::task::{JoinError, JoinHandle};

/// An abort-on-drop owner for a Tokio task.
#[derive(Debug)]
pub struct OwnedTask<T> {
    task: Option<JoinHandle<T>>,
}

impl<T: Send + 'static> OwnedTask<T> {
    /// Spawns a task that will be aborted when its owner is dropped.
    ///
    /// # Panics
    /// Requires an active Tokio runtime.
    pub fn spawn(future: impl Future<Output = T> + Send + 'static) -> Self {
        Self {
            task: Some(tokio::spawn(future)),
        }
    }

    /// Waits for the task and consumes its result only once.
    ///
    /// Cancelling this wait leaves the handle available for another wait.
    /// Returns `None` after the task has already been joined.
    pub async fn join(&mut self) -> Option<Result<T, JoinError>> {
        let result = self.task.as_mut()?.await;
        self.task = None;
        Some(result)
    }

    /// Requests cancellation without detaching or consuming the join handle.
    pub fn abort(&self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }

    /// Requests cancellation and waits for the observed final task result.
    ///
    /// An already completed task may have succeeded before abort took effect.
    pub async fn abort_and_join(&mut self) -> Option<Result<T, JoinError>> {
        self.abort();
        self.join().await
    }
}

impl<T> Drop for OwnedTask<T> {
    fn drop(&mut self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[tokio::test(flavor = "current_thread")]
    async fn contract() {
        let (release, ready) = oneshot::channel();
        let mut task = OwnedTask::spawn(ready);
        {
            let mut wait = std::pin::pin!(task.join());
            assert!(
                std::future::poll_fn(|cx| std::task::Poll::Ready(
                    wait.as_mut().poll(cx).is_pending()
                ))
                .await
            );
        }
        release.send(9).unwrap();
        assert_eq!(task.join().await.unwrap().unwrap().unwrap(), 9);
        assert!(task.join().await.is_none());

        let mut task = OwnedTask::spawn(std::future::pending::<()>());
        assert!(
            task.abort_and_join()
                .await
                .unwrap()
                .unwrap_err()
                .is_cancelled()
        );
        let (sender, receiver) = oneshot::channel::<()>();
        let task = OwnedTask::spawn(async move {
            let _sender = sender;
            std::future::pending::<()>().await;
        });
        drop(task);
        assert!(receiver.await.is_err());
    }
}
