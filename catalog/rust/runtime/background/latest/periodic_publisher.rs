//! Publish a sampled latest value on each caller-driven interval tick.

use std::future::Future;

use crate::revision_watcher::RevisionPublisher;
use crate::shutdown_signal::ShutdownListener;

/// Publishes `sample()` on every completed interval until shutdown.
///
/// Each loop turn asks `make_interval` for one fresh future and races it
/// against the shutdown listener with shutdown biased first, so a tick
/// that is ready at the same moment as a shutdown request publishes
/// nothing. Both drain and abort end the loop, as does dropping every
/// [`ShutdownTrigger`](crate::shutdown_signal::ShutdownTrigger). The
/// first publish happens on the first completed interval, never
/// immediately at startup. Returns how many values were published;
/// watchers retain the last published value after the loop ends.
pub async fn periodic_publisher<T, D, F>(
    publisher: RevisionPublisher<T>,
    mut shutdown: ShutdownListener,
    mut make_interval: F,
    mut sample: impl FnMut() -> T,
) -> u64
where
    F: FnMut() -> D,
    D: Future<Output = ()>,
{
    let mut count: u64 = 0;
    loop {
        let interval = make_interval();
        tokio::pin!(interval);
        tokio::select! {
            biased;
            _shutdown_mode = shutdown.wait_for_shutdown() => break,
            () = &mut interval => {
                publisher.publish(sample());
                count = count.saturating_add(1);
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::revision_watcher::revision_watcher;
    use crate::shutdown_signal::shutdown_signal;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll};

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
    fn intervals(ready_ticks: usize) -> (Arc<AtomicUsize>, impl FnMut() -> Interval) {
        let counter = Arc::new(AtomicUsize::new(0));
        let shared = Arc::clone(&counter);
        let factory = move || {
            let index = shared.fetch_add(1, Ordering::SeqCst);
            Interval {
                ready: index < ready_ticks,
            }
        };
        (counter, factory)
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
    async fn publishes_once_per_interval_until_shutdown() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let (_made, make_interval) = intervals(2);
        let mut next = 0_i32;
        let task = tokio::spawn(periodic_publisher(
            publisher,
            listener,
            make_interval,
            move || {
                next = next.saturating_add(1);
                next
            },
        ));
        wait_for_revision(&watcher, 2).await;
        assert_eq!(watcher.current(), (2, 2));
        trigger.drain();
        assert_eq!(task.await.expect("publisher task"), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn first_publish_waits_for_the_first_interval() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let (_made, make_interval) = intervals(0);
        let task = tokio::spawn(periodic_publisher(publisher, listener, make_interval, || 7));
        tokio::task::yield_now().await;
        assert_eq!(watcher.revision(), 0);
        assert_eq!(watcher.current(), (0, 0));
        trigger.drain();
        assert_eq!(task.await.expect("publisher task"), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn shutdown_wins_over_a_ready_interval() {
        let (trigger, listener) = shutdown_signal();
        trigger.drain();
        let (publisher, watcher) = revision_watcher(0_i32);
        let (_made, make_interval) = intervals(usize::MAX);
        let count = periodic_publisher(publisher, listener, make_interval, || 1).await;
        assert_eq!(count, 0);
        assert_eq!(watcher.revision(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn abort_ends_the_loop_like_drain() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let (_made, make_interval) = intervals(3);
        let task = tokio::spawn(periodic_publisher(publisher, listener, make_interval, || 5));
        wait_for_revision(&watcher, 3).await;
        trigger.abort();
        assert_eq!(task.await.expect("publisher task"), 3);
        assert_eq!(watcher.current(), (3, 5));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_the_trigger_ends_the_loop() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let (_made, make_interval) = intervals(1);
        let task = tokio::spawn(periodic_publisher(publisher, listener, make_interval, || 9));
        wait_for_revision(&watcher, 1).await;
        drop(trigger);
        assert_eq!(task.await.expect("publisher task"), 1);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn samples_are_taken_in_publish_order() {
        let (trigger, listener) = shutdown_signal();
        let (publisher, watcher) = revision_watcher(0_i32);
        let (_made, make_interval) = intervals(3);
        let mut next = 10_i32;
        let task = tokio::spawn(periodic_publisher(
            publisher,
            listener,
            make_interval,
            move || {
                next = next.saturating_add(10);
                next
            },
        ));
        wait_for_revision(&watcher, 3).await;
        // Latest-wins channel retains the third sample.
        assert_eq!(watcher.current(), (3, 40));
        trigger.drain();
        assert_eq!(task.await.expect("publisher task"), 3);
    }
}
