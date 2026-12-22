//! Lease-style semaphore permits that expire unless their holder renews them.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// A semaphore must offer at least one permit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroPermits;

impl fmt::Display for ZeroPermits {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("permit count must be positive")
    }
}

impl std::error::Error for ZeroPermits {}

/// Outcome of one [`DistributedSemaphore::try_acquire`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquireOutcome {
    /// A free permit was granted.
    Acquired,
    /// The holder already held a permit; its expiry was refreshed.
    AlreadyHeld,
    /// Every permit is held by someone else.
    Exhausted,
    /// The requested lifetime was zero ticks, so nothing was granted.
    ZeroTtl,
}

/// A fixed number of permits held under expiring leases.
///
/// Each holder holds at most one permit, which keeps admission fair
/// between competing processes modelling permits this way: a holder
/// that needs more concurrency must use distinct holder identities.
/// Permits expire at a caller-supplied tick so a crashed holder cannot
/// block the semaphore forever. Expiry is exclusive of the holder: a
/// permit whose expiry tick has been reached is gone. Expired permits
/// are reaped lazily by every operation that observes a tick.
///
/// ```
/// use app_components::distributed_semaphore::{AcquireOutcome, DistributedSemaphore};
/// let mut semaphore = DistributedSemaphore::new(1)?;
/// assert_eq!(semaphore.try_acquire("worker-a", 0, 50), AcquireOutcome::Acquired);
/// assert_eq!(semaphore.try_acquire("worker-b", 10, 50), AcquireOutcome::Exhausted);
/// assert_eq!(semaphore.try_acquire("worker-b", 50, 50), AcquireOutcome::Acquired);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct DistributedSemaphore<H: Eq + Hash> {
    permits: usize,
    holders: HashMap<H, u64>,
}

impl<H: Eq + Hash> DistributedSemaphore<H> {
    /// Creates a semaphore offering `permits` permits.
    ///
    /// # Errors
    /// Returns [`ZeroPermits`] when `permits` is zero.
    pub fn new(permits: usize) -> Result<Self, ZeroPermits> {
        if permits == 0 {
            return Err(ZeroPermits);
        }
        Ok(Self {
            permits,
            holders: HashMap::new(),
        })
    }

    /// Tries to grant `holder` a permit lasting `ttl_ticks` from `now_tick`.
    ///
    /// Expired permits are reaped first. Acquiring again while holding
    /// refreshes the expiry and reports [`AcquireOutcome::AlreadyHeld`]
    /// instead of consuming a second permit.
    pub fn try_acquire(&mut self, holder: H, now_tick: u64, ttl_ticks: u64) -> AcquireOutcome {
        self.reap(now_tick);
        if ttl_ticks == 0 {
            return AcquireOutcome::ZeroTtl;
        }
        let expiry_tick = now_tick.saturating_add(ttl_ticks);
        if let Some(held) = self.holders.get_mut(&holder) {
            *held = expiry_tick;
            return AcquireOutcome::AlreadyHeld;
        }
        if self.holders.len() >= self.permits {
            return AcquireOutcome::Exhausted;
        }
        self.holders.insert(holder, expiry_tick);
        AcquireOutcome::Acquired
    }

    /// Releases `holder`'s permit, returning whether one was held.
    pub fn release(&mut self, holder: &H) -> bool {
        self.holders.remove(holder).is_some()
    }

    /// Extends a live permit to `now_tick + ttl_ticks`.
    ///
    /// Returns `false` without granting anything when the holder holds
    /// no live permit or `ttl_ticks` is zero; an expired permit is
    /// removed rather than revived.
    pub fn renew(&mut self, holder: &H, now_tick: u64, ttl_ticks: u64) -> bool {
        self.reap(now_tick);
        if ttl_ticks == 0 {
            return false;
        }
        let Some(expiry_tick) = self.holders.get_mut(holder) else {
            return false;
        };
        *expiry_tick = now_tick.saturating_add(ttl_ticks);
        true
    }

    /// Reaps permits expired at `now_tick`; returns how many were removed.
    pub fn reap(&mut self, now_tick: u64) -> usize {
        let before = self.holders.len();
        self.holders
            .retain(|_, expiry_tick| *expiry_tick > now_tick);
        before.saturating_sub(self.holders.len())
    }

