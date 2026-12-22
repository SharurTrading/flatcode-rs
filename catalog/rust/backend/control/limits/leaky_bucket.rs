//! Leaky bucket admission shaping with caller-supplied ticks.

use std::fmt;

/// Invalid leaky bucket configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakyBucketConfigError {
    /// Capacity must be positive.
    ZeroCapacity,
    /// Leak rate must be positive.
    ZeroLeak,
}

impl fmt::Display for LeakyBucketConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("leaky bucket capacity must be positive"),
            Self::ZeroLeak => formatter.write_str("leak rate must be positive"),
        }
    }
}

impl std::error::Error for LeakyBucketConfigError {}

/// A leaky bucket operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakyBucketError {
    /// The supplied tick precedes the last observed tick.
    ClockMovedBackward {
        /// Last tick the bucket observed.
        last_tick: u64,
        /// Tick supplied by the caller.
        now_tick: u64,
    },
    /// The admission can never fit in this bucket.
    UnitsExceedCapacity {
        /// Units the caller requested.
        units: u64,
        /// Bucket capacity in units.
        capacity_units: u64,
    },
}

impl fmt::Display for LeakyBucketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClockMovedBackward { .. } => {
                formatter.write_str("leaky bucket clock moved backward")
            }
            Self::UnitsExceedCapacity { .. } => {
                formatter.write_str("units exceed leaky bucket capacity")
            }
        }
    }
}

impl std::error::Error for LeakyBucketError {}

/// A bucket that drains at a fixed rate and starts empty.
///
/// Admitted units raise the level; the level drains lazily as operations
/// observe later ticks from the caller's nondecreasing clock. Admission
/// returns the tick at which the bucket will have fully drained the new
/// level, which callers can use as a departure or spacing time.
///
/// ```
/// use app_components::leaky_bucket::LeakyBucket;
/// let mut bucket = LeakyBucket::new(10, 2, 0)?;
/// assert_eq!(bucket.try_admit(10, 0)?, Some(5));
/// assert_eq!(bucket.try_admit(1, 0)?, None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeakyBucket {
    capacity_units: u64,
    leak_units_per_tick: u64,
    level_units: u64,
    last_tick: u64,
}

impl LeakyBucket {
    /// Creates an empty bucket at `now_tick`.
    ///
    /// # Errors
    /// Returns an error if capacity or leak rate is zero.
    pub fn new(
        capacity_units: u64,
        leak_units_per_tick: u64,
        now_tick: u64,
    ) -> Result<Self, LeakyBucketConfigError> {
        if capacity_units == 0 {
            return Err(LeakyBucketConfigError::ZeroCapacity);
        }
        if leak_units_per_tick == 0 {
            return Err(LeakyBucketConfigError::ZeroLeak);
        }
        Ok(Self {
            capacity_units,
            leak_units_per_tick,
            level_units: 0,
            last_tick: now_tick,
        })
    }

    /// Drains up to `now_tick`, then admits `units` if they fit.
    ///
    /// Draining advances the observed tick even when admission is denied,
    /// so a denied call still accounts for elapsed time. On admission the
    /// returned departure tick is when the raised level finishes draining.
    /// Admitting zero units always succeeds and reports the departure tick
    /// of the current level, which is `now_tick` when empty.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved backward
    /// or `units` exceeds capacity.
    pub fn try_admit(
        &mut self,
        units: u64,
        now_tick: u64,
    ) -> Result<Option<u64>, LeakyBucketError> {
        if units > self.capacity_units {
            return Err(LeakyBucketError::UnitsExceedCapacity {
                units,
                capacity_units: self.capacity_units,
            });
        }
        self.drain(now_tick)?;
        let Some(new_level) = self.level_units.checked_add(units) else {
            return Ok(None);
        };
        if new_level > self.capacity_units {
            return Ok(None);
        }
        self.level_units = new_level;
        Ok(Some(self.departure_tick(now_tick)))
    }

    /// Drains up to `now_tick` and reports the current level.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved backward.
    pub fn level(&mut self, now_tick: u64) -> Result<u64, LeakyBucketError> {
        self.drain(now_tick)?;
        Ok(self.level_units)
    }

    /// Returns the bucket capacity in units.
    #[must_use]
    pub const fn capacity_units(&self) -> u64 {
        self.capacity_units
    }

    /// Returns the leak rate in units per tick.
    #[must_use]
    pub const fn leak_units_per_tick(&self) -> u64 {
        self.leak_units_per_tick
    }

