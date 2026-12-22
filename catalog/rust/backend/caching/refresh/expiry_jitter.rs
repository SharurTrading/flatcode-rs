//! Time-to-live with caller-randomized early expiry to spread refreshes.

use std::fmt;

/// Why a jittered time-to-live was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JitteredTtlError {
    /// The time-to-live was zero.
    ZeroTtl,
    /// The maximum jitter must stay below the time-to-live, so an expiry
    /// tick is always after the tick it was computed from.
    JitterNotBelowTtl {
        /// Configured time-to-live in ticks.
        ttl_ticks: u64,
        /// Rejected maximum jitter in ticks.
        max_jitter_ticks: u64,
    },
}

impl fmt::Display for JitteredTtlError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroTtl => formatter.write_str("time-to-live must be positive"),
            Self::JitterNotBelowTtl {
                ttl_ticks,
                max_jitter_ticks,
            } => write!(
                formatter,
                "max jitter {max_jitter_ticks} must be below time-to-live {ttl_ticks}"
            ),
        }
    }
}

impl std::error::Error for JitteredTtlError {}

/// A time-to-live shortened by a caller-supplied random amount.
///
/// Entries created together with one fixed time-to-live also expire
/// together, so many callers refresh at once and stampede the backing
/// store. Subtracting up to `max_jitter_ticks` from each entry's lifetime
/// spreads those expiries. The caller supplies the randomness, which
/// keeps expiry computation deterministic and replayable in tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JitteredTtl {
    ttl_ticks: u64,
    max_jitter_ticks: u64,
}

impl JitteredTtl {
    /// Creates a jittered time-to-live.
    ///
    /// # Errors
    /// Returns [`JitteredTtlError::ZeroTtl`] when `ttl_ticks` is zero and
    /// [`JitteredTtlError::JitterNotBelowTtl`] when `max_jitter_ticks`
    /// reaches or exceeds `ttl_ticks`.
    pub fn new(ttl_ticks: u64, max_jitter_ticks: u64) -> Result<Self, JitteredTtlError> {
        if ttl_ticks == 0 {
            return Err(JitteredTtlError::ZeroTtl);
        }
        if max_jitter_ticks >= ttl_ticks {
            return Err(JitteredTtlError::JitterNotBelowTtl {
                ttl_ticks,
                max_jitter_ticks,
            });
        }
        Ok(Self {
            ttl_ticks,
            max_jitter_ticks,
        })
    }

    /// Returns the unjittered time-to-live in ticks.
    #[must_use]
    pub fn ttl_ticks(&self) -> u64 {
        self.ttl_ticks
    }

    /// Returns the largest amount an expiry can be brought forward.
    #[must_use]
    pub fn max_jitter_ticks(&self) -> u64 {
        self.max_jitter_ticks
    }

    /// Returns the expiry tick for an entry created at `now_tick`.
    ///
    /// The result is `now_tick + ttl_ticks - jitter`, where `jitter` is
    /// `random % (max_jitter_ticks + 1)`, computed with saturating
    /// arithmetic. With zero maximum jitter the result is exact. Because
    /// jitter stays below the time-to-live, the lifetime is at least one
    /// tick unless `now_tick + ttl_ticks` saturates at `u64::MAX`.
    #[must_use]
    pub fn expiry_tick(&self, now_tick: u64, random: u64) -> u64 {
        let jitter = if self.max_jitter_ticks == 0 {
            0
        } else {
            random
                .checked_rem(self.max_jitter_ticks.saturating_add(1))
                .unwrap_or(0)
        };
        let lifetime = self.ttl_ticks.saturating_sub(jitter);
        now_tick.saturating_add(lifetime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_ttl_is_rejected() {
        assert_eq!(JitteredTtl::new(0, 0), Err(JitteredTtlError::ZeroTtl));
        assert!(JitteredTtlError::ZeroTtl.to_string().contains("positive"));
    }

    #[test]
    fn jitter_reaching_ttl_is_rejected() {
        assert_eq!(
            JitteredTtl::new(10, 10),
            Err(JitteredTtlError::JitterNotBelowTtl {
                ttl_ticks: 10,
                max_jitter_ticks: 10,
            })
        );
        assert!(matches!(
            JitteredTtl::new(10, 11),
            Err(JitteredTtlError::JitterNotBelowTtl { .. })
        ));
    }

    #[test]
    fn zero_jitter_expires_exactly_at_ttl() {
        let ttl = JitteredTtl::new(30, 0).expect("valid ttl");
        assert_eq!(ttl.expiry_tick(100, 0), 130);
        assert_eq!(ttl.expiry_tick(100, u64::MAX), 130);
        assert_eq!(ttl.ttl_ticks(), 30);
        assert_eq!(ttl.max_jitter_ticks(), 0);
    }

    #[test]
    fn jitter_shortens_lifetime_within_the_bound() {
        let ttl = JitteredTtl::new(30, 9).expect("valid ttl");
        // random % 10 selects the jitter directly for small inputs.
        assert_eq!(ttl.expiry_tick(100, 0), 130);
        assert_eq!(ttl.expiry_tick(100, 9), 121);
        assert_eq!(ttl.expiry_tick(100, 19), 121);
        assert_eq!(ttl.expiry_tick(100, 25), 125);
    }

    #[test]
    fn expiry_always_stays_after_now_without_saturation() {
        let ttl = JitteredTtl::new(5, 4).expect("valid ttl");
        for random in [0, 1, 4, 5, 999, u64::MAX] {
            let expiry = ttl.expiry_tick(42, random);
            assert!((43..=47).contains(&expiry), "expiry {expiry}");
        }
    }

    #[test]
    fn expiry_saturates_instead_of_wrapping() {
        let ttl = JitteredTtl::new(30, 9).expect("valid ttl");
        assert_eq!(ttl.expiry_tick(u64::MAX - 5, 0), u64::MAX);
        assert_eq!(ttl.expiry_tick(u64::MAX, 9), u64::MAX);
    }
}
