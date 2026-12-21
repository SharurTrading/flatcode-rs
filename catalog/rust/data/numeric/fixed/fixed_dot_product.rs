//! Calculate the dot product of signed integer vectors then scale by a positive denominator.

/// Calculate the dot product of signed integer vectors then scale by a positive denominator.
///
/// Requires matching lengths; all inputs use compatible fixed units; division truncates toward zero.
#[must_use]
pub fn fixed_dot_product(
    left: &[i32],
    right: &[i32],
    denominator: std::num::NonZeroU64,
) -> Option<i64> {
    if left.len() != right.len() {
        return None;
    }
    let sum = left.iter().zip(right).try_fold(0_i128, |sum, (&a, &b)| {
        sum.checked_add(i128::from(a).checked_mul(i128::from(b))?)
    })?;
    i64::try_from(sum.checked_div(i128::from(denominator.get()))?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_after_summing_signed_products() {
        assert_eq!(
            fixed_dot_product(
                &[10, -3],
                &[5, 4],
                std::num::NonZeroU64::new(2).expect("positive")
            ),
            Some(19)
        );
    }

    #[test]
    fn rejects_mismatched_vector_length() {
        assert_eq!(
            fixed_dot_product(&[1, 2], &[3], std::num::NonZeroU64::MIN),
            None
        );
    }
}
