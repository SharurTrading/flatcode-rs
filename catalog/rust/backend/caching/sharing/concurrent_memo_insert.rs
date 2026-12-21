//! Publish an immutable memoized value after computing outside a shared lock and rechecking for concurrent insertion.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

/// Cache lock was poisoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoPoisoned;

/// Failure computing or publishing a missing cache value.
#[derive(Debug)]
pub enum MemoError<K, V, E> {
    /// Construction failed, retaining the original key and error.
    Build {
        /// Original key.
        key: K,
        /// Constructor error.
        cause: E,
    },
    /// Cache capacity was exhausted before or after construction.
    Full {
        /// Original key.
        key: K,
        /// Constructed value, if construction had already completed.
        candidate: Option<V>,
    },
    /// Cache lock was poisoned.
    Poisoned {
        /// Original key.
        key: K,
        /// Constructed value, if available.
        candidate: Option<V>,
    },
}

/// Bounded shared memo cache.
///
/// Keys must retain stable ordering and cached values must remain logically immutable while shared.
pub struct ConcurrentMemo<K: Ord, V> {
    limit: usize,
    values: Mutex<BTreeMap<K, Arc<V>>>,
}

impl<K: Ord, V> ConcurrentMemo<K, V> {
    /// Create an empty cache with a logical retained-key limit.
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            values: Mutex::new(BTreeMap::new()),
        }
    }

    /// Look up an immutable cached value.
    ///
    /// # Errors
    /// Returns a poisoned-lock error separately from a missing cache entry.
    pub fn get(&self, key: &K) -> Result<Option<Arc<V>>, MemoPoisoned> {
        let values = self.values.lock().map_err(|_| MemoPoisoned)?;
        Ok(values.get(key).map(Arc::clone))
    }

    /// Compute outside the mutex and publish only if the key remains absent.
    ///
    /// # Errors
    /// Retains original ownership on construction failure, capacity refusal or lock poisoning.
    pub fn get_or_compute<E>(
        &self,
        key: K,
        build: impl FnOnce(&K) -> Result<V, E>,
    ) -> Result<Arc<V>, MemoError<K, V, E>> {
        {
            let Ok(values) = self.values.lock() else {
                return Err(MemoError::Poisoned {
                    key,
                    candidate: None,
                });
            };
            if let Some(existing) = values.get(&key) {
                return Ok(Arc::clone(existing));
            }
            if values.len() >= self.limit {
                return Err(MemoError::Full {
                    key,
                    candidate: None,
                });
            }
        }
        let candidate = match build(&key) {
            Ok(value) => value,
            Err(cause) => return Err(MemoError::Build { key, cause }),
        };
        let Ok(mut values) = self.values.lock() else {
            return Err(MemoError::Poisoned {
                key,
                candidate: Some(candidate),
            });
        };
        if let Some(existing) = values.get(&key) {
            let existing = Arc::clone(existing);
            drop(values);
            drop(candidate);
            return Ok(existing);
        }
        if values.len() >= self.limit {
            return Err(MemoError::Full {
                key,
                candidate: Some(candidate),
            });
        }
        let value = Arc::new(candidate);
        values.insert(key, Arc::clone(&value));
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_shared_allocation_for_existing_key() {
        let memo = ConcurrentMemo::new(1);
        let first = memo
            .get_or_compute("key", |_| Ok::<_, ()>(String::from("value")))
            .expect("inserted");
        let second = memo
            .get_or_compute("key", |_| -> Result<String, ()> {
                panic!("existing key does not rebuild")
            })
            .expect("existing");
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn construction_failure_preserves_key_and_allows_retry() {
        let memo = ConcurrentMemo::<String, u32>::new(1);
        let result = memo.get_or_compute(String::from("key"), |_| Err::<u32, _>("failed"));
        assert!(matches!(result,Err(MemoError::Build {key,cause:"failed"}) if key=="key"));
        assert!(memo.get(&String::from("key")).expect("lock").is_none());
        assert_eq!(
            *memo
                .get_or_compute(String::from("key"), |_| Ok::<_, ()>(7))
                .expect("retry"),
            7
        );
    }

    #[test]
    fn computes_without_holding_cache_mutex_and_rechecks() {
        let memo = ConcurrentMemo::new(1);
        let mut competing = None;
        let value = memo
            .get_or_compute("key", |_| {
                competing = Some(
                    memo.get_or_compute("key", |_| Ok::<_, ()>(1))
                        .expect("competing"),
                );
                Ok::<_, ()>(2)
            })
            .expect("shared");
        assert!(Arc::ptr_eq(&value, &competing.expect("inserted")));
        assert_eq!(*value, 1);
    }

    #[test]
    fn retains_candidate_if_capacity_fills_during_construction() {
        let memo = ConcurrentMemo::new(1);
        let result = memo.get_or_compute("a", |_| {
            memo.get_or_compute("b", |_| Ok::<_, ()>(7))
                .expect("other key");
            Ok::<_, ()>(8)
        });
        assert!(matches!(
            result,
            Err(MemoError::Full {
                key: "a",
                candidate: Some(8)
            })
        ));
    }
}
