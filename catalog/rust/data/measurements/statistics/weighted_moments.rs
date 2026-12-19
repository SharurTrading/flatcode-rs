//! Exact mergeable weighted-mean state.

/// Weighted sum or total weight exceeded its range.
#[derive(Debug, PartialEq, Eq)]
pub struct MomentOverflow;
/// Mergeable weighted sum and weight.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct WeightedMoments {
    weighted: u128,
    weight: u128,
}
impl WeightedMoments {
    /// Adds one weighted observation.
    ///
    /// # Errors
    /// Reports overflow without changing the accumulator.
    pub fn observe(&mut self, value: u64, weight: u64) -> Result<(), MomentOverflow> {
        let weighted = u128::from(value)
            .checked_mul(u128::from(weight))
            .ok_or(MomentOverflow)?;
        self.add(weighted, u128::from(weight))
    }
    /// Combines independent accumulators.
    ///
    /// # Errors
    /// Reports overflow without changing the accumulator.
    pub fn merge(&mut self, other: &Self) -> Result<(), MomentOverflow> {
        self.add(other.weighted, other.weight)
    }
    fn add(&mut self, weighted: u128, weight: u128) -> Result<(), MomentOverflow> {
        let next_weighted = self.weighted.checked_add(weighted).ok_or(MomentOverflow)?;
        let next_weight = self.weight.checked_add(weight).ok_or(MomentOverflow)?;
        self.weighted = next_weighted;
        self.weight = next_weight;
        Ok(())
    }
    /// Floor weighted average, absent while total weight is zero.
    #[must_use]
    pub fn mean(&self) -> Option<u64> {
        self.weighted
            .checked_div(self.weight)
            .and_then(|value| u64::try_from(value).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_weighted_values_before_calculating_mean() {
        let mut a = WeightedMoments::default();
        let mut b = WeightedMoments::default();
        assert_eq!(a.observe(2, 3), Ok(()));
        assert_eq!(b.observe(10, 1), Ok(()));
        assert_eq!(a.merge(&b), Ok(()));
        assert_eq!(a.mean(), Some(4));
    }

    #[test]
    fn overflow_preserves_prior_state() {
        let mut values = WeightedMoments::default();
        assert_eq!(values.observe(u64::MAX, u64::MAX), Ok(()));
        assert_eq!(values.observe(u64::MAX, u64::MAX), Err(MomentOverflow));
        assert_eq!(values.mean(), Some(u64::MAX));
    }

    #[test]
    fn zero_weight_is_absent() {
        let mut values = WeightedMoments::default();
        assert_eq!(values.observe(9, 0), Ok(()));
        assert_eq!(values.mean(), None);
    }
}