    /// Returns free permits at `now_tick`, reaping expired ones first.
    pub fn available(&mut self, now_tick: u64) -> usize {
        self.reap(now_tick);
        self.permits.saturating_sub(self.holders.len())
    }

    /// Returns the holders left by the most recent reap, in no set order.
    #[must_use]
    pub fn holders(&self) -> Vec<&H> {
        self.holders.keys().collect()
    }

    /// Returns the total number of permits this semaphore offers.
    #[must_use]
    pub const fn permits(&self) -> usize {
        self.permits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_permits_and_zero_ttl_grant_nothing() -> Result<(), ZeroPermits> {
        assert_eq!(
            DistributedSemaphore::<&str>::new(0).err(),
            Some(ZeroPermits)
        );
        let mut semaphore = DistributedSemaphore::new(1)?;
        assert_eq!(semaphore.try_acquire("a", 0, 0), AcquireOutcome::ZeroTtl);
        assert_eq!(semaphore.holders().len(), 0);
        assert_eq!(semaphore.available(0), 1);
        Ok(())
    }

    #[test]
    fn permits_exhaust_and_free_on_release() -> Result<(), ZeroPermits> {
        let mut semaphore = DistributedSemaphore::new(2)?;
        assert_eq!(semaphore.try_acquire("a", 0, 100), AcquireOutcome::Acquired);
        assert_eq!(semaphore.try_acquire("b", 0, 100), AcquireOutcome::Acquired);
        assert_eq!(
            semaphore.try_acquire("c", 0, 100),
            AcquireOutcome::Exhausted
        );
        assert!(semaphore.release(&"a"));
        assert!(!semaphore.release(&"a"));
        assert_eq!(semaphore.try_acquire("c", 0, 100), AcquireOutcome::Acquired);
        Ok(())
    }

    #[test]
    fn reacquiring_refreshes_instead_of_consuming_a_second_permit() -> Result<(), ZeroPermits> {
        let mut semaphore = DistributedSemaphore::new(1)?;
        assert_eq!(semaphore.try_acquire("a", 0, 10), AcquireOutcome::Acquired);
        assert_eq!(
            semaphore.try_acquire("a", 5, 10),
            AcquireOutcome::AlreadyHeld
        );
        // Refreshed expiry is 15, so the permit survives tick 10.
        assert_eq!(semaphore.available(10), 0);
        assert_eq!(semaphore.available(15), 1);
        Ok(())
    }

    #[test]
    fn expiry_at_the_expiry_tick_frees_the_permit() -> Result<(), ZeroPermits> {
        let mut semaphore = DistributedSemaphore::new(1)?;
        assert_eq!(semaphore.try_acquire("a", 10, 5), AcquireOutcome::Acquired);
        assert_eq!(semaphore.available(14), 0);
        assert_eq!(semaphore.reap(15), 1);
        assert_eq!(semaphore.holders().len(), 0);
        assert_eq!(semaphore.try_acquire("b", 15, 5), AcquireOutcome::Acquired);
        Ok(())
    }

    #[test]
    fn renew_needs_a_live_permit_and_a_positive_ttl() -> Result<(), ZeroPermits> {
        let mut semaphore = DistributedSemaphore::new(1)?;
        assert!(!semaphore.renew(&"a", 0, 10));
        assert_eq!(semaphore.try_acquire("a", 0, 10), AcquireOutcome::Acquired);
        assert!(!semaphore.renew(&"a", 5, 0));
        assert!(semaphore.renew(&"a", 5, 10));
        assert_eq!(semaphore.available(14), 0);
        assert!(!semaphore.renew(&"a", 15, 10));
        assert_eq!(semaphore.holders().len(), 0);
        Ok(())
    }

    #[test]
    fn saturated_expiry_never_wraps_into_the_past() -> Result<(), ZeroPermits> {
        let mut semaphore = DistributedSemaphore::new(1)?;
        assert_eq!(
            semaphore.try_acquire("a", u64::MAX.saturating_sub(1), u64::MAX),
            AcquireOutcome::Acquired
        );
        assert_eq!(semaphore.available(u64::MAX.saturating_sub(1)), 0);
        assert_eq!(semaphore.permits(), 1);
        Ok(())
    }
}
