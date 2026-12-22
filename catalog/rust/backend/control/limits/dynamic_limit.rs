//! A concurrency limit whose ceiling can change while permits are held.

use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

/// A dynamic limit must stay positive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroLimit;

impl fmt::Display for ZeroLimit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("dynamic limit must be positive")
    }
}

impl std::error::Error for ZeroLimit {}

/// Token for one admitted unit of work, identified by its issuing limiter and id.
#[derive(Debug)]
pub struct LimitPermit {
    id: u64,
    issuer: Arc<()>,
}

impl LimitPermit {
    /// Returns this permit's id, unique within its issuing limiter.
    #[must_use]
    pub const fn id(&self) -> u64 {
        self.id
    }
}

/// Admits permits up to a limit that callers may raise or lower at runtime.
///
/// Lowering the limit below the active count never revokes held permits:
/// they are grandfathered until released, and new permits stay blocked
/// until the active count drops below the new limit. Permits are released
/// explicitly by token, so a forgotten permit holds its slot until the
/// limiter is dropped. A limiter rejects tokens issued by another
/// limiter. Permit ids are never reused; once they run out, acquisition
/// returns `None`.
///
/// ```
/// use app_components::dynamic_limit::DynamicLimit;
/// let mut limit = DynamicLimit::new(2)?;
/// let first = limit.try_acquire().ok_or("at capacity")?;
/// let second = limit.try_acquire().ok_or("at capacity")?;
/// assert!(limit.try_acquire().is_none());
/// assert_eq!(limit.set_limit(1)?, 2);
/// assert!(limit.release(&first));
/// assert!(limit.try_acquire().is_none());
/// assert!(limit.release(&second));
/// assert!(limit.try_acquire().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct DynamicLimit {
    limit: usize,
    permit_ids: HashSet<u64>,
    next_permit_id: Option<u64>,
    issuer: Arc<()>,
}

impl DynamicLimit {
    /// Creates a limiter admitting at most `limit` active permits.
    ///
    /// # Errors
    /// Returns [`ZeroLimit`] when `limit` is 0.
    pub fn new(limit: usize) -> Result<Self, ZeroLimit> {
        if limit == 0 {
            return Err(ZeroLimit);
        }
        Ok(Self {
            limit,
            permit_ids: HashSet::new(),
            next_permit_id: Some(1),
            issuer: Arc::new(()),
        })
    }

    /// Acquires one permit while active permits are below the limit.
    ///
    /// Returns `None` at or above the limit, or if permit ids run out.
    pub fn try_acquire(&mut self) -> Option<LimitPermit> {
        if self.permit_ids.len() >= self.limit {
            return None;
        }
        let id = self.next_permit_id?;
        self.next_permit_id = id.checked_add(1);
        self.permit_ids.insert(id);
        Some(LimitPermit {
            id,
            issuer: Arc::clone(&self.issuer),
        })
    }

    /// Releases one held permit; false for foreign or already released permits.
    pub fn release(&mut self, permit: &LimitPermit) -> bool {
        Arc::ptr_eq(&self.issuer, &permit.issuer) && self.permit_ids.remove(&permit.id)
    }

    /// Changes the limit and returns the previous limit.
    ///
    /// Held permits above the new limit stay valid until released.
    ///
    /// # Errors
    /// Returns [`ZeroLimit`] when `new_limit` is 0; the limit is unchanged.
    pub fn set_limit(&mut self, new_limit: usize) -> Result<usize, ZeroLimit> {
        if new_limit == 0 {
            return Err(ZeroLimit);
        }
        let old = self.limit;
        self.limit = new_limit;
        Ok(old)
    }

    /// Returns the current limit.
    #[must_use]
    pub const fn limit(&self) -> usize {
        self.limit
    }

    /// Returns how many permits are currently held.
    #[must_use]
    pub fn active(&self) -> usize {
        self.permit_ids.len()
    }

