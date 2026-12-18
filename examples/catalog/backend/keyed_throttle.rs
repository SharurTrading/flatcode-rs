//! Bounded leading-edge throttling per key on an injected timeline.

use std::borrow::Borrow;
use std::collections::VecDeque;
use std::fmt;

/// The result of attempting to admit an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrottleDecision {
    /// The event was admitted for this key.
    Allowed,
    /// The key is still cooling down.
    Throttled {
        /// Milliseconds until the key can be admitted again.
        retry_after_ms: u64,
    },
    /// The key is unseen and all tracked keys are still cooling down.
    CapacityExhausted {
        /// Milliseconds until the earliest currently tracked key expires.
        retry_after_ms: u64,
    },
}

/// Invalid configuration or time input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrottleError {
    /// The maximum tracked key count must be positive.
    ZeroCapacity,
    /// The minimum interval must be positive.
    ZeroInterval,
    /// The supplied timestamp precedes the last observed time.
    ClockMovedBackward,
}

impl fmt::Display for ThrottleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("throttle capacity must be positive"),
            Self::ZeroInterval => formatter.write_str("throttle interval must be positive"),
            Self::ClockMovedBackward => formatter.write_str("throttle clock moved backward"),
        }
    }
}

impl std::error::Error for ThrottleError {}

/// A throttle with an independent cooldown for each admitted key.
///
/// All keys share one nondecreasing millisecond timeline. Expired cooldowns
/// are removed before admission; active ones cannot be evicted. A rejected
/// event advances observed time without restarting any cooldown. Retry delays
/// are relative to the supplied timestamp, even if its sum with a delay would
/// exceed `u64::MAX`. Keys must obey their `Eq`, `Borrow` and `ToOwned` contracts.
/// The limit bounds tracked keys by count. Lookup scans the small collection.
///
/// Call `try_acquire` with the event's key before processing it and use
/// the returned retry delay to decide when another attempt may be appropriate.
#[derive(Debug)]
pub struct KeyedThrottle<K> {
    capacity: usize,
    interval_ms: u64,
    admissions: VecDeque<(K, u64)>,
    last_observed_ms: Option<u64>,
}

impl<K: Eq> KeyedThrottle<K> {
    /// Creates a throttle with positive capacity and minimum interval.
    ///
    /// # Errors
    /// Returns an error if either bound is zero.
    pub fn new(capacity: usize, interval_ms: u64) -> Result<Self, ThrottleError> {
        if capacity == 0 {
            return Err(ThrottleError::ZeroCapacity);
        }
        if interval_ms == 0 {
            return Err(ThrottleError::ZeroInterval);
        }
        Ok(Self {
            capacity,
            interval_ms,
            admissions: VecDeque::new(),
            last_observed_ms: None,
        })
    }

    /// Attempts to admit an event for the supplied key.
    ///
    /// A key is copied into tracking only upon admission. The exact end of a
    /// cooldown is eligible for readmission. A capacity retry delay describes
    /// the earliest currently available slot if no other admissions occur.
    ///
    /// # Errors
    /// Returns an error without changing state if time regresses.
    pub fn try_acquire<Q: Eq + ToOwned<Owned = K> + ?Sized>(
        &mut self,
        key: &Q,
        now_ms: u64,
    ) -> Result<ThrottleDecision, ThrottleError>
    where
        K: Borrow<Q>,
    {
        self.prune(now_ms)?;
        if let Some((_, admitted_at_ms)) = self
            .admissions
            .iter()
            .find(|(stored, _)| <K as Borrow<Q>>::borrow(stored) == key)
        {
            return Ok(ThrottleDecision::Throttled {
                retry_after_ms: self.remaining_ms(*admitted_at_ms, now_ms),
            });
        }
        if let Some((_, admitted_at_ms)) = self
            .admissions
            .front()
            .filter(|_| self.admissions.len() == self.capacity)
        {
            return Ok(ThrottleDecision::CapacityExhausted {
                retry_after_ms: self.remaining_ms(*admitted_at_ms, now_ms),
            });
        }
        self.admissions.push_back((key.to_owned(), now_ms));
        Ok(ThrottleDecision::Allowed)
    }

    /// Removes expired cooldowns and returns the count removed.
    ///
    /// # Errors
    /// Returns an error without changing state if time regresses.
    pub fn prune(&mut self, now_ms: u64) -> Result<usize, ThrottleError> {
        if self
            .last_observed_ms
            .is_some_and(|last_ms| now_ms < last_ms)
        {
            return Err(ThrottleError::ClockMovedBackward);
        }
        self.last_observed_ms = Some(now_ms);
        let before = self.admissions.len();
        while self
            .admissions
            .front()
            .is_some_and(|(_, admitted_at_ms)| self.remaining_ms(*admitted_at_ms, now_ms) == 0)
        {
            self.admissions.pop_front();
        }
        Ok(before.saturating_sub(self.admissions.len()))
    }

