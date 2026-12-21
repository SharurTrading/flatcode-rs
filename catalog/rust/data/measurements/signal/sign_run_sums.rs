//! Sum maximal contiguous runs of the same sign, treating zero as a separate sign.

/// Sum maximal contiguous runs of the same sign, treating zero as a separate sign.
///
/// Every sample belongs to exactly one run, and order is preserved.
#[must_use]
pub fn sign_run_sums(samples: &[i64]) -> Vec<i128> {
    // A sum over at most usize::MAX i64 values fits i128 on supported hosts.
    samples
        .chunk_by(|left, right| left.signum() == right.signum())
        .map(|run| run.iter().map(|&sample| i128::from(sample)).sum())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_zero_and_opposite_sign_runs() {
        assert_eq!(sign_run_sums(&[2, 3, -4, -1, 0, 0, -2]), vec![5, -5, 0, -2]);
    }

    #[test]
    fn preserves_empty_sequence() {
        assert_eq!(sign_run_sums(&[]), vec![]);
    }

    #[test]
    fn widens_extreme_runs_before_summing() {
        assert_eq!(
            sign_run_sums(&[i64::MIN, i64::MIN, i64::MAX, i64::MAX]),
            vec![-18_446_744_073_709_551_616, 18_446_744_073_709_551_614]
        );
    }
}
