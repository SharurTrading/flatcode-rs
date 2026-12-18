//! A time-to-live deadline evaluated against explicit timestamps.

use std::fmt;

/// Invalid expiration time configuration or query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpiryError {
    /// The deadline cannot be represented as a timestamp.
    DeadlineOverflow,
    /// The supplied time precedes creation.
    TimeBeforeCreation,
}

impl fmt::Display for ExpiryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeadlineOverflow => formatter.write_str("expiry deadline is out of range"),
            Self::TimeBeforeCreation => formatter.write_str("expiry query predates creation"),
        }
    }
}

impl std::error::Error for ExpiryError {}

/// An immutable creation timestamp and expiration deadline.
///
/// Each query uses a timestamp from the same clock and unit as creation.
/// Queries are independent and may be made in any order after creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expiry {
    created_at: u64,
    expires_at: u64,
}

impl Expiry {
    /// Creates a deadline by adding a time-to-live to the creation timestamp.
    /// A zero time-to-live expires immediately.
    ///
    /// # Errors
    ///
    /// Returns an error if the sum exceeds `u64::MAX`.
    pub fn new(created_at: u64, ttl_ticks: u64) -> Result<Self, ExpiryError> {
        let expires_at = created_at
            .checked_add(ttl_ticks)
            .ok_or(ExpiryError::DeadlineOverflow)?;
        Ok(Self {
            created_at,
            expires_at,
        })
    }

    /// Returns the deadline as an absolute timestamp.
    #[must_use]
    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }

    /// Returns the remaining lifetime in ticks, or zero if expired.
    ///
    /// # Errors
    ///
    /// Returns an error if the supplied timestamp precedes creation.
    pub fn remaining_ticks(&self, now_tick: u64) -> Result<u64, ExpiryError> {
        if now_tick < self.created_at {
            return Err(ExpiryError::TimeBeforeCreation);
        }
        Ok(self.expires_at.saturating_sub(now_tick))
    }

    /// Returns whether the supplied timestamp is at or beyond the deadline.
    ///
    /// # Errors
    ///
    /// Returns an error if the supplied timestamp precedes creation.
    pub fn is_expired(&self, now_tick: u64) -> Result<bool, ExpiryError> {
        self.remaining_ticks(now_tick)
            .map(|remaining_ticks| remaining_ticks == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_remaining_time_and_expiration_at_deadline() {
        let expiry = Expiry::new(10, 20).expect("deadline fits in tick range");
        assert_eq!(expiry.expires_at(), 30);
        assert_eq!(
            expiry.remaining_ticks(9),
            Err(ExpiryError::TimeBeforeCreation)
        );
        assert_eq!(expiry.is_expired(9), Err(ExpiryError::TimeBeforeCreation));
        assert_eq!(expiry.remaining_ticks(10), Ok(20));
        assert_eq!(expiry.remaining_ticks(29), Ok(1));
        assert_eq!(expiry.is_expired(29), Ok(false));
        assert_eq!(expiry.is_expired(30), Ok(true));
        assert_eq!(expiry.remaining_ticks(31), Ok(0));
        assert_eq!(expiry.is_expired(31), Ok(true));
        assert_eq!(expiry.remaining_ticks(10), Ok(20));
    }

    #[test]
    fn zero_duration_expires_immediately() {
        let immediate = Expiry::new(10, 0).expect("deadline fits in tick range");
        assert_eq!(immediate.is_expired(10), Ok(true));
        assert_eq!(immediate.remaining_ticks(10), Ok(0));
    }

    #[test]
    fn maximum_deadline_is_valid_but_overflow_is_rejected() {
        let max = Expiry::new(1, 0xffff_ffff_ffff_fffe).expect("deadline fits in tick range");
        assert_eq!(max.expires_at(), u64::MAX);
        assert_eq!(max.is_expired(u64::MAX), Ok(true));
        assert_eq!(Expiry::new(u64::MAX, 1), Err(ExpiryError::DeadlineOverflow));
    }
}
