//! A latest-value refresh loop that coalesces bursts between refreshes.

use std::future::Future;

use crate::revision_watcher::RevisionWatcher;

/// Refreshes from `watcher` until its publisher is dropped.
///
/// The current revision is refreshed once immediately, so the caller's
/// state matches the watcher before any wait. After that, each refresh
/// waits for a newer revision; revisions published while a refresh is
/// running coalesce, because the wait returns only the latest value.
/// Superseded intermediate values are never passed to `refresh`.
///
/// Returns how many refreshes ran, including the initial one. The count
/// saturates at `u64::MAX`. Dropping the publisher ends the loop after
/// any in-flight refresh finishes; a revision already waiting when the
/// publisher drops is still refreshed.
pub async fn coalescing_refresh_worker<T, F, Fut>(
    mut watcher: RevisionWatcher<T>,
    mut refresh: F,
) -> u64
where
    F: FnMut(u64, T) -> Fut,
    Fut: Future<Output = ()>,
    T: Clone,
{
    let (initial_revision, initial_value) = watcher.current();
    refresh(initial_revision, initial_value).await;
    let mut refreshes: u64 = 1;
    let mut last_seen = initial_revision;
    loop {
        let Some((revision, value)) = watcher.wait_for_revision(last_seen).await else {
            break;
        };
        refresh(revision, value).await;
        last_seen = revision;
        refreshes = refreshes.saturating_add(1);
    }
    refreshes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::revision_watcher::revision_watcher;
    use tokio::sync::{mpsc, oneshot};

    #[tokio::test(flavor = "current_thread")]
    async fn initial_refresh_uses_current_revision_and_value() {
        let (publisher, watcher) = revision_watcher(41);
        drop(publisher);
        let mut seen: Vec<(u64, i32)> = Vec::new();
        let refreshes = coalescing_refresh_worker(watcher, |revision, value| {
            seen.push((revision, value));
            std::future::ready(())
        })
        .await;
        assert_eq!(refreshes, 1);
        assert_eq!(seen, [(0, 41)]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn publishes_before_start_coalesce_into_the_initial_refresh() {
        let (publisher, watcher) = revision_watcher(0);
        publisher.publish(10);
        publisher.publish(20);
        publisher.publish(30);
        drop(publisher);
        let mut seen: Vec<(u64, i32)> = Vec::new();
        let refreshes = coalescing_refresh_worker(watcher, |revision, value| {
            seen.push((revision, value));
            std::future::ready(())
        })
        .await;
        assert_eq!(refreshes, 1);
        assert_eq!(seen, [(3, 30)]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn burst_during_a_refresh_coalesces_to_the_latest_value() {
        let (publisher, watcher) = revision_watcher(0);
        let (record_sender, mut record_receiver) = mpsc::unbounded_channel::<(u64, i32)>();
        let (started_sender, started_receiver) = oneshot::channel::<()>();
        let (release_sender, release_receiver) = oneshot::channel::<()>();
        let mut started_sender = Some(started_sender);
        let mut release_receiver = Some(release_receiver);
        let worker = tokio::spawn(coalescing_refresh_worker(
            watcher,
            move |revision, value| {
                let record_sender = record_sender.clone();
                let started_sender = started_sender.take();
                let release_receiver = release_receiver.take();
                async move {
                    if let Some(sender) = started_sender {
                        let _ignored = sender.send(());
                    }
                    if let Some(receiver) = release_receiver {
                        let _ignored = receiver.await;
                    }
                    let _ignored = record_sender.send((revision, value));
                }
            },
        ));
        started_receiver.await.expect("initial refresh has started");
        publisher.publish(10);
        publisher.publish(20);
        publisher.publish(30);
        release_sender.send(()).expect("refresh is gated");
        assert_eq!(record_receiver.recv().await, Some((0, 0)));
        assert_eq!(record_receiver.recv().await, Some((3, 30)));
        drop(publisher);
        assert_eq!(worker.await.expect("worker finishes"), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn sequential_publishes_between_refreshes_each_refresh_once() {
        let (publisher, watcher) = revision_watcher("initial");
        let (record_sender, mut record_receiver) = mpsc::unbounded_channel::<(u64, &str)>();
        let worker = tokio::spawn(coalescing_refresh_worker(
            watcher,
            move |revision, value| {
                let record_sender = record_sender.clone();
                async move {
                    let _ignored = record_sender.send((revision, value));
                }
            },
        ));
        assert_eq!(record_receiver.recv().await, Some((0, "initial")));
        publisher.publish("second");
        assert_eq!(record_receiver.recv().await, Some((1, "second")));
        publisher.publish("third");
        assert_eq!(record_receiver.recv().await, Some((2, "third")));
        drop(publisher);
        assert_eq!(worker.await.expect("worker finishes"), 3);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_the_publisher_ends_the_loop_after_the_initial_refresh() {
        let (publisher, watcher) = revision_watcher(7);
        let (record_sender, mut record_receiver) = mpsc::unbounded_channel::<(u64, i32)>();
        let worker = tokio::spawn(coalescing_refresh_worker(
            watcher,
            move |revision, value| {
                let record_sender = record_sender.clone();
                async move {
                    let _ignored = record_sender.send((revision, value));
                }
            },
        ));
        assert_eq!(record_receiver.recv().await, Some((0, 7)));
        drop(publisher);
        assert_eq!(worker.await.expect("worker finishes"), 1);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn returned_count_matches_the_number_of_refreshes() {
        let (publisher, watcher) = revision_watcher(0);
        let (record_sender, mut record_receiver) = mpsc::unbounded_channel::<(u64, i32)>();
        let worker = tokio::spawn(coalescing_refresh_worker(
            watcher,
            move |revision, value| {
                let record_sender = record_sender.clone();
                async move {
                    let _ignored = record_sender.send((revision, value));
                }
            },
        ));
        assert_eq!(record_receiver.recv().await, Some((0, 0)));
        publisher.publish(100);
        assert_eq!(record_receiver.recv().await, Some((1, 100)));
        drop(publisher);
        let refreshes = worker.await.expect("worker finishes");
        assert_eq!(refreshes, 2);
        assert_eq!(record_receiver.recv().await, None);
    }
}
