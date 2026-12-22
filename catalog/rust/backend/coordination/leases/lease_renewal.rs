//! Lease expiry and renewal timing with caller-supplied ticks.

use std::fmt;

/// Invalid lease renewal configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseRenewalConfigError {
    /// Duration must be positive.
    ZeroDuration,
    /// The renewal lead time must be shorter than the duration.
    RenewBeforeNotBelowDuration,
}

impl fmt::Display for LeaseRenewalConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDuration => formatter.write_str("lease duration must be positive"),
            Self::RenewBeforeNotBelowDuration => {
                formatter.write_str("renewal lead time must be below the lease duration")
            }
        }
    }
}

impl std::error::Error for LeaseRenewalConfigError {}

/// The lease has expired, so it can no longer be renewed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaseExpired;

impl fmt::Display for LeaseExpired {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("lease has expired")
    }
}

impl std::error::Error for LeaseExpired {}

/// Where a lease stands at a given tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseState {
    /// The lease is valid and renewal is not yet due.
    Active,
    /// The lease is valid but inside its renewal lead time.
    RenewalDue,
    /// The expiry tick has been reached.
    Expired,
}

/// Tracks one lease period and when to renew it.
///
/// Renewal extends from the previous expiry rather than from the renewal
/// tick, so renewing early loses no time. Renew once per period: a second
/// renewal inside the same period would stack another full period. Ticks
/// come from the caller's clock; expiry arithmetic saturates at the largest
/// tick instead of wrapping.
///
/// ```
/// use app_components::lease_renewal::{LeaseRenewal, LeaseState};
/// let mut lease = LeaseRenewal::new(0, 100, 10)?;
/// assert_eq!(lease.state(89), LeaseState::Active);
/// assert_eq!(lease.state(90), LeaseState::RenewalDue);
/// assert_eq!(lease.renew(95)?, 200);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaseRenewal {
    granted_at_tick: u64,
    duration_ticks: u64,
    renew_before_ticks: u64,
}

impl LeaseRenewal {
    /// Creates a lease granted at `granted_at_tick`.
    ///
    /// # Errors
    /// Returns an error if the duration is zero or the renewal lead time
    /// is not below the duration.
    pub fn new(
        granted_at_tick: u64,
        duration_ticks: u64,
        renew_before_ticks: u64,
    ) -> Result<Self, LeaseRenewalConfigError> {
        if duration_ticks == 0 {
            return Err(LeaseRenewalConfigError::ZeroDuration);
        }
        if renew_before_ticks >= duration_ticks {
            return Err(LeaseRenewalConfigError::RenewBeforeNotBelowDuration);
        }
        Ok(Self {
            granted_at_tick,
            duration_ticks,
            renew_before_ticks,
        })
    }

    /// Returns the tick at which the lease expires, saturating on overflow.
    #[must_use]
    pub const fn expiry_tick(&self) -> u64 {
        self.granted_at_tick.saturating_add(self.duration_ticks)
    }

    /// Returns the tick from which renewal is due.
    #[must_use]
    pub const fn renewal_due_tick(&self) -> u64 {
        self.expiry_tick().saturating_sub(self.renew_before_ticks)
    }

    /// Reports the lease state at `now_tick`.
    #[must_use]
    pub const fn state(&self, now_tick: u64) -> LeaseState {
        if now_tick >= self.expiry_tick() {
            LeaseState::Expired
        } else if now_tick >= self.renewal_due_tick() {
            LeaseState::RenewalDue
        } else {
            LeaseState::Active
        }
    }

    /// Extends the lease by one period from its current expiry.
    ///
    /// # Errors
    /// Returns [`LeaseExpired`] without changing the lease once `now_tick`
    /// reaches the expiry tick.
    pub fn renew(&mut self, now_tick: u64) -> Result<u64, LeaseExpired> {
        if now_tick >= self.expiry_tick() {
            return Err(LeaseExpired);
        }
        self.granted_at_tick = self.granted_at_tick.saturating_add(self.duration_ticks);
        Ok(self.expiry_tick())
    }

    /// Returns the ticks left before expiry, or zero once expired.
    #[must_use]
    pub const fn remaining_ticks(&self, now_tick: u64) -> u64 {
        self.expiry_tick().saturating_sub(now_tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_duration_and_excessive_lead_time() {
        assert_eq!(
            LeaseRenewal::new(0, 0, 0),
            Err(LeaseRenewalConfigError::ZeroDuration)
        );
        assert_eq!(
            LeaseRenewal::new(0, 100, 100),
            Err(LeaseRenewalConfigError::RenewBeforeNotBelowDuration)
        );
        assert_eq!(
            LeaseRenewal::new(0, 100, 101),
            Err(LeaseRenewalConfigError::RenewBeforeNotBelowDuration)
        );
        assert!(LeaseRenewal::new(0, 100, 99).is_ok());
        assert!(LeaseRenewal::new(0, 100, 0).is_ok());
    }

    #[test]
    fn expiry_and_renewal_due_ticks_follow_the_period() {
        let lease = LeaseRenewal::new(50, 100, 10).expect("valid config");
        assert_eq!(lease.expiry_tick(), 150);
        assert_eq!(lease.renewal_due_tick(), 140);
        assert_eq!(lease.remaining_ticks(70), 80);
        assert_eq!(lease.remaining_ticks(200), 0);
    }

    #[test]
    fn state_crosses_each_boundary_at_its_tick() {
        let lease = LeaseRenewal::new(0, 100, 10).expect("valid config");
        assert_eq!(lease.state(0), LeaseState::Active);
        assert_eq!(lease.state(89), LeaseState::Active);
        assert_eq!(lease.state(90), LeaseState::RenewalDue);
        assert_eq!(lease.state(99), LeaseState::RenewalDue);
        assert_eq!(lease.state(100), LeaseState::Expired);
    }

    #[test]
    fn early_renewal_extends_from_the_old_expiry() {
        let mut lease = LeaseRenewal::new(0, 100, 10).expect("valid config");
        assert_eq!(lease.renew(10), Ok(200));
        assert_eq!(lease.expiry_tick(), 200);
        assert_eq!(lease.renewal_due_tick(), 190);
        assert_eq!(lease.state(150), LeaseState::Active);
        assert_eq!(lease.renew(199), Ok(300));
    }

    #[test]
    fn expired_lease_cannot_renew() {
        let mut lease = LeaseRenewal::new(0, 100, 10).expect("valid config");
        assert_eq!(lease.renew(100), Err(LeaseExpired));
        assert_eq!(lease.renew(500), Err(LeaseExpired));
        assert_eq!(lease.expiry_tick(), 100);
    }

    #[test]
    fn expiry_saturates_instead_of_wrapping() {
        let mut lease = LeaseRenewal::new(u64::MAX, 10, 1).expect("valid config");
        assert_eq!(lease.expiry_tick(), u64::MAX);
        assert_eq!(lease.state(u64::MAX), LeaseState::Expired);
        assert_eq!(lease.renew(u64::MAX), Err(LeaseExpired));
    }
}
