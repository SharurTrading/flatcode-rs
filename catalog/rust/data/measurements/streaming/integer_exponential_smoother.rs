//! Maintain an exponentially weighted integer measurement with an exact rational smoothing coefficient.

use std::num::NonZeroU32;

/// Invalid smoothing weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidWeight;

/// Integer exponential smoother.
pub struct IntegerExponentialSmoother {
    weight: u32,
    denominator: NonZeroU32,
    value: Option<i64>,
}

impl IntegerExponentialSmoother {
    /// Create a smoother with a weight between zero and the denominator.
    ///
    /// # Errors
    /// A weight greater than denominator is invalid.
    pub fn new(weight: u32, denominator: NonZeroU32) -> Result<Self, InvalidWeight> {
        if weight > denominator.get() {
            return Err(InvalidWeight);
        }
        Ok(Self {
            weight,
            denominator,
            value: None,
        })
    }

    /// Incorporate a sample, returning the updated integer estimate.
    // The complementary nonnegative weights sum to the denominator, so the weighted average remains inside i64.
    #[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
    pub fn observe(&mut self, sample: i64) -> i64 {
        let value = self.value.map_or(sample, |prior| {
            let weight = i128::from(self.weight);
            let denominator = i128::from(self.denominator.get());
            ((i128::from(prior) * (denominator - weight) + i128::from(sample) * weight)
                / denominator) as i64
        });
        self.value = Some(value);
        value
    }

    /// Return the most recent smoothed estimate, if an observation has arrived.
    #[must_use]
    pub const fn value(&self) -> Option<i64> {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blends_previous_estimate_and_new_samples() {
        let mut smoother =
            IntegerExponentialSmoother::new(1, NonZeroU32::new(2).expect("positive"))
                .expect("valid");
        assert_eq!(smoother.value(), None);
        assert_eq!(
            [
                smoother.observe(0),
                smoother.observe(10),
                smoother.observe(10)
            ],
            [0, 5, 7]
        );
    }

    #[test]
    fn preserves_valid_endpoints_and_rejects_excess_weight() {
        let denominator = NonZeroU32::MIN;
        let mut frozen = IntegerExponentialSmoother::new(0, denominator).expect("valid");
        assert_eq!([frozen.observe(5), frozen.observe(9)], [5, 5]);
        let mut passthrough = IntegerExponentialSmoother::new(1, denominator).expect("valid");
        assert_eq!(
            [passthrough.observe(i64::MIN), passthrough.observe(i64::MAX)],
            [i64::MIN, i64::MAX]
        );
        assert!(IntegerExponentialSmoother::new(2, denominator).is_err());
    }
}
