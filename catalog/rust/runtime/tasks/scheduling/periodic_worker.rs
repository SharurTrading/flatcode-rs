//! Run serial periodic work without bursts of catch-up ticks.

use std::future::Future;
use tokio::time::{Interval, MissedTickBehavior};

use crate::shutdown_signal::{ShutdownListener, ShutdownMode};

/// Runs a serial operation at interval ticks until shutdown or operation failure.
///
/// Configures missed ticks to skip rather than burst. The supplied interval's
/// first tick dictates the initial execution. A drain request finishes the
/// current operation and stops at the next loop. An abort request cancels the
/// operation immediately. Operations must tolerate cancellation.
///
/// # Errors
/// Returns any operation error without starting another tick.
pub async fn periodic_worker<E, F>(
    mut interval: Interval,
    mut shutdown: ShutdownListener,
    mut operation: impl FnMut() -> F,
) -> Result<ShutdownMode, E>
where
    F: Future<Output = Result<(), E>>,
{
    interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            biased;
            mode = shutdown.wait_for_shutdown() => return Ok(mode),
            _ = interval.tick() => {}
        }
        tokio::select! {
            biased;
            () = shutdown.wait_for_abort() => return Ok(ShutdownMode::Abort),
            result = operation() => result?,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shutdown_signal::shutdown_signal;
    use std::{future::ready, time::Duration};

    #[tokio::test(flavor = "current_thread")]
    async fn drain_stops_periodic_worker_after_completed_operation() {
        let (trigger, shutdown) = shutdown_signal();
        let interval = tokio::time::interval(Duration::from_secs(60));
        let result = periodic_worker(interval, shutdown, || {
            trigger.drain();
            ready(Ok::<_, ()>(()))
        })
        .await;
        assert_eq!(result, Ok(ShutdownMode::Drain));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn abort_stops_pending_operation() {
        let (trigger, shutdown) = shutdown_signal();
        let interval = tokio::time::interval(Duration::from_secs(60));
        let result = periodic_worker(interval, shutdown, || {
            trigger.abort();
            std::future::pending::<Result<(), ()>>()
        })
        .await;
        assert_eq!(result, Ok(ShutdownMode::Abort));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn operation_failure_is_returned() {
        let (_trigger, shutdown) = shutdown_signal();
        let interval = tokio::time::interval(Duration::from_secs(60));
        assert_eq!(
            periodic_worker(interval, shutdown, || ready(Err("failed"))).await,
            Err("failed")
        );
    }
}
