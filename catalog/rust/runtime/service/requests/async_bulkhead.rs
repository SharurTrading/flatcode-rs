//! Per-key async concurrency bulkheads over Tokio semaphores.
//!
//! Each registered key owns an independent permit limit, so one saturated
//! dependency cannot consume the permits of another. Permits are Tokio
//! [`OwnedSemaphorePermit`]s: dropping a permit releases its slot.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Why registering a bulkhead key failed; the key is returned unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterError<K> {
    /// A bulkhead must allow at least one concurrent holder.
    ZeroLimit(K),
    /// The requested limit exceeds Tokio's maximum permit count.
    TooManyPermits(K),
    /// The key already has a bulkhead; its limit is unchanged.
    Duplicate(K),
}

impl<K: fmt::Display> fmt::Display for RegisterError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroLimit(key) => write!(formatter, "bulkhead limit for {key} must be positive"),
            Self::TooManyPermits(key) => write!(
                formatter,
                "bulkhead limit for {key} exceeds Tokio's maximum"
            ),
            Self::Duplicate(key) => write!(formatter, "bulkhead for {key} is already registered"),
        }
    }
}

impl<K: fmt::Display + fmt::Debug> std::error::Error for RegisterError<K> {}

/// Outcome of a non-blocking permit request.
///
/// [`Full`](Self::Full) and [`UnknownKey`](Self::UnknownKey) stay
/// distinguishable so a saturated dependency is never mistaken for a
/// configuration error.
pub enum TryAcquire {
    /// A permit was available and is now held by the caller.
    Acquired(OwnedSemaphorePermit),
    /// The key is registered but every permit is in use.
    Full,
    /// No bulkhead is registered under the key.
    UnknownKey,
}

impl fmt::Debug for TryAcquire {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Acquired(_) => formatter.write_str("Acquired(..)"),
            Self::Full => formatter.write_str("Full"),
            Self::UnknownKey => formatter.write_str("UnknownKey"),
        }
    }
}

/// Registry of independent per-key concurrency limits.
///
/// Clones share one registry. The key map sits behind a standard mutex
/// that is only held for the map operation itself, never across an
/// `await`; waiting happens on the key's semaphore after its `Arc` has
/// been taken out of the map. Semaphores are never closed, so
/// [`acquire`](Self::acquire) can only stop waiting by being cancelled.
#[derive(Clone)]
pub struct AsyncBulkheads<K: Eq + Hash + Clone> {
    semaphores: Arc<Mutex<HashMap<K, Arc<Semaphore>>>>,
}

impl<K: Eq + Hash + Clone> AsyncBulkheads<K> {
    /// Creates an empty registry with no bulkheads.
    #[must_use]
    pub fn new() -> Self {
        Self {
            semaphores: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Registers `key` with room for `limit` concurrent permit holders.
    ///
    /// Registration is permanent: there is no unregister, and permits
    /// already held keep working because they reference the semaphore
    /// directly.
    ///
    /// # Errors
    /// Returns the key under [`RegisterError::ZeroLimit`] for a zero
    /// limit, [`RegisterError::TooManyPermits`] above the semaphore limit,
    /// or [`RegisterError::Duplicate`] when the key is
    /// already registered.
    pub fn register(&self, key: K, limit: usize) -> Result<(), RegisterError<K>> {
        if limit == 0 {
            return Err(RegisterError::ZeroLimit(key));
        }
        if limit > Semaphore::MAX_PERMITS {
            return Err(RegisterError::TooManyPermits(key));
        }
        let mut semaphores = self.lock_map();
        if semaphores.contains_key(&key) {
            return Err(RegisterError::Duplicate(key));
        }
        semaphores.insert(key, Arc::new(Semaphore::new(limit)));
        Ok(())
    }

    /// Waits for a permit under `key`, returning the owned permit.
    ///
    /// Returns `None` without waiting when no bulkhead is registered
    /// under `key`. Dropping the returned [`OwnedSemaphorePermit`]
    /// releases the slot for the next waiter.
    pub async fn acquire(&self, key: &K) -> Option<OwnedSemaphorePermit> {
        let semaphore = self.semaphore(key)?;
        semaphore.acquire_owned().await.ok()
    }

    /// Takes a permit under `key` only if one is immediately available.
    #[must_use]
    pub fn try_acquire(&self, key: &K) -> TryAcquire {
        let Some(semaphore) = self.semaphore(key) else {
            return TryAcquire::UnknownKey;
        };
        semaphore
            .try_acquire_owned()
            .map_or(TryAcquire::Full, TryAcquire::Acquired)
    }

    /// Returns how many permits under `key` are free right now.
    ///
    /// Returns `None` for an unregistered key.
    #[must_use]
    pub fn available(&self, key: &K) -> Option<usize> {
        self.semaphore(key)
            .map(|semaphore| semaphore.available_permits())
    }

    /// Returns whether a bulkhead is registered under `key`.
    #[must_use]
    pub fn is_registered(&self, key: &K) -> bool {
        self.lock_map().contains_key(key)
    }

    /// Returns how many keys are registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock_map().len()
    }

    /// Returns whether no keys are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lock_map().is_empty()
    }

