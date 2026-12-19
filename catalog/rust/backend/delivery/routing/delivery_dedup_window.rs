//! Bounded tracking of recently completed delivery identities.
use std::collections::BTreeMap;
use std::num::{NonZeroU64, NonZeroUsize};

/// A completed-delivery marker rejection.
#[derive(Debug, PartialEq, Eq)]
pub enum DedupError<K> {
    /// No room for another live marker.
    Full(K),
    /// Timestamp precedes the last record operation.
    BackwardClock(K),
}

/// A live marker table that never evicts an unexpired identity for capacity.
#[derive(Debug)]
pub struct DeliveryDedupWindow<K> {
    capacity: NonZeroUsize,
    lifetime: NonZeroU64,
    completed: BTreeMap<K, u64>,
    last: u64,
}
impl<K: Ord> DeliveryDedupWindow<K> {
    /// Creates an empty deduplication window.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, lifetime: NonZeroU64) -> Self {
        Self {
            capacity,
            lifetime,
            completed: BTreeMap::new(),
            last: 0,
        }
    }
    /// Checks if a completion marker covers the supplied timestamp.
    #[must_use]
    pub fn contains(&self, key: &K, now: u64) -> bool {
        self.completed
            .get(key)
            .and_then(|at| now.checked_sub(*at))
            .is_some_and(|age| age < self.lifetime.get())
    }
    /// Records a successful delivery. Duplicate live markers retain their
    /// original expiry. Returns true for a newly retained marker.
    /// # Errors
    /// Returns the key when clock regresses or capacity is exhausted.
    pub fn record(&mut self, key: K, now: u64) -> Result<bool, DedupError<K>> {
        if now < self.last {
            return Err(DedupError::BackwardClock(key));
        }
        self.last = now;
        self.completed
            .retain(|_, at| now.saturating_sub(*at) < self.lifetime.get());
        if self.completed.contains_key(&key) {
            return Ok(false);
        }
        if self.completed.len() == self.capacity.get() {
            return Err(DedupError::Full(key));
        }
        self.completed.insert(key, now);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_completion_does_not_extend_original_expiry() {
        let mut markers =
            DeliveryDedupWindow::new(NonZeroUsize::MIN, NonZeroU64::new(2).expect("positive"));
        assert_eq!(markers.record("a", 5), Ok(true));
        assert_eq!(markers.record("a", 6), Ok(false));
        assert!(markers.contains(&"a", 6));
        assert!(!markers.contains(&"a", 7));
        assert_eq!(markers.record("a", 7), Ok(true));
    }
    #[test]
    fn full_window_retains_live_marker_until_expiry() {
        let mut markers = DeliveryDedupWindow::new(NonZeroUsize::MIN, NonZeroU64::MIN);
        assert_eq!(markers.record("a", 0), Ok(true));
        assert_eq!(markers.record("b", 0), Err(DedupError::Full("b")));
        assert!(markers.contains(&"a", 0));
        assert_eq!(markers.record("b", 1), Ok(true));
    }
    #[test]
    fn clock_regression_rejects_marker_without_expiring_current_entry() {
        let mut markers = DeliveryDedupWindow::new(NonZeroUsize::MIN, NonZeroU64::MIN);
        assert_eq!(markers.record("a", u64::MAX), Ok(true));
        assert_eq!(markers.record("b", 0), Err(DedupError::BackwardClock("b")));
        assert!(markers.contains(&"a", u64::MAX));
    }
}
