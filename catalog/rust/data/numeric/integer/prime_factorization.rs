//! Factor a positive integer into ascending prime-exponent pairs.

/// Factor a positive integer into ascending prime-exponent pairs.
///
/// Zero has no finite prime factorization; one has an empty factorization.
// Divisor starts at two, remains at most sqrt(u32::MAX) while looping, and the exponent is at most 31.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn prime_factorization(mut value: u32) -> Option<Vec<(u32, u32)>> {
    if value == 0 {
        return None;
    }
    let mut result = Vec::new();
    let mut divisor = 2;
    while divisor <= value / divisor {
        let mut exponent = 0;
        while value.is_multiple_of(divisor) {
            value /= divisor;
            exponent += 1;
        }
        if exponent != 0 {
            result.push((divisor, exponent));
        }
        divisor = if divisor == 2 { 3 } else { divisor + 2 };
    }
    if value > 1 {
        result.push((value, 1));
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factors_prime_powers() {
        assert_eq!(prime_factorization(360), Some(vec![(2, 3), (3, 2), (5, 1)]));
    }

    #[test]
    fn handles_prime_residual() {
        assert_eq!(prime_factorization(202), Some(vec![(2, 1), (101, 1)]));
    }

    #[test]
    fn handles_unit_and_zero() {
        assert_eq!(
            [prime_factorization(1), prime_factorization(0)],
            [Some(vec![]), None]
        );
    }
}
