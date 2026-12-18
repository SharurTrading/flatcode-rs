//! Bounded, in-memory tracking of idempotency keys.

use std::collections::BTreeSet;
use std::fmt;

/// The outcome of claiming an idempotency key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimDecision {
    /// This key has been recorded for the first time since initialization or forgetting.
    Claimed,
    /// The key is already recorded.
    AlreadyClaimed,
}

/// Invalid configuration, key, or capacity exhaustion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdempotencyError {
    /// Capacity must be positive.
    ZeroCapacity,
    /// The maximum byte length of a key must be positive.
    ZeroKeyLengthLimit,
    /// Empty keys are invalid.
    EmptyKey,
    /// The key exceeds the configured byte length limit.
    KeyTooLong,
    /// An unseen key could not be recorded because capacity is exhausted.
    CapacityExhausted,
}

impl fmt::Display for IdempotencyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("idempotency capacity must be positive"),
            Self::ZeroKeyLengthLimit => formatter.write_str("key length limit must be positive"),
            Self::EmptyKey => formatter.write_str("idempotency key must not be empty"),
            Self::KeyTooLong => formatter.write_str("idempotency key exceeds the byte limit"),
            Self::CapacityExhausted => formatter.write_str("idempotency key capacity exhausted"),
        }
    }
}

impl std::error::Error for IdempotencyError {}

/// A set of case-sensitive, nonempty idempotency keys with explicit forgetting.
///
/// Keys are compared exactly as provided. This object tracks claims only for its
/// own lifetime. The caller must retain claims for as long as duplicate work
/// must be prevented and separately manage operation outcomes and persistence.
pub struct IdempotencyKeys {
    capacity: usize,
    max_key_bytes: usize,
    keys: BTreeSet<String>,
}

impl IdempotencyKeys {
    /// Creates an empty set bounded by key count and UTF-8 byte length per key.
    ///
    /// # Errors
    ///
    /// Returns an error if either configured bound is zero.
    pub fn new(capacity: usize, max_key_bytes: usize) -> Result<Self, IdempotencyError> {
        if capacity == 0 {
            return Err(IdempotencyError::ZeroCapacity);
        }
        if max_key_bytes == 0 {
            return Err(IdempotencyError::ZeroKeyLengthLimit);
        }
        Ok(Self {
            capacity,
            max_key_bytes,
            keys: BTreeSet::new(),
        })
    }

    /// Records a previously unseen key, or reports that it is already claimed.
    ///
    /// Previously claimed keys remain recognizable at capacity. No keys are
    /// automatically evicted.
    ///
    /// # Errors
    ///
    /// Returns an error without adding a key if it is empty, exceeds the byte
    /// limit, or is unseen and the set is full.
    pub fn claim(&mut self, key: &str) -> Result<ClaimDecision, IdempotencyError> {
        if key.is_empty() {
            return Err(IdempotencyError::EmptyKey);
        }
        if key.len() > self.max_key_bytes {
            return Err(IdempotencyError::KeyTooLong);
        }
        if self.keys.contains(key) {
            return Ok(ClaimDecision::AlreadyClaimed);
        }
        if self.keys.len() == self.capacity {
            return Err(IdempotencyError::CapacityExhausted);
        }
        self.keys.insert(key.to_owned());
        Ok(ClaimDecision::Claimed)
    }

    /// Forgets a claim, returning whether one existed.
    ///
    /// A forgotten key can be claimed again. Call only when duplicate work
    /// associated with the previous claim no longer needs to be prevented.
    pub fn forget(&mut self, key: &str) -> bool {
        self.keys.remove(key)
    }

    /// Returns the current number of recorded keys.
    #[must_use]
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Returns whether there are no recorded keys.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity_or_key_length_limit() {
        assert!(matches!(
            IdempotencyKeys::new(0, 2),
            Err(IdempotencyError::ZeroCapacity)
        ));
        assert!(matches!(
            IdempotencyKeys::new(2, 0),
            Err(IdempotencyError::ZeroKeyLengthLimit)
        ));
    }

    #[test]
    fn claims_unique_valid_keys_and_reuses_capacity_when_forgotten() {
        let mut keys = IdempotencyKeys::new(2, 2).expect("positive capacity and key length limit");
        assert!(keys.is_empty());
        assert_eq!(keys.claim(""), Err(IdempotencyError::EmptyKey));
        assert_eq!(keys.claim("abc"), Err(IdempotencyError::KeyTooLong));
        assert_eq!(keys.claim("€"), Err(IdempotencyError::KeyTooLong));
        assert_eq!(keys.len(), 0);
        assert_eq!(keys.claim("é"), Ok(ClaimDecision::Claimed));
        assert_eq!(keys.claim("é"), Ok(ClaimDecision::AlreadyClaimed));
        assert_eq!(keys.len(), 1);
        assert_eq!(keys.claim("a"), Ok(ClaimDecision::Claimed));
        assert_eq!(keys.claim("a"), Ok(ClaimDecision::AlreadyClaimed));
        assert_eq!(keys.claim("A"), Err(IdempotencyError::CapacityExhausted));
        assert_eq!(keys.len(), 2);
        assert!(!keys.forget("A"));
        assert!(keys.forget("a"));
        assert!(!keys.forget("a"));
        assert_eq!(keys.claim("A"), Ok(ClaimDecision::Claimed));
        assert_eq!(keys.claim("a"), Err(IdempotencyError::CapacityExhausted));
        assert!(keys.forget("é"));
        assert!(keys.forget("A"));
        assert!(keys.is_empty());
        assert_eq!(keys.claim("é"), Ok(ClaimDecision::Claimed));
    }
}
