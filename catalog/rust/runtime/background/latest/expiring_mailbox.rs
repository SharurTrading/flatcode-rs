//! Single-slot mailbox whose value expires after a caller-supplied TTL.

use std::fmt;

/// A mailbox TTL must span at least one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroTtl;

impl fmt::Display for ZeroTtl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("mailbox ttl must be positive")
    }
}

impl std::error::Error for ZeroTtl {}

/// Holds at most one value, valid while its age is below the TTL.
///
/// A value stored at tick `t` is valid while `now - t < ttl`, so it
/// expires exactly when its age reaches the TTL. Expired values are
/// dropped lazily by the mutable operations.
#[derive(Debug)]
pub struct ExpiringMailbox<T> {
    ttl_ticks: u64,
    entry: Option<(T, u64)>,
}

impl<T> ExpiringMailbox<T> {
    /// Creates an empty mailbox with a positive time-to-live in ticks.
    ///
    /// # Errors
    /// Returns an error if `ttl_ticks` is zero.
    pub fn new(ttl_ticks: u64) -> Result<Self, ZeroTtl> {
        if ttl_ticks == 0 {
            return Err(ZeroTtl);
        }
        Ok(Self {
            ttl_ticks,
            entry: None,
        })
    }

    /// Stores a value at `now_tick`, returning the replaced value.
    ///
    /// The replaced value is returned only if it was still valid at
    /// `now_tick`; an expired replaced value is dropped.
    pub fn put(&mut self, value: T, now_tick: u64) -> Option<T> {
        let replaced = self.entry.replace((value, now_tick));
        match replaced {
            Some((old_value, stored_at)) if self.is_valid_at(stored_at, now_tick) => {
                Some(old_value)
            }
            _ => None,
        }
    }

    /// Removes and returns the value if it is still valid at `now_tick`.
    ///
    /// An expired value is dropped and reported as `None`.
    pub fn take(&mut self, now_tick: u64) -> Option<T> {
        let (value, stored_at) = self.entry.take()?;
        if self.is_valid_at(stored_at, now_tick) {
            Some(value)
        } else {
            None
        }
    }

    /// Borrows the value if it is still valid at `now_tick`.
    ///
    /// Takes `&mut self` because looking at an expired value purges it.
    pub fn peek(&mut self, now_tick: u64) -> Option<&T> {
        self.purge_expired(now_tick);
        self.entry.as_ref().map(|(value, _)| value)
    }

    /// Returns the stored value's age when it is valid at `now_tick`.
    ///
    /// Reads through `&self`, so an expired value is reported as
    /// absent here but stays stored until a mutable operation purges it.
    #[must_use]
    pub fn age_ticks(&self, now_tick: u64) -> Option<u64> {
        let (_, stored_at) = self.entry.as_ref()?;
        if self.is_valid_at(*stored_at, now_tick) {
            Some(now_tick.saturating_sub(*stored_at))
        } else {
            None
        }
    }

    /// Returns whether no valid value is stored at `now_tick`.
    ///
    /// Purges an expired value as a side effect.
    #[must_use]
    pub fn is_empty(&mut self, now_tick: u64) -> bool {
        self.purge_expired(now_tick);
        self.entry.is_none()
    }

    fn purge_expired(&mut self, now_tick: u64) {
        let expired = self
            .entry
            .as_ref()
            .is_some_and(|(_, stored_at)| !self.is_valid_at(*stored_at, now_tick));
        if expired {
            self.entry = None;
        }
    }

    fn is_valid_at(&self, stored_at: u64, now_tick: u64) -> bool {
        now_tick.saturating_sub(stored_at) < self.ttl_ticks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_ttl() {
        assert!(matches!(ExpiringMailbox::<u32>::new(0), Err(ZeroTtl)));
        assert!(ExpiringMailbox::<u32>::new(1).is_ok());
    }

    #[test]
    fn value_is_valid_until_exactly_the_ttl() {
        let mut mailbox = ExpiringMailbox::new(5).expect("positive ttl");
        assert_eq!(mailbox.put("ready", 10), None);
        assert_eq!(mailbox.peek(10), Some(&"ready"));
        assert_eq!(mailbox.peek(14), Some(&"ready"));
        assert_eq!(mailbox.peek(15), None);
        assert_eq!(mailbox.take(15), None);
    }

    #[test]
    fn take_returns_valid_value_and_empties_the_mailbox() {
        let mut mailbox = ExpiringMailbox::new(5).expect("positive ttl");
        assert_eq!(mailbox.put(String::from("job"), 0), None);
        assert_eq!(mailbox.take(4), Some(String::from("job")));
        assert_eq!(mailbox.take(4), None);
        assert!(mailbox.is_empty(4));
    }

    #[test]
    fn put_returns_replaced_value_only_while_valid() {
        let mut mailbox = ExpiringMailbox::new(5).expect("positive ttl");
        assert_eq!(mailbox.put("first", 10), None);
        assert_eq!(mailbox.put("second", 14), Some("first"));
        assert_eq!(mailbox.put("third", 19), None);
        assert_eq!(mailbox.peek(19), Some(&"third"));
        assert_eq!(mailbox.age_ticks(19), Some(0));
    }

    #[test]
    fn peek_purges_an_expired_value() {
        let mut mailbox = ExpiringMailbox::new(5).expect("positive ttl");
        assert_eq!(mailbox.put("stale", 0), None);
        assert_eq!(mailbox.peek(9), None);
        assert_eq!(mailbox.put("fresh", 9), None);
        assert_eq!(mailbox.peek(9), Some(&"fresh"));
    }

    #[test]
    fn age_ticks_reports_only_valid_values_without_purging() {
        let mut mailbox = ExpiringMailbox::new(5).expect("positive ttl");
        assert_eq!(mailbox.age_ticks(10), None);
        assert_eq!(mailbox.put("x", 10), None);
        assert_eq!(mailbox.age_ticks(13), Some(3));
        assert_eq!(mailbox.age_ticks(15), None);
        // The expired value remains stored until a mutable purge.
        assert_eq!(mailbox.put("y", 20), None);
        assert_eq!(mailbox.age_ticks(20), Some(0));
    }

    #[test]
    fn is_empty_purges_expired_values() {
        let mut mailbox = ExpiringMailbox::new(3).expect("positive ttl");
        assert!(mailbox.is_empty(0));
        assert_eq!(mailbox.put(1, 0), None);
        assert!(!mailbox.is_empty(2));
        assert!(mailbox.is_empty(3));
        assert_eq!(mailbox.put(2, 3), None);
        assert_eq!(mailbox.take(3), Some(2));
    }
}
