//! Deduplicate concurrent identical-key operations behind one leader future.

use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::watch;

/// Shared registry of in-flight leader operations, keyed by caller key.
struct Inner<K, V> {
    entries: HashMap<K, (u64, watch::Sender<Option<V>>)>,
    next_generation: u64,
}

fn lock_inner<K, V>(inner: &Mutex<Inner<K, V>>) -> MutexGuard<'_, Inner<K, V>> {
    match inner.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn publish<V>(sender: &watch::Sender<Option<V>>, value: V) {
    // A follower can still subscribe until the leader removes the entry.
    sender.send_replace(Some(value));
}

/// Removes one leader entry when the leader future leaves `call`,
/// including while unwinding from a panic.
struct EntryGuard<K: Eq + Hash, V> {
    inner: Arc<Mutex<Inner<K, V>>>,
    key: K,
    generation: u64,
}

impl<K: Eq + Hash, V> Drop for EntryGuard<K, V> {
    fn drop(&mut self) {
        let mut inner = lock_inner(&self.inner);
        if inner
            .entries
            .get(&self.key)
            .is_some_and(|(generation, _sender)| *generation == self.generation)
        {
            inner.entries.remove(&self.key);
        }
    }
}

/// Runs at most one operation per key at a time and shares its value.
///
/// Concurrent `call`s with the same key join the in-flight leader:
/// only the leader's `make` closure runs, and every follower receives
/// a clone of the leader's value. Different keys run independently,
/// and a call made after the leader finished starts a fresh operation.
/// Cloning a `SingleFlight` shares the same in-flight registry. The
/// same key must always mean the same operation, because followers
/// silently receive the leader's result instead of running their own.
#[derive(Clone)]
pub struct SingleFlight<K, V> {
    inner: Arc<Mutex<Inner<K, V>>>,
}

