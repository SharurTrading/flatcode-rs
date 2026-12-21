//! Raise a base to an integer power subject to a caller-supplied value ceiling.

/// Raise a base to an integer power subject to a caller-supplied value ceiling.
///
/// Defines base to exponent zero as one, including zero to zero.
#[must_use]
pub fn checked_power_with_limit(base: u64, exponent: u32, limit: u64) -> Option<u64> {
    if exponent == 0 {
        return (limit >= 1).then_some(1);
    }
    if base == 0 {
        return Some(0);
    }
    let mut result = 1_u64;
    let mut factor = base;
    let mut remaining = exponent;
    while remaining != 0 {
        if remaining % 2 == 1 {
            result = result.checked_mul(factor)?;
            if result > limit {
                return None;
            }
        }
        remaining /= 2;
        if remaining != 0 {
            factor = factor.checked_mul(factor)?;
            if factor > limit {
                return None;
            }
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_exact_limit() {
        assert_eq!(checked_power_with_limit(3, 4, 81), Some(81));
    }

    #[test]
    fn rejects_excess() {
        assert_eq!(
            [
                checked_power_with_limit(3, 4, 80),
                checked_power_with_limit(u64::MAX, 2, u64::MAX)
            ],
            [None, None]
        );
    }

    #[test]
    fn handles_zero_exponent_and_zero_base() {
        assert_eq!(
            [
                checked_power_with_limit(0, 0, 0),
                checked_power_with_limit(0, 1, 0)
            ],
            [None, Some(0)]
        );
    }
}
