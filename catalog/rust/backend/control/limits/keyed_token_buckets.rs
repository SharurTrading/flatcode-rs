//! Per-key token buckets with a bounded number of tracked keys.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

use crate::token_bucket::{TokenBucket, TokenBucketError};

/// Invalid keyed token bucket configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyedBucketsConfigError {
    /// Capacity must be positive.
    ZeroCapacity,
    /// Refill rate must be positive.
    ZeroRefill,
    /// The key limit must be positive.
    NoKeysAllowed,
}

impl fmt::Display for KeyedBucketsConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("token capacity must be positive"),
            Self::ZeroRefill => formatter.write_str("refill rate must be positive"),
            Self::NoKeysAllowed => formatter.write_str("key limit must be positive"),
        }
    }
}

impl std::error::Error for KeyedBucketsConfigError {}

/// Outcome of acquiring tokens for a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyedAcquire {
    /// Tokens were deducted for the key.
    Acquired,
    /// Tokens were insufficient and nothing was deducted.
    Denied,
    /// The key is unknown and the key limit was already reached.
    KeyLimitReached,
}

/// Independent token buckets keyed by caller-chosen identity.
///
/// Every key gets a bucket with the shared capacity and refill rate. Buckets
/// are created full on first use, anchored at that call's tick, until the
/// key limit is reached. The caller supplies nondecreasing ticks from one
/// clock for each key.
///
/// ```
/// use app_components::keyed_token_buckets::{KeyedAcquire, KeyedTokenBuckets};
/// let mut buckets = KeyedTokenBuckets::new(10, 1, 2)?;
/// assert_eq!(buckets.try_acquire(&"alice", 10, 0)?, KeyedAcquire::Acquired);
/// assert_eq!(buckets.try_acquire(&"alice", 1, 0)?, KeyedAcquire::Denied);
/// assert_eq!(buckets.try_acquire(&"bob", 5, 0)?, KeyedAcquire::Acquired);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct KeyedTokenBuckets<K: Eq + Hash + Clone> {
    capacity_tokens: u64,
    refill_tokens_per_tick: u64,
    max_keys: usize,
    buckets: HashMap<K, TokenBucket>,
}

impl<K: Eq + Hash + Clone> KeyedTokenBuckets<K> {
    /// Creates an empty collection with shared bucket settings.
    ///
    /// # Errors
    /// Returns an error if capacity, refill rate or the key limit is zero.
    pub fn new(
        capacity_tokens: u64,
        refill_tokens_per_tick: u64,
        max_keys: usize,
    ) -> Result<Self, KeyedBucketsConfigError> {
        if capacity_tokens == 0 {
            return Err(KeyedBucketsConfigError::ZeroCapacity);
        }
        if refill_tokens_per_tick == 0 {
            return Err(KeyedBucketsConfigError::ZeroRefill);
        }
        if max_keys == 0 {
            return Err(KeyedBucketsConfigError::NoKeysAllowed);
        }
        Ok(Self {
            capacity_tokens,
            refill_tokens_per_tick,
            max_keys,
            buckets: HashMap::new(),
        })
    }

    /// Tries to deduct `cost_tokens` from the bucket for `key`.
    ///
    /// An unknown key creates a full bucket anchored at `now_tick` when the
    /// key limit allows it, then acquires from it. At the key limit an
    /// unknown key returns [`KeyedAcquire::KeyLimitReached`] and creates
    /// nothing.
    ///
    /// # Errors
    /// Mirrors the inner bucket: returns an error without creating a bucket
    /// if the cost exceeds capacity, and an error if the clock moved
    /// backward for a known key.
    pub fn try_acquire(
        &mut self,
        key: &K,
        cost_tokens: u64,
        now_tick: u64,
    ) -> Result<KeyedAcquire, TokenBucketError> {
        if cost_tokens > self.capacity_tokens {
            return Err(TokenBucketError::CostExceedsCapacity {
                cost_tokens,
                capacity_tokens: self.capacity_tokens,
            });
        }
        if let Some(bucket) = self.buckets.get_mut(key) {
            return Self::acquire_from(bucket, cost_tokens, now_tick);
        }
        if self.buckets.len() >= self.max_keys {
            return Ok(KeyedAcquire::KeyLimitReached);
        }
        // Capacity and refill were validated at construction.
        let Ok(mut bucket) =
            TokenBucket::new(self.capacity_tokens, self.refill_tokens_per_tick, now_tick)
        else {
            return Ok(KeyedAcquire::Denied);
        };
        let outcome = Self::acquire_from(&mut bucket, cost_tokens, now_tick)?;
        self.buckets.insert(key.clone(), bucket);
        Ok(outcome)
    }

    /// Returns the number of tracked keys.
    #[must_use]
    pub fn key_count(&self) -> usize {
        self.buckets.len()
    }