    /// Returns how many more permits can be acquired right now.
    #[must_use]
    pub fn available(&self) -> usize {
        self.limit.saturating_sub(self.permit_ids.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_limits_are_rejected_at_creation_and_update() {
        assert!(matches!(DynamicLimit::new(0), Err(ZeroLimit)));
        let mut limit = DynamicLimit::new(2).expect("positive limit");
        assert_eq!(limit.set_limit(0), Err(ZeroLimit));
        assert_eq!(limit.limit(), 2);
    }

    fn limiter(limit: usize) -> DynamicLimit {
        DynamicLimit::new(limit).expect("positive limit")
    }

    #[test]
    fn acquisition_stops_at_the_limit_and_release_reopens_it() {
        let mut limit = limiter(2);
        let first = limit.try_acquire().expect("slot available");
        let second = limit.try_acquire().expect("slot available");
        assert_ne!(first.id(), second.id());
        assert_eq!(limit.active(), 2);
        assert_eq!(limit.available(), 0);
        assert!(limit.try_acquire().is_none());
        assert!(limit.release(&first));
        assert_eq!(limit.available(), 1);
        let third = limit.try_acquire().expect("slot reopened");
        assert_ne!(third.id(), first.id());
        assert!(limit.release(&second));
        assert!(limit.release(&third));
        assert_eq!(limit.active(), 0);
    }

    #[test]
    fn releasing_twice_cannot_free_a_reacquired_slot() {
        let mut limit = limiter(1);
        let permit = limit.try_acquire().expect("slot available");
        assert!(limit.release(&permit));
        assert!(!limit.release(&permit));

        let next = limit.try_acquire().expect("slot reopened");
        assert!(!limit.release(&permit));
        assert_eq!(limit.active(), 1);
        assert!(limit.try_acquire().is_none());
        assert!(limit.release(&next));
    }

    #[test]
    fn foreign_permit_with_matching_id_cannot_release_a_slot() {
        let mut owner = limiter(1);
        let mut other = limiter(1);
        let owner_permit = owner.try_acquire().expect("owner slot");
        let other_permit = other.try_acquire().expect("other slot");
        assert_eq!(owner_permit.id(), other_permit.id());

        assert!(!other.release(&owner_permit));
        assert_eq!(other.active(), 1);
        assert!(other.try_acquire().is_none());
        assert_eq!(owner.active(), 1);

        assert!(owner.release(&owner_permit));
        assert_eq!(owner.active(), 0);
        assert!(other.release(&other_permit));
        assert_eq!(other.active(), 0);
    }

    #[test]
    fn raising_the_limit_admits_more_permits_immediately() {
        let mut limit = limiter(1);
        let held = limit.try_acquire().expect("slot available");
        assert!(limit.try_acquire().is_none());
        assert_eq!(limit.set_limit(3), Ok(1));
        assert_eq!(limit.limit(), 3);
        assert_eq!(limit.available(), 2);
        assert!(limit.try_acquire().is_some());
        assert!(limit.release(&held));
    }

    #[test]
    fn lowering_below_active_grandfathers_held_permits() {
        let mut limit = limiter(3);
        let first = limit.try_acquire().expect("slot available");
        let second = limit.try_acquire().expect("slot available");
        let third = limit.try_acquire().expect("slot available");
        assert_eq!(limit.set_limit(1), Ok(3));
        assert_eq!(limit.active(), 3);
        assert_eq!(limit.available(), 0);
        assert!(limit.try_acquire().is_none());
        assert!(limit.release(&first));
        assert!(limit.release(&second));
        assert!(limit.try_acquire().is_none());
        assert!(limit.release(&third));
        assert!(limit.try_acquire().is_some());
        assert_eq!(limit.active(), 1);
    }

    #[test]
    fn permit_ids_are_unique_across_release_cycles() {
        let mut limit = limiter(1);
        let mut ids = Vec::new();
        for _ in 0..5 {
            let permit = limit.try_acquire().expect("slot available");
            ids.push(permit.id());
            assert!(limit.release(&permit));
        }
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 5);
    }
}
