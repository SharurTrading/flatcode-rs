//! Admission control for blocking work that retains its slot until execution ends.

use std::{fmt, sync::Arc};

use tokio::{
    sync::Semaphore,
    task::{JoinError, spawn_blocking},
};

use crate::mailbox_capacity::MailboxCapacity;

/// Errors returned by the blocking pool.
#[derive(Debug)]
pub enum BlockingError {
    /// The pool is closed to new operations.
    Closed,
    /// A blocking task failed to join.
    Join(JoinError),
}

impl fmt::Display for BlockingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => f.write_str("blocking pool closed"),
            Self::Join(error) => write!(f, "blocking task failed: {error}"),
        }
    }
}

impl std::error::Error for BlockingError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Closed => None,
            Self::Join(error) => Some(error),
        }
    }
}

/// Cloneable limiter for synchronous work executed on Tokio's blocking pool.
///
/// A cancelled waiter does not free an admitted slot while its closure is
/// queued or running. The closure must finish to release its slot.
#[derive(Debug, Clone)]
pub struct BlockingPool {
    slots: Arc<Semaphore>,
}

impl BlockingPool {
    /// Creates a pool admitting the given maximum number of blocking tasks.
    #[must_use]
    pub fn new(capacity: MailboxCapacity) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(capacity.get())),
        }
    }

    /// Stops accepting new operations and wakes pending admissions.
    pub fn close(&self) {
        self.slots.close();
    }

    /// Runs one blocking operation after acquiring a slot.
    ///
    /// # Errors
    /// Returns an error if admission closed or the worker failed.
    ///
    /// # Panics
    /// Requires an active Tokio runtime.
    pub async fn run<T: Send + 'static>(
        &self,
        operation: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, BlockingError> {
        let permit = Arc::clone(&self.slots)
            .acquire_owned()
            .await
            .map_err(|_| BlockingError::Closed)?;
        spawn_blocking(move || {
            let _permit = permit;
            operation()
        })
        .await
        .map_err(BlockingError::Join)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[tokio::test(flavor = "current_thread")]
    async fn contract() {
        let pool = BlockingPool::new(MailboxCapacity::new(1).unwrap());
        assert_eq!(pool.run(|| 7).await.unwrap(), 7);
        let (start, started) = oneshot::channel();
        let (release, gate) = oneshot::channel();
        let task = tokio::spawn({
            let pool = pool.clone();
            async move {
                pool.run(move || {
                    start.send(()).unwrap();
                    gate.blocking_recv().unwrap();
                })
                .await
            }
        });
        started.await.unwrap();
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        let mut waiting = std::pin::pin!(pool.run(|| 9));
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                waiting.as_mut().poll(cx).is_pending()
            ))
            .await
        );
        release.send(()).unwrap();
        assert_eq!(waiting.await.unwrap(), 9);
        pool.close();
        assert!(matches!(pool.run(|| 10).await, Err(BlockingError::Closed)));
    }
}
