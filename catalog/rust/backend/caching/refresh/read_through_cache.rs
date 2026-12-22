//! Read-through loading over a bounded least-recently-used cache.

use crate::lru_cache::{InsertOutcome, LruCache, ZeroCapacity};

/// A cache that loads a missing value on demand and retains it for reuse.
///
/// Hits return a clone of the stored value without invoking the loader.
/// A failed load stores nothing, so a later call retries the loader.
/// Eviction and promotion follow the underlying `LruCache`.
///
/// ```
/// use app_components::read_through_cache::ReadThroughCache;
/// let mut cache = ReadThroughCache::new(2)?;
/// let loaded = cache.get_or_load(&"a", || Ok::<u32, std::io::Error>(7))?;
/// assert_eq!(loaded, 7);
/// assert_eq!(cache.get(&"a"), Some(7));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct ReadThroughCache<K, V> {
    cache: LruCache<K, V>,
}

impl<K: Eq + Clone, V: Clone> ReadThroughCache<K, V> {
    /// Creates an empty cache with a positive entry limit.
    ///
    /// # Errors
    /// Returns an error if capacity is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        Ok(Self {
            cache: LruCache::new(capacity)?,
        })
    }

    /// Returns a clone of the cached value, loading and caching it on a miss.
    ///
    /// The loader runs at most once per call and only on a miss.
    ///
    /// # Errors
    /// Propagates the loader error and caches nothing when loading fails.
    pub fn get_or_load<E>(&mut self, key: &K, load: impl FnOnce() -> Result<V, E>) -> Result<V, E> {
        if let Some(value) = self.cache.get(key) {
            return Ok(value.clone());
        }
        let value = load()?;
        self.cache.insert(key.clone(), value.clone());
        Ok(value)
    }

    /// Returns a clone of the cached value, promoting it on a hit.
    pub fn get(&mut self, key: &K) -> Option<V> {
        self.cache.get(key).cloned()
    }

    /// Inserts or updates a key, making it the most recent entry.
    pub fn insert(&mut self, key: K, value: V) -> InsertOutcome<K, V> {
        self.cache.insert(key, value)
    }

    /// Returns the number of cached entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Returns whether the cache contains no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(
            ReadThroughCache::<String, u32>::new(0),
            Err(ZeroCapacity)
        ));
    }

    #[test]
    fn miss_loads_once_and_hit_skips_loader() {
        let mut cache = ReadThroughCache::new(2).expect("positive capacity");
        let calls = Cell::new(0_u32);
        let first = cache
            .get_or_load(&"a", || {
                calls.set(calls.get().saturating_add(1));
                Ok::<u32, ()>(7)
            })
            .expect("load succeeds");
        let second = cache
            .get_or_load(&"a", || {
                calls.set(calls.get().saturating_add(1));
                Ok::<u32, ()>(9)
            })
            .expect("hit succeeds");

        assert_eq!(first, 7);
        assert_eq!(second, 7);
        assert_eq!(calls.get(), 1);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn failed_load_caches_nothing_and_retry_loads_again() {
        let mut cache = ReadThroughCache::new(2).expect("positive capacity");
        let calls = Cell::new(0_u32);
        let failed = cache.get_or_load(&"a", || {
            calls.set(calls.get().saturating_add(1));
            Err::<u32, &'static str>("unavailable")
        });

        assert_eq!(failed, Err("unavailable"));
        assert!(cache.is_empty());
        assert_eq!(cache.get(&"a"), None);

        let retried = cache
            .get_or_load(&"a", || {
                calls.set(calls.get().saturating_add(1));
                Ok::<u32, &'static str>(3)
            })
            .expect("retry succeeds");
        assert_eq!(retried, 3);
        assert_eq!(calls.get(), 2);
        assert_eq!(cache.get(&"a"), Some(3));
    }

    #[test]
    fn get_returns_clone_and_insert_promotes_for_eviction() {
        let mut cache = ReadThroughCache::new(2).expect("positive capacity");
        assert_eq!(
            cache.insert(String::from("a"), String::from("one")),
            InsertOutcome::Inserted
        );
        assert_eq!(
            cache.insert(String::from("b"), String::from("two")),
            InsertOutcome::Inserted
        );
        assert_eq!(cache.get(&String::from("a")).as_deref(), Some("one"));
        assert_eq!(
            cache.insert(String::from("c"), String::from("three")),
            InsertOutcome::Evicted(String::from("b"), String::from("two"))
        );

        assert_eq!(cache.get(&String::from("b")), None);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn evicted_key_loads_again_on_next_access() {
        let mut cache = ReadThroughCache::new(1).expect("positive capacity");
        let calls = Cell::new(0_u32);
        let load = |calls: &Cell<u32>, value: u32| {
            calls.set(calls.get().saturating_add(1));
            Ok::<u32, ()>(value)
        };

        assert_eq!(
            cache
                .get_or_load(&"a", || load(&calls, 1))
                .expect("first load"),
            1
        );
        assert_eq!(
            cache
                .get_or_load(&"b", || load(&calls, 2))
                .expect("second load evicts first"),
            2
        );
        assert_eq!(
            cache
                .get_or_load(&"a", || load(&calls, 3))
                .expect("evicted key reloads"),
            3
        );
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn get_missing_key_returns_none_without_loading() {
        let mut cache = ReadThroughCache::<&str, u32>::new(2).expect("positive capacity");
        assert_eq!(cache.get(&"missing"), None);
        assert!(cache.is_empty());
    }
}
