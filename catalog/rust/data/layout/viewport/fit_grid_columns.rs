//! Count whole grid columns that fit a viewport including internal gaps only.

/// Count whole grid columns that fit a viewport including internal gaps only.
///
/// No gap is placed after the final column; zero columns may fit.
// The widened additions fit u128 and quotient is bounded by viewport width because minimum cell width is at least one.
#[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
#[must_use]
pub fn fit_grid_columns(width: u64, minimum_cell: std::num::NonZeroU64, gap: u64) -> u64 {
    let numerator = u128::from(width) + u128::from(gap);
    let divisor = u128::from(minimum_cell.get()) + u128::from(gap);
    (numerator / divisor) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_internal_gaps_only() {
        assert_eq!(
            fit_grid_columns(32, std::num::NonZeroU64::new(10).expect("positive"), 1),
            3
        );
    }

    #[test]
    fn handles_less_than_minimum_and_large_values() {
        assert_eq!(
            [
                fit_grid_columns(9, std::num::NonZeroU64::new(10).expect("positive"), 1),
                fit_grid_columns(u64::MAX, std::num::NonZeroU64::MIN, u64::MAX)
            ],
            [0, 1]
        );
    }
}
