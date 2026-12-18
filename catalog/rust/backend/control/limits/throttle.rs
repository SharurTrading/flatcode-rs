//! Leading-edge throttling using injected clock ticks.

use std::fmt;

/// An admission decision from a throttle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrottleDecision {
    /// The current event is admitted.
    Allowed,
    /// The event is too close to the last admission.
    Throttled {
        /// Ticks remaining before another event can be admitted.
        retry_after_ticks: u64,
    },
}

/// Invalid throttle configuration or time input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrottleError {
    /// The minimum interval must be positive.
    ZeroInterval,
    /// The supplied time precedes the last observed time.
    ClockMovedBackward,
}

impl fmt::Display for ThrottleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroInterval => formatter.write_str("throttle interval must be positive"),
            Self::ClockMovedBackward => formatter.write_str("throttle clock moved backward"),
        }
    }
}

impl std::error::Error for ThrottleError {}

#[derive(Debug)]
struct Admission {
    last_observed_tick: u64,
    admitted_at: u64,
}

/// Admits events separated by at least the configured interval.
///
/// The first event is admitted immediately. Rejected events are dropped by
/// the caller; the throttle neither queues events nor schedules a later one.
/// All timestamps must come from one monotonic tick clock.
///
/// ```
/// use app_components::throttle::{Throttle, ThrottleDecision};
/// let mut throttle = Throttle::new(10)?;
/// assert_eq!(throttle.try_acquire(5)?, ThrottleDecision::Allowed);
/// assert_eq!(throttle.try_acquire(10)?, ThrottleDecision::Throttled { retry_after_ticks: 5 });
/// assert_eq!(throttle.try_acquire(15)?, ThrottleDecision::Allowed);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct Throttle {
    interval_ticks: u64,
    admission: Option<Admission>,
}

impl Throttle {
    /// Creates a throttle with a positive minimum interval.
    ///
    /// # Errors
    /// Returns an error if the interval is zero.
    pub fn new(interval_ticks: u64) -> Result<Self, ThrottleError> {
        if interval_ticks == 0 {
            return Err(ThrottleError::ZeroInterval);
        }
        Ok(Self {
            interval_ticks,
            admission: None,
        })
    }

    /// Returns an admission decision at the supplied time.
    ///
    /// Denied events advance the observed time but leave the last admission
    /// unchanged. At the exact interval boundary an event is allowed. Retry
    /// delays remain relative, even when the next admissible timestamp is
    /// beyond `u64::MAX`.
    ///
    /// # Errors
    /// Returns an error without changing state if time regresses.
    pub fn try_acquire(&mut self, now_tick: u64) -> Result<ThrottleDecision, ThrottleError> {
        if let Some(admission) = &mut self.admission {
            if now_tick < admission.last_observed_tick {
                return Err(ThrottleError::ClockMovedBackward);
            }
            admission.last_observed_tick = now_tick;
            let elapsed_ticks = now_tick.saturating_sub(admission.admitted_at);
            if elapsed_ticks < self.interval_ticks {
                return Ok(ThrottleDecision::Throttled {
                    retry_after_ticks: self.interval_ticks.saturating_sub(elapsed_ticks),
                });
            }
        }
        self.admission = Some(Admission {
            last_observed_tick: now_tick,
            admitted_at: now_tick,
        });
        Ok(ThrottleDecision::Allowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_interval() {
        assert!(matches!(Throttle::new(0), Err(ThrottleError::ZeroInterval)));
    }

    #[test]
    fn admits_only_after_interval_and_rejects_reversed_clock() {
        let mut throttle = Throttle::new(10).expect("positive throttle interval");
        assert_eq!(throttle.try_acquire(3), Ok(ThrottleDecision::Allowed));
        assert_eq!(
            throttle.try_acquire(3),
            Ok(ThrottleDecision::Throttled {
                retry_after_ticks: 10
            })
        );
        assert_eq!(
            throttle.try_acquire(12),
            Ok(ThrottleDecision::Throttled {
                retry_after_ticks: 1
            })
        );
        assert_eq!(
            throttle.try_acquire(11),
            Err(ThrottleError::ClockMovedBackward)
        );
        assert_eq!(throttle.try_acquire(13), Ok(ThrottleDecision::Allowed));
        assert_eq!(
            throttle.try_acquire(14),
            Ok(ThrottleDecision::Throttled {
                retry_after_ticks: 9
            })
        );
        assert_eq!(throttle.try_acquire(60), Ok(ThrottleDecision::Allowed));
        assert_eq!(
            throttle.try_acquire(60),
            Ok(ThrottleDecision::Throttled {
                retry_after_ticks: 10
            })
        );
        assert_eq!(throttle.try_acquire(70), Ok(ThrottleDecision::Allowed));
    }

    #[test]
    fn supports_maximum_interval_without_overflow() {
        let mut largest = Throttle::new(u64::MAX).expect("positive throttle interval");
        assert_eq!(largest.try_acquire(0), Ok(ThrottleDecision::Allowed));
        assert_eq!(largest.try_acquire(u64::MAX), Ok(ThrottleDecision::Allowed));
        assert_eq!(
            largest.try_acquire(u64::MAX),
            Ok(ThrottleDecision::Throttled {
                retry_after_ticks: u64::MAX
            })
        );
    }
}
