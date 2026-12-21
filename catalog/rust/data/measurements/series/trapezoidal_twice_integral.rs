//! Integrate adjacent signed observations with trapezoids and return twice the signed integral plus covered duration.

/// Integrate adjacent signed observations with trapezoids and return twice the signed integral plus covered duration.
///
/// Ticks must be strictly increasing; intervals exceeding `max_gap` are omitted as unknown.
#[must_use]
pub fn trapezoidal_twice_integral(samples: &[(u64, i64)], max_gap: u64) -> Option<(i128, u64)> {
    let mut integral = 0_i128;
    let mut covered = 0_u64;
    for pair in samples.windows(2) {
        let [(start, left), (end, right)] = pair else {
            return None;
        };
        let duration = end.checked_sub(*start)?;
        if duration == 0 {
            return None;
        }
        if duration > max_gap {
            continue;
        }
        let heights = i128::from(*left).checked_add(i128::from(*right))?;
        integral = integral.checked_add(heights.checked_mul(i128::from(duration))?)?;
        covered = covered.checked_add(duration)?;
    }
    Some((integral, covered))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrates_signed_trapezoids_and_excludes_long_gaps() {
        assert_eq!(
            trapezoidal_twice_integral(&[(0, 1), (2, 3), (10, 9), (11, -5)], 3),
            Some((12, 3))
        );
    }

    #[test]
    fn rejects_nonchronological_observations() {
        assert_eq!(
            [
                trapezoidal_twice_integral(&[(1, 2), (1, 3)], 4),
                trapezoidal_twice_integral(&[(2, 0), (1, 1)], 4)
            ],
            [None, None]
        );
    }
}
