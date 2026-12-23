//! Accumulate a single usage tier with an inclusive upper limit.

/// Charges only the portion of cumulative `quantity` in `(lower, through]`.
/// Pass the same quantity to every tier, using the previous limit as the next
/// lower bound. Empty or reversed bands add nothing. The total caps at `u64::MAX`.
#[must_use]
pub fn add_band_charge(total: u64, quantity: u64, lower: u64, through: u64, rate: u64) -> u64 {
    let units = quantity.min(through).saturating_sub(lower);
    total.saturating_add(units.saturating_mul(rate))
}

#[cfg(test)]
mod tests {
    use super::add_band_charge;

    #[test]
    fn adjacent_tiers_charge_each_unit_once() {
        for (usage, expected) in [(0, 0), (10, 40), (11, 42), (30, 80), (31, 80)] {
            let first = add_band_charge(0, usage, 0, 10, 4);
            assert_eq!(add_band_charge(first, usage, 10, 30, 2), expected);
        }
    }

    #[test]
    fn empty_and_reversed_tiers_preserve_prior_charges() {
        assert_eq!(add_band_charge(7, 20, 10, 10, 5), 7);
        assert_eq!(add_band_charge(7, 20, 10, 9, 5), 7);
    }

    #[test]
    fn both_product_and_sum_saturate() {
        assert_eq!(add_band_charge(0, u64::MAX, 0, u64::MAX, 2), u64::MAX);
        assert_eq!(add_band_charge(u64::MAX - 1, 1, 0, 1, 2), u64::MAX);
    }
}
