//! Create a fixed-size multiclass confusion matrix from expected and observed class pairs.

/// Create a fixed-size multiclass confusion matrix from expected and observed class pairs.
///
/// Both class indexes must be in zero through N-exclusive; count overflow is rejected.
#[must_use]
pub fn aggregate_confusion_matrix<const N: usize>(
    pairs: &[(usize, usize)],
) -> Option<[[u64; N]; N]> {
    let mut matrix = [[0_u64; N]; N];
    for &(expected, observed) in pairs {
        let count = matrix.get_mut(expected)?.get_mut(observed)?;
        *count = count.checked_add(1)?;
    }
    Some(matrix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_expected_observed_axes() {
        assert_eq!(
            aggregate_confusion_matrix::<3>(&[(1, 2), (1, 2), (0, 0)]),
            Some([[1, 0, 0], [0, 0, 2], [0, 0, 0]])
        );
    }

    #[test]
    fn rejects_unknown_class() {
        assert_eq!(aggregate_confusion_matrix::<2>(&[(2, 0)]), None);
    }
}
