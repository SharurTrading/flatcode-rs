//! A signed counter that can never leave its configured bounds.

use std::fmt;

/// Why bounded counter bounds were rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedCounterConfigError {
    /// The minimum is above the maximum.
    MinAboveMax {
        /// Rejected minimum.
        min: i64,
        /// Rejected maximum.
        max: i64,
    },
    /// The initial value lies outside `[min, max]`.
    InitialOutOfBounds {
        /// Rejected initial value.
        initial: i64,
        /// Configured minimum.
        min: i64,
        /// Configured maximum.
        max: i64,
    },
}

impl fmt::Display for BoundedCounterConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MinAboveMax { min, max } => {
                write!(formatter, "minimum {min} is above maximum {max}")
            }
            Self::InitialOutOfBounds { initial, min, max } => write!(
                formatter,
                "initial value {initial} is outside [{min}, {max}]"
            ),
        }
    }
}

impl std::error::Error for BoundedCounterConfigError {}

/// An addition that would leave the bounds; the value is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfBounds {
    /// Value before the rejected addition.
    pub current: i64,
    /// Rejected delta.
    pub delta: i64,
    /// Configured minimum.
    pub min: i64,
    /// Configured maximum.
    pub max: i64,
}

impl fmt::Display for OutOfBounds {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "adding {} to {} leaves [{}, {}]",
            self.delta, self.current, self.min, self.max
        )
    }
}

impl std::error::Error for OutOfBounds {}

/// A replacement that lies outside the bounds; the value is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetOutOfBounds {
    /// Value before the rejected replacement.
    pub current: i64,
    /// Rejected replacement value.
    pub attempted: i64,
    /// Configured minimum.
    pub min: i64,
    /// Configured maximum.
    pub max: i64,
}

impl fmt::Display for SetOutOfBounds {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "value {} is outside [{}, {}]",
            self.attempted, self.min, self.max
        )
    }
}

impl std::error::Error for SetOutOfBounds {}

/// A counter confined to an inclusive `[min, max]` range.
///
/// Checked operations reject any result outside the bounds and leave
/// the value unchanged; [`Self::saturating_add`] instead clamps to the
/// nearest bound. Distances to the bounds are computed in `i128` and
/// clamped to `i64::MAX`, because a full-range counter (`i64::MIN` to
/// `i64::MAX`) has spans that do not fit in an `i64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundedCounter {
    min: i64,
    max: i64,
    value: i64,
}

impl BoundedCounter {
    /// Creates a counter at `initial` within inclusive bounds.
    ///
    /// # Errors
    /// Returns [`BoundedCounterConfigError::MinAboveMax`] when
    /// `min > max`, and
    /// [`BoundedCounterConfigError::InitialOutOfBounds`] when `initial`
    /// is outside `[min, max]`.
    pub fn new(min: i64, max: i64, initial: i64) -> Result<Self, BoundedCounterConfigError> {
        if min > max {
            return Err(BoundedCounterConfigError::MinAboveMax { min, max });
        }
        if !(min..=max).contains(&initial) {
            return Err(BoundedCounterConfigError::InitialOutOfBounds { initial, min, max });
        }
        Ok(Self {
            min,
            max,
            value: initial,
        })
    }

    /// Returns the current value.
    #[must_use]
    pub fn value(&self) -> i64 {
        self.value
    }

    /// Returns the inclusive minimum.
    #[must_use]
    pub fn min(&self) -> i64 {
        self.min
    }

    /// Returns the inclusive maximum.
    #[must_use]
    pub fn max(&self) -> i64 {
        self.max
    }

    /// Adds `delta` when the result stays within the bounds.
    ///
    /// Returns the new value on success.
    ///
    /// # Errors
    /// Returns [`OutOfBounds`] — including on `i64` overflow — and
    /// leaves the value unchanged.
    pub fn try_add(&mut self, delta: i64) -> Result<i64, OutOfBounds> {
        let next = self
            .value
            .checked_add(delta)
            .filter(|candidate| (self.min..=self.max).contains(candidate))
            .ok_or(OutOfBounds {
                current: self.value,
                delta,
                min: self.min,
                max: self.max,
            })?;
        self.value = next;
        Ok(next)
    }

