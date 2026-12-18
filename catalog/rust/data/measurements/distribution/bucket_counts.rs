//! Inclusive histogram bins.

/// Returns one count per inclusive upper limit and a final overflow count, or none for malformed limits.
#[must_use]
pub fn bucket_counts<T: Ord>(samples: &[T], limits: &[T]) -> Option<Vec<usize>> {
    if !limits.is_sorted_by(|a, b| a < b) {
        return None;
    }
    let mut bins = vec![0usize; limits.len().checked_add(1)?];
    for sample in samples {
        let slot = bins.get_mut(limits.partition_point(|bound| bound < sample))?;
        *slot = slot.checked_add(1)?;
    }
    Some(bins)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_samples_in_inclusive_upper_bound_buckets() {
        assert_eq!(
            bucket_counts(&[0, 1, 2, 3, 4, 5], &[1, 3, 4]),
            Some(vec![2, 2, 1, 1])
        );
        assert_eq!(bucket_counts(&[1, 2], &[]), Some(vec![2]));
    }

    #[test]
    fn rejects_duplicate_or_unsorted_bucket_bounds() {
        assert_eq!(bucket_counts::<u8>(&[], &[1, 1]), None);
        assert_eq!(bucket_counts::<u8>(&[], &[2, 1]), None);
    }
}