impl<K: Eq + Hash + Clone, V: Clone> SingleFlight<K, V> {
    /// Creates a registry with no operations in flight.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                entries: HashMap::new(),
                next_generation: 0,
            })),
        }
    }

    /// Runs `make` as the leader for `key`, or awaits the current leader.
    ///
    /// The leader returns `Some(value)` and every follower that joined
    /// in time returns `Some(clone)`. A follower returns `None` when
    /// the leader vanished without publishing, for example because its
    /// future panicked or was cancelled; the caller may simply call
    /// again to become or join the next leader.
    pub async fn call<Fut: Future<Output = V>>(
        &self,
        key: K,
        make: impl FnOnce() -> Fut,
    ) -> Option<V> {
        enum Join<V> {
            Follow(watch::Receiver<Option<V>>),
            Lead(watch::Sender<Option<V>>, u64),
        }

        let joined = {
            let mut inner = lock_inner(&self.inner);
            if let Some((_generation, sender)) = inner.entries.get(&key) {
                Join::Follow(sender.subscribe())
            } else {
                let generation = inner.next_generation;
                inner.next_generation = generation.saturating_add(1);
                let (sender, _receiver) = watch::channel(None);
                inner
                    .entries
                    .insert(key.clone(), (generation, sender.clone()));
                Join::Lead(sender, generation)
            }
        };

        match joined {
            Join::Follow(mut receiver) => loop {
                if let Some(value) = &*receiver.borrow() {
                    return Some(value.clone());
                }
                if receiver.changed().await.is_err() {
                    return receiver.borrow().clone();
                }
            },
            Join::Lead(sender, generation) => {
                let _guard = EntryGuard {
                    inner: Arc::clone(&self.inner),
                    key,
                    generation,
                };
                let value = make().await;
                publish(&sender, value.clone());
                Some(value)
            }
        }
    }

    /// Returns how many keys currently have a leader in flight.
    #[must_use]
    pub fn in_flight(&self) -> usize {
        lock_inner(&self.inner).entries.len()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> Default for SingleFlight<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::ready;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::sync::Notify;

    #[test]
    fn follower_subscribing_after_publication_still_receives_the_result() {
        let (sender, receiver) = watch::channel(None);
        drop(receiver);
        publish(&sender, 42);
        let late_follower = sender.subscribe();
        assert_eq!(*late_follower.borrow(), Some(42));
    }

    async fn wait_until(counter: &AtomicUsize, expected: usize) {
        for _ in 0..1_000 {
            if counter.load(Ordering::SeqCst) >= expected {
                return;
            }
            tokio::task::yield_now().await;
        }
        panic!("counter did not reach {expected}");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn concurrent_same_key_calls_run_the_operation_once() {
        let flight = SingleFlight::<&str, u32>::new();
        let runs = Arc::new(AtomicUsize::new(0));
        let gate = Arc::new(Notify::new());

        let leader_flight = flight.clone();
        let leader_runs = Arc::clone(&runs);
        let leader_gate = Arc::clone(&gate);
        let leader = tokio::spawn(async move {
            leader_flight
                .call("key", move || async move {
                    leader_runs.fetch_add(1, Ordering::SeqCst);
                    leader_gate.notified().await;
                    42
                })
                .await
        });
        wait_until(&runs, 1).await;

        let follower_flight = flight.clone();
        let follower_runs = Arc::clone(&runs);
        let follower = tokio::spawn(async move {
            follower_flight
                .call("key", move || async move {
                    follower_runs.fetch_add(1, Ordering::SeqCst);
                    7
                })
                .await
        });
        tokio::task::yield_now().await;
        tokio::task::yield_now().await;
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert_eq!(flight.in_flight(), 1);

        gate.notify_waiters();
        assert_eq!(leader.await.expect("leader task"), Some(42));
        assert_eq!(follower.await.expect("follower task"), Some(42));
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert_eq!(flight.in_flight(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn different_keys_run_independently() {
        let flight = SingleFlight::<&str, u32>::new();
        assert_eq!(flight.call("a", || ready(1)).await, Some(1));
        assert_eq!(flight.call("b", || ready(2)).await, Some(2));
        assert_eq!(flight.in_flight(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn sequential_calls_rerun_the_operation() {
        let flight = SingleFlight::<&str, usize>::new();
        let runs = Arc::new(AtomicUsize::new(0));
        for expected in 1..=3_usize {
            let counter = Arc::clone(&runs);
            let value = flight
                .call("key", move || async move {
                    counter.fetch_add(1, Ordering::SeqCst).saturating_add(1)
                })
                .await;
            assert_eq!(value, Some(expected));
        }
        assert_eq!(runs.load(Ordering::SeqCst), 3);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn clones_share_the_same_registry() {
        let flight = SingleFlight::<&str, u32>::new();
        let cloned = flight.clone();
        assert_eq!(cloned.call("key", || ready(5)).await, Some(5));
        assert_eq!(flight.in_flight(), 0);
        assert_eq!(cloned.in_flight(), 0);
        let by_default = SingleFlight::<&str, u32>::default();
        assert_eq!(by_default.in_flight(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn follower_gets_none_when_the_leader_is_aborted() {
        let flight = SingleFlight::<&str, u32>::new();
        let runs = Arc::new(AtomicUsize::new(0));
        let gate = Arc::new(Notify::new());

        let leader_flight = flight.clone();
        let leader_runs = Arc::clone(&runs);
        let leader_gate = Arc::clone(&gate);
        let leader = tokio::spawn(async move {
            leader_flight
                .call("key", move || async move {
                    leader_runs.fetch_add(1, Ordering::SeqCst);
                    leader_gate.notified().await;
                    42
                })
                .await
        });
        wait_until(&runs, 1).await;

        let follower_flight = flight.clone();
        let follower = tokio::spawn(async move { follower_flight.call("key", || ready(7)).await });
        tokio::task::yield_now().await;
        tokio::task::yield_now().await;

        leader.abort();
        assert!(leader.await.is_err());
        assert_eq!(follower.await.expect("follower task"), None);
        // The vanished leader left no entry behind, so a retry runs fresh.
        assert_eq!(flight.in_flight(), 0);
        assert_eq!(flight.call("key", || ready(3)).await, Some(3));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn value_is_cloned_per_caller_not_shared_by_reference() {
        let flight = SingleFlight::<&str, String>::new();
        let leader = flight
            .call("key", || ready(String::from("shared")))
            .await
            .expect("leader value");
        assert_eq!(leader, "shared");
        // A later call is a new operation and produces its own value.
        let next = flight
            .call("key", || ready(String::from("fresh")))
            .await
            .expect("next value");
        assert_eq!(next, "fresh");
    }
}
