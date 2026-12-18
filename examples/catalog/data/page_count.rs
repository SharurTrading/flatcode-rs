//! Counting pages, including a partially filled final page.

use std::num::NonZeroU64;

/// Returns the number of pages needed for `item_count` items at the given page size.
///
/// Empty input requires zero pages. A partially filled final page counts as one
/// page. The page size must be positive, as enforced by its type. All `u64` item
/// counts and positive `u64` page sizes are supported.
#[must_use]
pub const fn page_count(item_count: u64, page_size: NonZeroU64) -> u64 {
    item_count.div_ceil(page_size.get())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let size = NonZeroU64::new(4).unwrap();
        assert_eq!(page_count(0, size), 0);
        assert_eq!(page_count(1, size), 1);
        assert_eq!(page_count(4, size), 1);
        assert_eq!(page_count(5, size), 2);
        assert_eq!(page_count(8, size), 2);
        assert_eq!(page_count(u64::MAX, NonZeroU64::MIN), u64::MAX);
        assert_eq!(page_count(u64::MAX, size), 4_611_686_018_427_387_904);
        let largest_size = NonZeroU64::new(u64::MAX).unwrap();
        assert_eq!(page_count(1, largest_size), 1);
        assert_eq!(page_count(u64::MAX, largest_size), 1);
        assert!(NonZeroU64::new(0).is_none());
    }
}
