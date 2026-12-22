//! Deterministic hash-bucket partitioning with exact per-bucket skew reporting.
//!
//! ```rust
//! use app_components::hash_bucket_partition::hash_bucket_partition;
//! use std::num::NonZeroUsize;
//!
//! let items = [0_u64, 1, 2, 3];
//! let count = NonZeroUsize::new(2);
//! if let Some(bucket_count) = count {
//!     let part = hash_bucket_partition(&items, bucket_count, |item| *item);
//!     assert_eq!(part.sizes, vec![2, 2]);
//!     assert_eq!(part.skew_bps, Some(10_000));
//! }
//! ```

use std::num::NonZeroUsize;

/// Partitioned item references alongside exact bucket size and skew metrics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BucketPartition<'a, T> {
    /// Borrowed items placed in each bucket, preserving relative input order.
    pub buckets: Vec<Vec<&'a T>>,
    /// Exact item count for each bucket (`sizes.len() == bucket_count`).
    pub sizes: Vec<usize>,
    /// Smallest bucket size across all buckets.
    pub min_size: usize,
    /// Largest bucket size across all buckets.
    pub max_size: usize,
    /// `floor(max_size * 10_000 / min_size)` (`10_000` means perfectly balanced).
    ///
    /// Returns `None` when `min_size == 0` (either all buckets are empty or
    /// at least one bucket received no items).
    pub skew_bps: Option<u64>,
}

/// Deterministically assigns each item in `items` to bucket
/// `hash(item) % bucket_count` without cloning items.
#[must_use]
pub fn hash_bucket_partition<'a, T>(
    items: &'a [T],
    bucket_count: NonZeroUsize,
    mut hash: impl FnMut(&T) -> u64,
) -> BucketPartition<'a, T> {
    let count = bucket_count.get();
    let count_u64 = u64::try_from(count).unwrap_or(u64::MAX);
    let mut buckets: Vec<Vec<&'a T>> = (0..count).map(|_| Vec::new()).collect();

    for item in items {
        let bucket_hash = hash(item);
        let idx_u64 = bucket_hash.checked_rem(count_u64).unwrap_or(0);
        let idx = usize::try_from(idx_u64).unwrap_or(0);
        if let Some(bucket) = buckets.get_mut(idx) {
            bucket.push(item);
        }
    }

    let sizes: Vec<usize> = buckets.iter().map(Vec::len).collect();
    let min_size = sizes.iter().copied().min().unwrap_or(0);
    let max_size = sizes.iter().copied().max().unwrap_or(0);
    let skew_bps = if min_size == 0 {
        None
    } else {
        let scaled = u128::try_from(max_size)
            .unwrap_or(u128::MAX)
            .checked_mul(10_000);
        let denom = u128::try_from(min_size).unwrap_or(u128::MAX);
        scaled
            .and_then(|num| num.checked_div(denom))
            .and_then(|ratio| u64::try_from(ratio).ok())
    };

    BucketPartition {
        buckets,
        sizes,
        min_size,
        max_size,
        skew_bps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partitions_deterministically_and_reports_exact_skew_in_basis_points() {
        let items = ["a", "b", "c", "d", "e"];
        let hashes = [0_u64, 1, 2, 0, 3];
        let count = NonZeroUsize::new(3).unwrap();
        let part = hash_bucket_partition(&items, count, |s| {
            let pos = items.iter().position(|x| x == s).unwrap_or(0);
            hashes[pos]
        });
        assert_eq!(
            part.buckets,
            vec![vec![&"a", &"d", &"e"], vec![&"b"], vec![&"c"]]
        );
        assert_eq!(part.sizes, vec![3, 1, 1]);
        assert_eq!(part.min_size, 1);
        assert_eq!(part.max_size, 3);
        assert_eq!(part.skew_bps, Some(30_000));
    }

    #[test]
    fn reports_none_skew_when_empty_or_any_bucket_is_unoccupied() {
        let count = NonZeroUsize::new(4).unwrap();
        let empty = hash_bucket_partition::<u64>(&[], count, |x| *x);
        assert_eq!(empty.sizes, vec![0, 0, 0, 0]);
        assert_eq!(empty.min_size, 0);
        assert_eq!(empty.max_size, 0);
        assert_eq!(empty.skew_bps, None);

        let skewed = hash_bucket_partition(&[0_u64, 4, 8], count, |x| *x);
        assert_eq!(skewed.sizes, vec![3, 0, 0, 0]);
        assert_eq!(skewed.min_size, 0);
        assert_eq!(skewed.max_size, 3);
        assert_eq!(skewed.skew_bps, None);
    }

    #[test]
    fn handles_floor_ratio_and_single_bucket_and_max_hash() {
        let three = NonZeroUsize::new(3).unwrap();
        let items = [0_u64, 1, 2, 3, 4, 5, 6, 7];
        let part = hash_bucket_partition(&items, three, |x| *x);
        assert_eq!(part.sizes, vec![3, 3, 2]);
        assert_eq!(part.skew_bps, Some(15_000));

        let one = NonZeroUsize::new(1).unwrap();
        let single = hash_bucket_partition(&[u64::MAX, 42], one, |x| *x);
        assert_eq!(single.buckets, vec![vec![&u64::MAX, &42]]);
        assert_eq!(single.skew_bps, Some(10_000));
    }
}
