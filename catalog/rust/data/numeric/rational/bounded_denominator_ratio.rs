//! Approximate a nonnegative rational by a closest rational with denominator at most the requested bound.

/// Approximate a nonnegative rational by a closest rational with denominator at most the requested bound.
///
/// Uses convergents and the final bounded semiconvergent; equal errors prefer the smaller denominator.
#[must_use]
pub fn bounded_denominator_ratio(
    numerator: u64,
    denominator: std::num::NonZeroU64,
    max_denominator: std::num::NonZeroU64,
) -> Option<(u64, u64)> {
    let (mut n, mut d) = (u128::from(numerator), u128::from(denominator.get()));
    let limit = u128::from(max_denominator.get());
    let (mut p0, mut q0, mut p1, mut q1) = (0_u128, 1_u128, 1_u128, 0_u128);
    while d != 0 {
        let quotient = n.checked_div(d)?;
        let next_q = q0.checked_add(quotient.checked_mul(q1)?)?;
        if next_q > limit {
            break;
        }
        let next_p = p0.checked_add(quotient.checked_mul(p1)?)?;
        (p0, q0, p1, q1) = (p1, q1, next_p, next_q);
        (n, d) = (d, n.checked_rem(d)?);
    }
    if d == 0 {
        return Some((u64::try_from(p1).ok()?, u64::try_from(q1).ok()?));
    }
    let multiplier = limit.checked_sub(q0)?.checked_div(q1)?;
    let p2 = p0.checked_add(multiplier.checked_mul(p1)?)?;
    let q2 = q0.checked_add(multiplier.checked_mul(q1)?)?;
    let n = u128::from(numerator);
    let d = u128::from(denominator.get());
    let error1 = p1.checked_mul(d)?.abs_diff(n.checked_mul(q1)?);
    let error2 = p2.checked_mul(d)?.abs_diff(n.checked_mul(q2)?);
    let left = error1.checked_mul(q2)?;
    let right = error2.checked_mul(q1)?;
    let (p, q) = if left < right || (left == right && q1 <= q2) {
        (p1, q1)
    } else {
        (p2, q2)
    };
    Some((u64::try_from(p).ok()?, u64::try_from(q).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_known_bounded_fraction() {
        assert_eq!(
            bounded_denominator_ratio(
                355,
                std::num::NonZeroU64::new(113).expect("positive"),
                std::num::NonZeroU64::new(100).expect("positive")
            ),
            Some((311, 99))
        );
    }

    #[test]
    fn preserves_exact_ratio_within_limit() {
        assert_eq!(
            bounded_denominator_ratio(
                4,
                std::num::NonZeroU64::new(6).expect("positive"),
                std::num::NonZeroU64::new(3).expect("positive")
            ),
            Some((2, 3))
        );
    }

    #[test]
    fn prefers_smaller_denominator_in_error_tie() {
        assert_eq!(
            bounded_denominator_ratio(
                1,
                std::num::NonZeroU64::new(4).expect("positive"),
                std::num::NonZeroU64::new(2).expect("positive"),
            ),
            Some((0, 1))
        );
    }

    #[test]
    fn compares_near_maximum_ratios_exactly() {
        assert_eq!(
            bounded_denominator_ratio(
                u64::MAX - 1,
                std::num::NonZeroU64::MAX,
                std::num::NonZeroU64::new(u64::MAX - 1).expect("positive"),
            ),
            Some((u64::MAX - 2, u64::MAX - 1))
        );
    }
}
