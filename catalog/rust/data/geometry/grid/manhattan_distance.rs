//! Measure orthogonal grid travel distance between two points.

/// Measure orthogonal grid travel distance between two points.
///
/// Each coordinate is a signed 32-bit unit; diagonal moves count as two moves.
// Each absolute coordinate difference fits u32 and their sum fits u64.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn manhattan_distance(left: (i32, i32), right: (i32, i32)) -> u64 {
    u64::from(left.0.abs_diff(right.0)) + u64::from(left.1.abs_diff(right.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_orthogonal_steps() {
        assert_eq!(manhattan_distance((-2, 3), (4, -1)), 10);
    }

    #[test]
    fn handles_extreme_coordinates() {
        assert_eq!(
            manhattan_distance((i32::MIN, i32::MIN), (i32::MAX, i32::MAX)),
            2 * u64::from(u32::MAX)
        );
    }
}