    /// Returns whether a bucket exists for `key`.
    #[must_use]
    pub fn contains_key(&self, key: &K) -> bool {
        self.buckets.contains_key(key)
    }

    /// Removes the bucket for `key`, returning whether one existed.
    pub fn remove_key(&mut self, key: &K) -> bool {
        self.buckets.remove(key).is_some()
    }

    fn acquire_from(
        bucket: &mut TokenBucket,
        cost_tokens: u64,
        now_tick: u64,
    ) -> Result<KeyedAcquire, TokenBucketError> {
        if bucket.try_acquire(cost_tokens, now_tick)? {
            Ok(KeyedAcquire::Acquired)
        } else {
            Ok(KeyedAcquire::Denied)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity_refill_and_max_keys() {
        assert_eq!(
            KeyedTokenBuckets::<&str>::new(0, 1, 1).err(),
            Some(KeyedBucketsConfigError::ZeroCapacity)
        );
        assert_eq!(
            KeyedTokenBuckets::<&str>::new(10, 0, 1).err(),
            Some(KeyedBucketsConfigError::ZeroRefill)
        );
        assert_eq!(
            KeyedTokenBuckets::<&str>::new(10, 1, 0).err(),
            Some(KeyedBucketsConfigError::NoKeysAllowed)
        );
    }

    #[test]
    fn unknown_key_creates_full_bucket_then_acquires() {
        let mut buckets = KeyedTokenBuckets::new(10, 1, 2).expect("valid config");
        assert_eq!(
            buckets.try_acquire(&"alice", 4, 0),
            Ok(KeyedAcquire::Acquired)
        );
        assert_eq!(buckets.key_count(), 1);
        assert!(buckets.contains_key(&"alice"));
        assert_eq!(
            buckets.try_acquire(&"alice", 6, 0),
            Ok(KeyedAcquire::Acquired)
        );
        assert_eq!(
            buckets.try_acquire(&"alice", 1, 0),
            Ok(KeyedAcquire::Denied)
        );
    }

    #[test]
    fn keys_have_independent_buckets() {
        let mut buckets = KeyedTokenBuckets::new(5, 1, 2).expect("valid config");
        assert_eq!(
            buckets.try_acquire(&"alice", 5, 0),
            Ok(KeyedAcquire::Acquired)
        );
        assert_eq!(
            buckets.try_acquire(&"bob", 5, 0),
            Ok(KeyedAcquire::Acquired)
        );
        assert_eq!(buckets.try_acquire(&"bob", 1, 0), Ok(KeyedAcquire::Denied));
    }

    #[test]
    fn unknown_key_at_limit_creates_nothing() {
        let mut buckets = KeyedTokenBuckets::new(5, 1, 1).expect("valid config");
        assert_eq!(
            buckets.try_acquire(&"alice", 1, 0),
            Ok(KeyedAcquire::Acquired)
        );
        assert_eq!(
            buckets.try_acquire(&"bob", 1, 0),
            Ok(KeyedAcquire::KeyLimitReached)
        );
        assert_eq!(buckets.key_count(), 1);
        assert!(!buckets.contains_key(&"bob"));
    }

    #[test]
    fn cost_above_capacity_leaves_no_bucket_behind() {
        let mut buckets = KeyedTokenBuckets::new(5, 1, 2).expect("valid config");
        assert_eq!(
            buckets.try_acquire(&"alice", 6, 0),
            Err(TokenBucketError::CostExceedsCapacity {
                cost_tokens: 6,
                capacity_tokens: 5
            })
        );
        assert_eq!(buckets.key_count(), 0);
        assert!(!buckets.contains_key(&"alice"));
    }

    #[test]
    fn removed_key_starts_over_with_a_full_bucket() {
        let mut buckets = KeyedTokenBuckets::new(5, 1, 1).expect("valid config");
        assert_eq!(
            buckets.try_acquire(&"alice", 5, 0),
            Ok(KeyedAcquire::Acquired)
        );
        assert!(buckets.remove_key(&"alice"));
        assert!(!buckets.remove_key(&"alice"));
        assert_eq!(buckets.key_count(), 0);
        assert_eq!(
            buckets.try_acquire(&"alice", 5, 0),
            Ok(KeyedAcquire::Acquired)
        );
    }

    #[test]
    fn buckets_refill_independently_over_time() {
        let mut buckets = KeyedTokenBuckets::new(10, 2, 2).expect("valid config");
        assert_eq!(
            buckets.try_acquire(&"alice", 10, 0),
            Ok(KeyedAcquire::Acquired)
        );
        assert_eq!(
            buckets.try_acquire(&"alice", 6, 3),
            Ok(KeyedAcquire::Acquired)
        );
        assert_eq!(
            buckets.try_acquire(&"alice", 1, 3),
            Ok(KeyedAcquire::Denied)
        );
    }
}
