//! Find the greatest common divisor by reducing remainders.

/// Find the greatest common divisor by reducing remainders.
///
/// Zero inputs are accepted; gcd(0, 0) is defined here as zero.
// Each remainder has a nonzero divisor, enforced by the loop.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn euclidean_gcd(left: u64, right: u64) -> u64 {
    let (mut left, mut right) = (left, right);
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduces_non_coprime_values() {
        assert_eq!(euclidean_gcd(84, 30), 6);
    }

    #[test]
    fn zero_preserves_other_operand() {
        assert_eq!([euclidean_gcd(0, 7), euclidean_gcd(0, 0)], [7, 0]);
    }

    #[test]
    fn handles_maximum_operand() {
        assert_eq!(euclidean_gcd(u64::MAX, 3), 3);
    }

    #[test]
    fn matches_exhaustive_small_divisor_search() {
        for left in 1..=32 {
            for right in 1..=32 {
                let expected = (1..=left.min(right))
                    .rev()
                    .find(|divisor| left % divisor == 0 && right % divisor == 0);
                assert_eq!(Some(euclidean_gcd(left, right)), expected);
            }
        }
    }
}
