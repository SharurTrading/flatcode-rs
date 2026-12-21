//! Find the first common positive multiple without overflowing an intermediate product.

/// Find the first common positive multiple without overflowing an intermediate product.
///
/// An operand of zero gives zero; an unrepresentable nonzero multiple gives None.
#[must_use]
pub fn checked_lcm(left: u64, right: u64) -> Option<u64> {
    if left == 0 || right == 0 {
        return Some(0);
    }
    let divisor = crate::euclidean_gcd::euclidean_gcd(left, right);
    left.checked_div(divisor)?.checked_mul(right)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduces_before_multiplication() {
        assert_eq!(checked_lcm(u64::MAX, u64::MAX), Some(u64::MAX));
    }

    #[test]
    fn rejects_unrepresentable_multiple() {
        assert_eq!(checked_lcm(u64::MAX, 2), None);
    }

    #[test]
    fn finds_joint_period() {
        assert_eq!(checked_lcm(12, 18), Some(36));
    }
}
