//! Refresh a latest-value cache by reloading it on an interval.
//!
//! Successful loads publish a new revision; failed loads keep the
//! previous value and are counted, so a broken source degrades to stale
//! data instead of an empty cache.

use std::future::Future;

use crate::revision_watcher::RevisionPublisher;
use crate::shutdown_signal::{ShutdownListener, ShutdownMode};

/// How one refresher run ended up: publishes and failed loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RefreshStats {
    /// Loads that succeeded and were published as new revisions.
    pub loads: u64,
    /// Loads that failed; the previously published value was kept.
    pub failures: u64,
}

/// Reloads a cache value immediately and then on every interval tick.
///
/// Unlike a periodic publisher, the first load runs at once, before the
/// first interval, so watchers see a fresh value as soon as the source
/// answers. Each later load waits for one fresh `make_interval` future,
/// raced against the shutdown listener with shutdown biased first: a
/// tick ready at the same moment as a shutdown request loads nothing.
///
/// Shutdown is only raced around the interval wait, never around a load:
/// a load already in flight when shutdown is requested runs to
/// completion and still publishes on success, then the loop exits.
/// Shutdown that was already requested before the call loads nothing.
/// Both drain and abort end the loop, as does dropping every
/// [`ShutdownTrigger`](crate::shutdown_signal::ShutdownTrigger).
/// Counters saturate at `u64::MAX`.
pub async fn async_cache_refresher<T, E, L, LF, I, IF>(
    publisher: RevisionPublisher<T>,
    mut shutdown: ShutdownListener,
    mut make_interval: IF,
    mut load: LF,
) -> RefreshStats
where
    LF: FnMut() -> L,
    L: Future<Output = Result<T, E>>,
    IF: FnMut() -> I,
    I: Future<Output = ()>,
{
    let mut stats = RefreshStats::default();
    loop {
        if shutdown.mode() != ShutdownMode::Running {
            break;
        }
        match load().await {
            Ok(value) => {
                publisher.publish(value);
                stats.loads = stats.loads.saturating_add(1);
            }
            Err(_error) => {
                stats.failures = stats.failures.saturating_add(1);
            }
        }
        let interval = make_interval();
        tokio::pin!(interval);
        tokio::select! {
            biased;
            _shutdown_mode = shutdown.wait_for_shutdown() => break,
            () = &mut interval => {}
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::revision_watcher::revision_watcher;
    use crate::shutdown_signal::shutdown_signal;
    use std::collections::VecDeque;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll};
    use tokio::sync::oneshot;

    /// Interval future that is ready immediately or pends forever.
    struct Interval {
        ready: bool,
    }

    impl Future for Interval {
        type Output = ();

        fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<()> {
            if self.ready {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }
    }

    /// Builds an interval factory ready for its first `ready_ticks` calls.
    fn intervals(ready_ticks: usize) -> impl FnMut() -> Interval {
        let counter = Arc::new(AtomicUsize::new(0));
        move || {
            let index = counter.fetch_add(1, Ordering::SeqCst);
            Interval {
                ready: index < ready_ticks,
            }
        }
    }

    /// Builds a loader replaying scripted results, then failing.
    fn scripted_load(
        results: Vec<Result<i32, &'static str>>,
    ) -> impl FnMut() -> std::future::Ready<Result<i32, &'static str>> {
        let mut queue = VecDeque::from(results);
        move || std::future::ready(queue.pop_front().unwrap_or(Err("unscripted")))
    }

    async fn wait_for_revision(
        watcher: &crate::revision_watcher::RevisionWatcher<i32>,
        revision: u64,
    ) {
        for _ in 0..1_000 {
            if watcher.revision() >= revision {
                return;
            }
            tokio::task::yield_now().await;
        }
        panic!("revision {revision} was not published");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn first_load_happens_immediately_without_an_interval() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let task = tokio::spawn(async_cache_refresher(
            publisher,
            listener,
            intervals(0),
            scripted_load(vec![Ok(7)]),
        ));
        wait_for_revision(&watcher, 1).await;
        assert_eq!(watcher.current(), (1, 7));
        trigger.drain();
        assert_eq!(
            task.await.expect("refresher task"),
            RefreshStats {
                loads: 1,
                failures: 0
            }
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn reloads_once_per_interval_after_the_immediate_load() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        // Immediate load plus two ready intervals means three loads.
        let task = tokio::spawn(async_cache_refresher(
            publisher,
            listener,
            intervals(2),
            scripted_load(vec![Ok(10), Ok(20), Ok(30)]),
        ));
        wait_for_revision(&watcher, 3).await;
        assert_eq!(watcher.current(), (3, 30));
        trigger.drain();
        assert_eq!(
            task.await.expect("refresher task"),
            RefreshStats {
                loads: 3,
                failures: 0
            }
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn failed_load_keeps_the_previous_value_and_counts_the_failure() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let task = tokio::spawn(async_cache_refresher(
            publisher,
            listener,
            intervals(2),
            scripted_load(vec![Ok(10), Err("source down"), Ok(30)]),
        ));
        wait_for_revision(&watcher, 2).await;
        // Only the two successes publish, so the failure left revision 1
        // in place until the third load replaced it.
        assert_eq!(watcher.current(), (2, 30));
        trigger.drain();
        assert_eq!(
            task.await.expect("refresher task"),
            RefreshStats {
                loads: 2,
                failures: 1
            }
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn repeated_failures_leave_the_initial_value_untouched() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(5_i32);
        let task = tokio::spawn(async_cache_refresher(
            publisher,
            listener,
            intervals(1),
            scripted_load(vec![Err("down"), Err("still down")]),
        ));
        tokio::task::yield_now().await;
        assert_eq!(watcher.current(), (0, 5));
        trigger.abort();
        assert_eq!(
            task.await.expect("refresher task"),
            RefreshStats {
                loads: 0,
                failures: 2
            }
        );
        assert_eq!(watcher.current(), (0, 5));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn shutdown_requested_before_the_call_loads_nothing() {
        let (trigger, listener) = shutdown_signal();
        trigger.drain();
        let (publisher, watcher) = revision_watcher(0_i32);
        let stats = async_cache_refresher(
            publisher,
            listener,
            intervals(usize::MAX),
            scripted_load(vec![Ok(1)]),
        )
        .await;
        assert_eq!(stats, RefreshStats::default());
        assert_eq!(watcher.revision(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn load_in_flight_completes_and_publishes_after_shutdown_is_requested() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let (release, gate) = oneshot::channel::<i32>();
        let mut gate = Some(gate);
        let task = tokio::spawn(async_cache_refresher(
            publisher,
            listener,
            intervals(0),
            move || {
                let pending = gate.take();
                async move {
                    match pending {
                        Some(receiver) => receiver.await.map_err(|_closed| "released dropped"),
                        None => Err("unscripted"),
                    }
                }
            },
        ));
        tokio::task::yield_now().await;
        trigger.drain();
        release.send(7).expect("load is waiting on the gate");
        assert_eq!(
            task.await.expect("refresher task"),
            RefreshStats {
                loads: 1,
                failures: 0
            }
        );
        assert_eq!(watcher.current(), (1, 7));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_the_trigger_ends_the_loop() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let task = tokio::spawn(async_cache_refresher(
            publisher,
            listener,
            intervals(0),
            scripted_load(vec![Ok(3)]),
        ));
        wait_for_revision(&watcher, 1).await;
        drop(trigger);
        assert_eq!(
            task.await.expect("refresher task"),
            RefreshStats {
                loads: 1,
                failures: 0
            }
        );
    }
}