    /// Returns the number of tracked keys at the last observed timestamp.
    #[must_use]
    pub fn len(&self) -> usize {
        self.admissions.len()
    }

    /// Returns whether there were no tracked keys at the last observed timestamp.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.admissions.is_empty()
    }

    fn remaining_ms(&self, admitted_at_ms: u64, now_ms: u64) -> u64 {
        self.interval_ms
            .saturating_sub(now_ms.saturating_sub(admitted_at_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        assert!(matches!(
            KeyedThrottle::<String>::new(0, 5),
            Err(ThrottleError::ZeroCapacity)
        ));
        assert!(matches!(
            KeyedThrottle::<String>::new(2, 0),
            Err(ThrottleError::ZeroInterval)
        ));
        let mut throttle = KeyedThrottle::<String>::new(2, 10).unwrap();
        assert!(throttle.is_empty());
        assert_eq!(throttle.try_acquire("a", 0), Ok(ThrottleDecision::Allowed));
        assert_eq!(throttle.try_acquire("b", 2), Ok(ThrottleDecision::Allowed));
        assert_eq!(throttle.len(), 2);
        assert_eq!(
            throttle.try_acquire("a", 2),
            Ok(ThrottleDecision::Throttled { retry_after_ms: 8 })
        );
        assert_eq!(
            throttle.try_acquire("c", 5),
            Ok(ThrottleDecision::CapacityExhausted { retry_after_ms: 5 })
        );
        assert_eq!(
            throttle.try_acquire("a", 4),
            Err(ThrottleError::ClockMovedBackward)
        );
        assert_eq!(
            throttle.try_acquire("b", 9),
            Ok(ThrottleDecision::Throttled { retry_after_ms: 3 })
        );
        assert_eq!(throttle.try_acquire("c", 10), Ok(ThrottleDecision::Allowed));
        assert_eq!(
            throttle.try_acquire("a", 11),
            Ok(ThrottleDecision::CapacityExhausted { retry_after_ms: 1 })
        );
        assert_eq!(throttle.prune(12), Ok(1));
        assert_eq!(throttle.try_acquire("b", 12), Ok(ThrottleDecision::Allowed));
        assert_eq!(throttle.len(), 2);
        assert_eq!(throttle.prune(11), Err(ThrottleError::ClockMovedBackward));
        assert_eq!(throttle.prune(20), Ok(1));
        assert_eq!(throttle.try_acquire("c", 20), Ok(ThrottleDecision::Allowed));
        assert_eq!(throttle.prune(30), Ok(2));
        assert!(throttle.is_empty());
        assert_eq!(
            throttle.try_acquire("a", 29),
            Err(ThrottleError::ClockMovedBackward)
        );
        assert_eq!(throttle.try_acquire("a", 30), Ok(ThrottleDecision::Allowed));

        let mut tied = KeyedThrottle::new(2, 10).unwrap();
        assert_eq!(tied.try_acquire(&1, 0), Ok(ThrottleDecision::Allowed));
        assert_eq!(tied.try_acquire(&2, 0), Ok(ThrottleDecision::Allowed));
        assert_eq!(
            tied.try_acquire(&3, 9),
            Ok(ThrottleDecision::CapacityExhausted { retry_after_ms: 1 })
        );
        assert_eq!(tied.prune(10), Ok(2));
        assert_eq!(tied.try_acquire(&1, 10), Ok(ThrottleDecision::Allowed));

        let mut extreme = KeyedThrottle::new(1, u64::MAX).unwrap();
        assert_eq!(extreme.try_acquire(&1, 0), Ok(ThrottleDecision::Allowed));
        assert_eq!(
            extreme.try_acquire(&1, u64::MAX),
            Ok(ThrottleDecision::Allowed)
        );
        assert_eq!(
            extreme.try_acquire(&1, u64::MAX),
            Ok(ThrottleDecision::Throttled {
                retry_after_ms: u64::MAX
            })
        );
        assert_eq!(
            extreme.try_acquire(&2, u64::MAX),
            Ok(ThrottleDecision::CapacityExhausted {
                retry_after_ms: u64::MAX
            })
        );
        assert_eq!(extreme.len(), 1);
    }
}
