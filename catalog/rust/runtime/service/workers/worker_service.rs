//! Supervised bounded request processing with graceful and immediate shutdown.

use std::{future::Future, num::NonZeroUsize, sync::Arc};

use tokio::{
    sync::mpsc,
    task::{JoinError, JoinSet},
};

use crate::{
    request_reply::Request,
    serve_request::{Delivery, serve_request},
    shutdown_signal::{ShutdownListener, ShutdownMode},
};

/// The condition under which the service stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceExit {
    /// Input closed and every accepted operation finished.
    Drained,
    /// Immediate shutdown cancelled or discarded accepted work.
    Aborted,
}

/// Runs a bounded number of operations from a bounded input mailbox.
///
/// A drain request closes admission but finishes buffered and active requests
/// (including sends with outstanding permits). Abort closes admission, drops
/// queued requests and aborts and joins active tasks. Requests keep running
/// if their response recipient leaves. The handler constructs cancellation-safe
/// asynchronous work, including any external effects. Dropping the service
/// future aborts the task group without joining it.
///
/// # Errors
/// Returns the first observed task failure and aborts and joins other workers.
///
/// # Panics
/// Spawning workers requires an active Tokio runtime.
pub async fn worker_service<T, R, H, F>(
    mut requests: mpsc::Receiver<Request<T, R>>,
    mut shutdown: ShutdownListener,
    parallelism: NonZeroUsize,
    handler: H,
) -> Result<ServiceExit, JoinError>
where
    T: Send + 'static,
    R: Send + 'static,
    H: Fn(T) -> F + Send + Sync + 'static,
    F: Future<Output = R> + Send + 'static,
{
    let mut group = JoinSet::new();
    let handler = Arc::new(handler);
    let mut draining = false;
    let mut exhausted = false;

    loop {
        if exhausted && group.is_empty() {
            return Ok(ServiceExit::Drained);
        }
        tokio::select! {
            biased;
            mode = async {
                if draining {
                    shutdown.wait_for_abort().await;
                    ShutdownMode::Abort
                } else {
                    shutdown.wait_for_shutdown().await
                }
            } => {
                if mode == ShutdownMode::Abort {
                    drop(requests);
                    return abort_workers(&mut group).await;
                }
                requests.close();
                draining = true;
            }
            joined = group.join_next(), if !group.is_empty() => {
                if let Some(Err(error)) = joined {
                    drop(requests);
                    group.shutdown().await;
                    return Err(error);
                }
            }
            request = requests.recv(), if !exhausted && group.len() < parallelism.get() => {
                match request {
                    Some(request) => {
                        let handler = Arc::clone(&handler);
                        group.spawn(async move { serve_request(request, |input| handler(input)).await });
                    }
                    None => exhausted = true,
                }
            }
        }
    }
}

// JoinSet::shutdown discards panics, including failures already racing with abort.
async fn abort_workers(group: &mut JoinSet<Delivery>) -> Result<ServiceExit, JoinError> {
    group.abort_all();
    let mut outcome = Ok(ServiceExit::Aborted);
    while let Some(joined) = group.join_next().await {
        if let Err(error) = joined
            && !error.is_cancelled()
            && outcome.is_ok()
        {
            outcome = Err(error);
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mailbox_capacity::MailboxCapacity,
        request_client::{Rejected, request_channel},
        shutdown_signal::shutdown_signal,
    };
    use tokio::sync::Semaphore;

    #[tokio::test(flavor = "current_thread")]
    async fn contract() {
        let (client, requests) = request_channel(MailboxCapacity::new(2).unwrap());
        let (trigger, shutdown) = shutdown_signal();
        let gate = Arc::new(Semaphore::new(0));
        let (started, mut starts) = mpsc::channel(3);
        let worker = tokio::spawn(worker_service(
            requests,
            shutdown,
            NonZeroUsize::new(1).unwrap(),
            {
                let gate = Arc::clone(&gate);
                move |n| {
                    let gate = Arc::clone(&gate);
                    let started = started.clone();
                    async move {
                        started.send(n).await.unwrap();
                        let permit = gate.acquire().await.unwrap();
                        permit.forget();
                        n
                    }
                }
            },
        ));
        let first = client.try_submit(1).unwrap();
        assert_eq!(starts.recv().await, Some(1));
        let second = client.try_submit(2).unwrap();
        let third = client.try_submit(3).unwrap();
        assert!(matches!(client.try_submit(4), Err(Rejected::Full(4))));
        assert!(matches!(
            starts.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
        trigger.drain();
        gate.add_permits(3);
        assert_eq!(first.await.unwrap(), 1);
        assert_eq!(second.await.unwrap(), 2);
        assert_eq!(third.await.unwrap(), 3);
        assert_eq!(worker.await.unwrap().unwrap(), ServiceExit::Drained);
        assert!(matches!(client.try_submit(4), Err(Rejected::Closed(4))));

        let (client, requests) = request_channel(MailboxCapacity::new(1).unwrap());
        let (trigger, shutdown) = shutdown_signal();
        let (started, mut starts) = mpsc::channel(1);
        let worker = tokio::spawn(worker_service(
            requests,
            shutdown,
            NonZeroUsize::new(1).unwrap(),
            move |()| {
                let started = started.clone();
                async move {
                    started.send(()).await.unwrap();
                    std::future::pending::<()>().await;
                }
            },
        ));
        let active = client.try_submit(()).unwrap();
        starts.recv().await.unwrap();
        let queued = client.try_submit(()).unwrap();
        trigger.abort();
        assert_eq!(worker.await.unwrap().unwrap(), ServiceExit::Aborted);
        assert!(active.await.is_err());
        assert!(queued.await.is_err());

        let (client, requests) = request_channel(MailboxCapacity::new(1).unwrap());
        let (_trigger, shutdown) = shutdown_signal();
        let response = client.try_submit(()).unwrap();
        let result = worker_service(
            requests,
            shutdown,
            NonZeroUsize::new(1).unwrap(),
            |()| async {
                panic!("worker failure simulated");
            },
        )
        .await;
        assert!(result.unwrap_err().is_panic());
        assert!(response.await.is_err());

        let (client, requests) = request_channel(MailboxCapacity::new(1).unwrap());
        let (trigger, shutdown) = shutdown_signal();
        let response = client.try_submit(()).unwrap();
        let result = worker_service(requests, shutdown, NonZeroUsize::MIN, move |()| {
            let trigger = trigger.clone();
            async move {
                trigger.abort();
                panic!("worker failed during abort");
            }
        })
        .await;
        assert!(result.unwrap_err().is_panic());
        assert!(response.await.is_err());
    }
}
