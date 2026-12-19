//! A keyed resource calendar constrained by peak simultaneous reservations.
use crate::reservation_peak::reservation_peak;
use std::collections::BTreeMap;
use std::num::NonZeroU64;

/// A booking could not be admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationError {
    /// Identifier already has an active booking.
    Duplicate,
    /// The interval is empty or reversed.
    InvalidInterval,
    /// Overlap would exceed the capacity.
    Capacity,
}

/// Bookings for one resource. Each booking has a half-open interval and
/// consumes its declared units throughout that interval.
#[derive(Debug)]
pub struct ReservationBook<K> {
    capacity: NonZeroU64,
    reservations: BTreeMap<K, (u64, u64, NonZeroU64)>,
}

impl<K: Ord> ReservationBook<K> {
    /// Creates an empty resource calendar.
    #[must_use]
    pub fn new(capacity: NonZeroU64) -> Self {
        Self {
            capacity,
            reservations: BTreeMap::new(),
        }
    }

    /// Adds a booking.
    /// # Errors
    /// Returns the key and rejection reason if the booking cannot be admitted.
    pub fn reserve(
        &mut self,
        key: K,
        start: u64,
        end: u64,
        units: NonZeroU64,
    ) -> Result<(), (K, ReservationError)> {
        if self.reservations.contains_key(&key) {
            return Err((key, ReservationError::Duplicate));
        }
        if start >= end {
            return Err((key, ReservationError::InvalidInterval));
        }
        let proposed = (start, end, units);
        let mut reservations: Vec<_> = self.reservations.values().copied().collect();
        reservations.push(proposed);
        if reservation_peak(&reservations).is_none_or(|peak| peak > u128::from(self.capacity.get()))
        {
            return Err((key, ReservationError::Capacity));
        }
        self.reservations.insert(key, proposed);
        Ok(())
    }

    /// Removes a booking, releasing its capacity.
    pub fn cancel(&mut self, key: &K) -> bool {
        self.reservations.remove(key).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admits_adjacent_bookings_at_capacity() {
        let mut book = ReservationBook::new(NonZeroU64::MIN);
        assert_eq!(book.reserve("a", 0, 5, NonZeroU64::MIN), Ok(()));
        assert_eq!(book.reserve("b", 5, 7, NonZeroU64::MIN), Ok(()));
    }
    #[test]
    fn rejected_overlap_can_be_retried_after_cancellation() {
        let mut book = ReservationBook::new(NonZeroU64::MIN);
        assert_eq!(book.reserve("a", 0, 5, NonZeroU64::MIN), Ok(()));
        assert_eq!(
            book.reserve("b", 4, 7, NonZeroU64::MIN),
            Err(("b", ReservationError::Capacity))
        );
        assert!(book.cancel(&"a"));
        assert!(!book.cancel(&"a"));
        assert_eq!(book.reserve("b", 4, 7, NonZeroU64::MIN), Ok(()));
    }
    #[test]
    fn refuses_invalid_and_duplicate_bookings() {
        let mut book = ReservationBook::new(NonZeroU64::MAX);
        assert_eq!(
            book.reserve("a", 2, 2, NonZeroU64::MIN),
            Err(("a", ReservationError::InvalidInterval))
        );
        assert_eq!(book.reserve("a", 0, u64::MAX, NonZeroU64::MAX), Ok(()));
        assert_eq!(
            book.reserve("a", 0, 1, NonZeroU64::MIN),
            Err(("a", ReservationError::Duplicate))
        );
        assert_eq!(
            book.reserve("b", 0, 1, NonZeroU64::MIN),
            Err(("b", ReservationError::Capacity))
        );
    }
}
