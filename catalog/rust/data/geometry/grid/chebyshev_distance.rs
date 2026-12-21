//! Measure the number of grid moves when diagonal and orthogonal moves have equal cost.

/// Measure the number of grid moves when diagonal and orthogonal moves have equal cost.
///
/// Both coordinates use the same integer unit.
#[must_use]
pub fn chebyshev_distance(left: (i32, i32), right: (i32, i32)) -> u32 {
    left.0.abs_diff(right.0).max(left.1.abs_diff(right.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_diagonal_moves_once() {
        assert_eq!(chebyshev_distance((1, 0), (5, 3)), 4);
    }

    #[test]
    fn handles_maximum_displacement() {
        assert_eq!(chebyshev_distance((i32::MIN, 0), (i32::MAX, 0)), u32::MAX);
    }
}