    /// Replaces the value when `value` lies within the bounds.
    ///
    /// Returns the new value on success.
    ///
    /// # Errors
    /// Returns [`SetOutOfBounds`] and leaves the value unchanged.
    pub fn try_set(&mut self, value: i64) -> Result<i64, SetOutOfBounds> {
        if !(self.min..=self.max).contains(&value) {
            return Err(SetOutOfBounds {
                current: self.value,
                attempted: value,
                min: self.min,
                max: self.max,
            });
        }
        self.value = value;
        Ok(value)
    }

    /// Adds `delta`, clamping the result to the bounds.
    ///
    /// Returns the clamped new value. Overflow cannot wrap: the sum is
    /// computed in `i128` before clamping.
    pub fn saturating_add(&mut self, delta: i64) -> i64 {
        let next = i128::from(self.value)
            .saturating_add(i128::from(delta))
            .clamp(i128::from(self.min), i128::from(self.max));
        self.value = i64::try_from(next).unwrap_or(if next < 0 { i64::MIN } else { i64::MAX });
        self.value
    }

    /// Returns how far the value can still rise, clamped to `i64::MAX`.
    #[must_use]
    pub fn remaining_up(&self) -> i64 {
        clamp_distance(i128::from(self.max).saturating_sub(i128::from(self.value)))
    }

    /// Returns how far the value can still fall, clamped to `i64::MAX`.
    #[must_use]
    pub fn remaining_down(&self) -> i64 {
        clamp_distance(i128::from(self.value).saturating_sub(i128::from(self.min)))
    }
}

fn clamp_distance(distance: i128) -> i64 {
    i64::try_from(distance).unwrap_or(if distance < 0 { i64::MIN } else { i64::MAX })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_above_max_is_rejected() {
        assert_eq!(
            BoundedCounter::new(10, 0, 5),
            Err(BoundedCounterConfigError::MinAboveMax { min: 10, max: 0 })
        );
    }

    #[test]
    fn initial_outside_the_bounds_is_rejected() {
        assert_eq!(
            BoundedCounter::new(0, 10, 11),
            Err(BoundedCounterConfigError::InitialOutOfBounds {
                initial: 11,
                min: 0,
                max: 10,
            })
        );
        assert!(BoundedCounter::new(0, 10, -1).is_err());
        assert!(BoundedCounter::new(5, 5, 5).is_ok());
    }

    #[test]
    fn try_add_within_bounds_returns_the_new_value() {
        let mut counter = counter();
        assert_eq!(counter.try_add(3), Ok(3));
        assert_eq!(counter.try_add(-5), Ok(-2));
        assert_eq!(counter.value(), -2);
        assert_eq!(counter.min(), -10);
        assert_eq!(counter.max(), 10);
    }

    #[test]
    fn try_add_out_of_bounds_leaves_the_value_unchanged() {
        let mut counter = counter();
        assert_eq!(
            counter.try_add(11),
            Err(OutOfBounds {
                current: 0,
                delta: 11,
                min: -10,
                max: 10,
            })
        );
        assert_eq!(counter.value(), 0);
        assert!(counter.try_add(-11).is_err());
        assert_eq!(counter.try_add(10), Ok(10));
        // i64 overflow is an out-of-bounds error, not a wrap.
        assert!(counter.try_add(i64::MAX).is_err());
        assert_eq!(counter.value(), 10);
    }

    #[test]
    fn try_set_checks_the_bounds() {
        let mut counter = counter();
        assert_eq!(counter.try_set(-10), Ok(-10));
        assert_eq!(
            counter.try_set(99),
            Err(SetOutOfBounds {
                current: -10,
                attempted: 99,
                min: -10,
                max: 10,
            })
        );
        assert_eq!(counter.value(), -10);
    }

    #[test]
    fn saturating_add_clamps_to_the_bounds() {
        let mut counter = counter();
        assert_eq!(counter.saturating_add(1_000), 10);
        assert_eq!(counter.saturating_add(-1_000), -10);
        assert_eq!(counter.saturating_add(5), -5);
    }

    #[test]
    fn remaining_distances_clamp_at_full_i64_span() {
        let full = BoundedCounter::new(i64::MIN, i64::MAX, 0).expect("full span");
        assert_eq!(full.remaining_up(), i64::MAX);
        assert_eq!(full.remaining_down(), i64::MAX);
        let mid = counter();
        assert_eq!(mid.remaining_up(), 10);
        assert_eq!(mid.remaining_down(), 10);
    }

    fn counter() -> BoundedCounter {
        BoundedCounter::new(-10, 10, 0).expect("valid bounds")
    }
}