    /// Takes the semaphore for `key` out of the map, if registered.
    fn semaphore(&self, key: &K) -> Option<Arc<Semaphore>> {
        self.lock_map().get(key).map(Arc::clone)
    }

    /// Locks the key map, recovering the guard from a poisoned mutex.
    ///
    /// The map is only touched by short non-panicking operations, so a
    /// poisoned guard still holds a consistent map.
    fn lock_map(&self) -> MutexGuard<'_, HashMap<K, Arc<Semaphore>>> {
        self.semaphores
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl<K: Eq + Hash + Clone> Default for AsyncBulkheads<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> fmt::Debug for AsyncBulkheads<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AsyncBulkheads")
            .field("registered", &self.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_permit_count_returns_the_key_without_registration() {
        let groups = AsyncBulkheads::new();
        assert_eq!(
            groups.register(String::from("db"), usize::MAX),
            Err(RegisterError::TooManyPermits(String::from("db")))
        );
        assert!(groups.is_empty());
        assert_eq!(
            groups.register(String::from("db"), Semaphore::MAX_PERMITS),
            Ok(())
        );
    }

    #[test]
    fn rejects_zero_limit_and_duplicate_registration() {
        let bulkheads = AsyncBulkheads::new();
        assert_eq!(
            bulkheads.register("db", 0),
            Err(RegisterError::ZeroLimit("db"))
        );
        assert!(!bulkheads.is_registered(&"db"));
        bulkheads.register("db", 2).expect("first registration");
        assert_eq!(
            bulkheads.register("db", 5),
            Err(RegisterError::Duplicate("db"))
        );
        assert_eq!(bulkheads.available(&"db"), Some(2));
        assert_eq!(bulkheads.len(), 1);
        assert!(!bulkheads.is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn unknown_key_never_waits_or_acquires() {
        let bulkheads: AsyncBulkheads<&str> = AsyncBulkheads::new();
        assert!(bulkheads.acquire(&"missing").await.is_none());
        assert!(matches!(
            bulkheads.try_acquire(&"missing"),
            TryAcquire::UnknownKey
        ));
        assert_eq!(bulkheads.available(&"missing"), None);
        assert!(bulkheads.is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn held_permit_blocks_try_acquire_and_drop_releases_it() {
        let bulkheads = AsyncBulkheads::new();
        bulkheads.register("api", 1).expect("registration");
        let permit = bulkheads.acquire(&"api").await.expect("permit is free");
        assert_eq!(bulkheads.available(&"api"), Some(0));
        assert!(matches!(bulkheads.try_acquire(&"api"), TryAcquire::Full));
        drop(permit);
        assert_eq!(bulkheads.available(&"api"), Some(1));
        assert!(matches!(
            bulkheads.try_acquire(&"api"),
            TryAcquire::Acquired(_)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn acquire_waits_until_a_permit_is_dropped() {
        let bulkheads = AsyncBulkheads::new();
        bulkheads.register("api", 1).expect("registration");
        let permit = bulkheads.acquire(&"api").await.expect("permit is free");
        let mut waiting = std::pin::pin!(bulkheads.acquire(&"api"));
        assert!(
            std::future::poll_fn(|context| std::task::Poll::Ready(
                waiting.as_mut().poll(context).is_pending()
            ))
            .await
        );
        drop(permit);
        let second_permit = waiting.await;
        assert!(second_permit.is_some());
        assert_eq!(bulkheads.available(&"api"), Some(0));
        drop(second_permit);
        assert_eq!(bulkheads.available(&"api"), Some(1));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn spawned_waiter_proceeds_after_the_holder_releases() {
        let bulkheads = Arc::new(AsyncBulkheads::new());
        bulkheads.register("api", 1).expect("registration");
        let permit = bulkheads.acquire(&"api").await.expect("permit is free");
        let waiter_bulkheads = Arc::clone(&bulkheads);
        let waiter = tokio::spawn(async move {
            let permit = waiter_bulkheads.acquire(&"api").await;
            permit.is_some()
        });
        tokio::task::yield_now().await;
        assert!(!waiter.is_finished());
        drop(permit);
        assert!(waiter.await.expect("waiter task finishes"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn keys_have_independent_limits() {
        let bulkheads = AsyncBulkheads::new();
        bulkheads.register("db", 1).expect("registration");
        bulkheads.register("cache", 2).expect("registration");
        let _db = bulkheads.acquire(&"db").await.expect("db permit");
        assert!(matches!(bulkheads.try_acquire(&"db"), TryAcquire::Full));
        let _cache_one = bulkheads.acquire(&"cache").await.expect("cache permit");
        let _cache_two = bulkheads.acquire(&"cache").await.expect("cache permit");
        assert!(matches!(bulkheads.try_acquire(&"cache"), TryAcquire::Full));
        assert_eq!(bulkheads.len(), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn clones_share_registrations_and_permits() {
        let bulkheads = AsyncBulkheads::new();
        let clone = bulkheads.clone();
        clone.register("api", 1).expect("registration");
        assert!(bulkheads.is_registered(&"api"));
        let _permit = bulkheads.acquire(&"api").await.expect("permit is free");
        assert!(matches!(clone.try_acquire(&"api"), TryAcquire::Full));
        assert_eq!(clone.available(&"api"), Some(0));
    }
}
