//! Order initially available nonpreemptive jobs by ascending processing-time-to-weight ratio.

/// Order initially available nonpreemptive jobs by ascending processing-time-to-weight ratio.
///
/// Each job is (duration, positive weight); ratio ties preserve input order.
#[must_use]
pub fn weighted_completion_order(jobs: &[(u64, std::num::NonZeroU64)]) -> Vec<usize> {
    let mut order: Vec<_> = (0..jobs.len()).collect();
    order.sort_unstable_by(|&a, &b| {
        let (duration_a, weight_a) = jobs[a];
        let (duration_b, weight_b) = jobs[b];
        let left = u128::from(duration_a).saturating_mul(u128::from(weight_b.get()));
        let right = u128::from(duration_b).saturating_mul(u128::from(weight_a.get()));
        left.cmp(&right).then(a.cmp(&b))
    });
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_ratios_without_rounding() {
        assert_eq!(
            weighted_completion_order(&[
                (4, std::num::NonZeroU64::new(2).expect("positive")),
                (3, std::num::NonZeroU64::new(3).expect("positive")),
                (2, std::num::NonZeroU64::MIN)
            ]),
            vec![1, 0, 2]
        );
    }

    #[test]
    fn handles_zero_duration_and_wide_products() {
        assert_eq!(
            weighted_completion_order(&[
                (u64::MAX, std::num::NonZeroU64::MAX),
                (0, std::num::NonZeroU64::MIN)
            ]),
            vec![1, 0]
        );
    }
}