    fn drain(&mut self, now_tick: u64) -> Result<(), LeakyBucketError> {
        if now_tick < self.last_tick {
            return Err(LeakyBucketError::ClockMovedBackward {
                last_tick: self.last_tick,
                now_tick,
            });
        }
        let elapsed_ticks = now_tick.saturating_sub(self.last_tick);
        let drained = elapsed_ticks.saturating_mul(self.leak_units_per_tick);
        self.level_units = self.level_units.saturating_sub(drained);
        self.last_tick = now_tick;
        Ok(())
    }

    fn departure_tick(&self, now_tick: u64) -> u64 {
        now_tick.saturating_add(ceil_div(self.level_units, self.leak_units_per_tick))
    }
}

fn ceil_div(dividend: u64, divisor: u64) -> u64 {
    if dividend == 0 {
        return 0;
    }
    // One less than the dividend, divided, plus one avoids addition overflow.
    dividend
        .saturating_sub(1)
        .checked_div(divisor)
        .map_or(u64::MAX, |quotient| quotient.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity_or_leak() {
        assert_eq!(
            LeakyBucket::new(0, 1, 0),
            Err(LeakyBucketConfigError::ZeroCapacity)
        );
        assert_eq!(
            LeakyBucket::new(10, 0, 0),
            Err(LeakyBucketConfigError::ZeroLeak)
        );
    }

    #[test]
    fn starts_empty_and_admits_up_to_capacity() {
        let mut bucket = LeakyBucket::new(10, 2, 0).expect("valid config");
        assert_eq!(bucket.level(0), Ok(0));
        assert_eq!(bucket.try_admit(4, 0), Ok(Some(2)));
        assert_eq!(bucket.level(0), Ok(4));
        assert_eq!(bucket.try_admit(6, 0), Ok(Some(5)));
        assert_eq!(bucket.try_admit(1, 0), Ok(None));
        assert_eq!(bucket.level(0), Ok(10));
    }

    #[test]
    fn departure_tick_rounds_up_partial_ticks() {
        let mut bucket = LeakyBucket::new(10, 2, 0).expect("valid config");
        assert_eq!(bucket.try_admit(5, 3), Ok(Some(6)));
    }

    #[test]
    fn drains_by_elapsed_ticks_and_floors_at_zero() {
        let mut bucket = LeakyBucket::new(10, 3, 0).expect("valid config");
        assert_eq!(bucket.try_admit(10, 0), Ok(Some(4)));
        assert_eq!(bucket.level(2), Ok(4));
        assert_eq!(bucket.level(100), Ok(0));
    }

    #[test]
    fn denial_still_drains_and_advances_the_clock() {
        let mut bucket = LeakyBucket::new(10, 1, 0).expect("valid config");
        assert_eq!(bucket.try_admit(10, 0), Ok(Some(10)));
        assert_eq!(bucket.try_admit(5, 4), Ok(None));
        assert_eq!(bucket.level(4), Ok(6));
        assert_eq!(bucket.try_admit(4, 4), Ok(Some(14)));
    }

    #[test]
    fn units_above_capacity_error_without_changing_state() {
        let mut bucket = LeakyBucket::new(10, 1, 0).expect("valid config");
        assert_eq!(bucket.try_admit(3, 0), Ok(Some(3)));
        assert_eq!(
            bucket.try_admit(11, 0),
            Err(LeakyBucketError::UnitsExceedCapacity {
                units: 11,
                capacity_units: 10
            })
        );
        assert_eq!(bucket.level(0), Ok(3));
    }

    #[test]
    fn backward_clock_errors_without_changing_state() {
        let mut bucket = LeakyBucket::new(10, 1, 5).expect("valid config");
        assert_eq!(
            bucket.try_admit(1, 4),
            Err(LeakyBucketError::ClockMovedBackward {
                last_tick: 5,
                now_tick: 4
            })
        );
        assert_eq!(bucket.level(5), Ok(0));
    }

    #[test]
    fn zero_units_report_the_current_departure_tick() {
        let mut bucket = LeakyBucket::new(10, 2, 0).expect("valid config");
        assert_eq!(bucket.try_admit(0, 7), Ok(Some(7)));
        assert_eq!(bucket.try_admit(5, 7), Ok(Some(10)));
        assert_eq!(bucket.try_admit(0, 8), Ok(Some(10)));
    }
}
