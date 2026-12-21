//! Compute the number of unordered selections without building factorials.

/// Compute the number of unordered selections without building factorials.
///
/// An impossible selection yields zero; returns None for an unrepresentable coefficient.
// k never exceeds n, the loop index is positive, and u64 by u32 multiplication fits u128.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn binomial_coefficient(n: u32, k: u32) -> Option<u64> {
    if k > n {
        return Some(0);
    }
    let k = k.min(n - k);
    let mut coefficient = 1_u64;
    for index in 1..=k {
        let next = u128::from(coefficient) * u128::from(n - k + index) / u128::from(index);
        coefficient = u64::try_from(next).ok()?;
    }
    Some(coefficient)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_unordered_choices() {
        assert_eq!(binomial_coefficient(8, 3), Some(56));
    }

    #[test]
    fn rejects_excessive_coefficient() {
        assert_eq!(binomial_coefficient(100, 50), None);
    }

    #[test]
    fn handles_impossible_or_empty_choice() {
        assert_eq!(
            [binomial_coefficient(3, 4), binomial_coefficient(3, 0)],
            [Some(0), Some(1)]
        );
    }
}
