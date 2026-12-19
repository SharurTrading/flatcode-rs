//! Merge compatible inclusive-upper-bound histograms.

/// Invalid histogram compatibility or counts.
#[derive(Debug, PartialEq, Eq)]
pub enum HistogramMergeError {
    /// Boundaries differ or fail strict ordering.
    Bounds,
    /// Bin count must equal boundary count plus one.
    Shape,
    /// Combined bin count exceeds its range.
    Overflow(usize),
}
/// Merges matching bins with checked arithmetic.
///
/// # Errors
/// Rejects incompatible boundaries, invalid shape and count overflow.
pub fn merge_histograms(
    left_bounds: &[u64],
    left: &[u64],
    right_bounds: &[u64],
    right: &[u64],
) -> Result<Vec<u64>, HistogramMergeError> {
    if left_bounds != right_bounds || left_bounds.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(HistogramMergeError::Bounds);
    }
    let bins = left_bounds
        .len()
        .checked_add(1)
        .ok_or(HistogramMergeError::Shape)?;
    if left.len() != bins || right.len() != bins {
        return Err(HistogramMergeError::Shape);
    }
    left.iter()
        .zip(right)
        .enumerate()
        .map(|(index, (&a, &b))| a.checked_add(b).ok_or(HistogramMergeError::Overflow(index)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_matching_buckets_and_overflow_bucket() {
        assert_eq!(
            merge_histograms(&[5, 10], &[1, 2, 3], &[5, 10], &[4, 5, 6]),
            Ok(vec![5, 7, 9])
        );
    }

    #[test]
    fn requires_same_strictly_ordered_boundaries() {
        assert_eq!(
            merge_histograms(&[1], &[1, 2], &[2], &[1, 2]),
            Err(HistogramMergeError::Bounds)
        );
        assert_eq!(
            merge_histograms(&[2, 2], &[1, 2, 3], &[2, 2], &[1, 2, 3]),
            Err(HistogramMergeError::Bounds)
        );
    }

    #[test]
    fn validates_shape_and_overflow() {
        assert_eq!(
            merge_histograms(&[], &[], &[], &[1]),
            Err(HistogramMergeError::Shape)
        );
        assert_eq!(
            merge_histograms(&[], &[u64::MAX], &[], &[1]),
            Err(HistogramMergeError::Overflow(0))
        );
    }
}
