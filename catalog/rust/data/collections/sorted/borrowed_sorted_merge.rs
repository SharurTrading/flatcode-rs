//! Lazily merge multiple validated sorted borrowed slices using one heap head per source.

use std::{cmp::Reverse, collections::BinaryHeap};

/// Invalid sorted-merge inputs or resource bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortedMergeError {
    /// Source slice count or total item count exceeds caller budget.
    Budget,
    /// Working heap could not be reserved or total item count is unrepresentable.
    Capacity,
    /// A source contains a descending adjacent pair.
    Unsorted {
        /// Source input position.
        source: usize,
        /// Position of the second item in the descending pair.
        index: usize,
    },
}

/// Lazy sorted merge over immutable input slices.
///
/// Input ordering must remain stable while the iterator is alive, including through interior mutability.
pub struct BorrowedSortedMerge<'a, T: Ord> {
    sources: &'a [&'a [T]],
    heads: BinaryHeap<Reverse<(&'a T, usize, usize)>>,
    remaining: usize,
}

impl<'a, T: Ord> BorrowedSortedMerge<'a, T> {
    /// Validate each source and reserve one heap position per source.
    ///
    /// # Errors
    /// Reports source budget, capacity and first source ordering violation.
    pub fn new(
        sources: &'a [&'a [T]],
        max_sources: usize,
        max_items: usize,
    ) -> Result<Self, SortedMergeError> {
        if sources.len() > max_sources {
            return Err(SortedMergeError::Budget);
        }
        let remaining = sources
            .iter()
            .try_fold(0_usize, |count, values| count.checked_add(values.len()))
            .ok_or(SortedMergeError::Capacity)?;
        if remaining > max_items {
            return Err(SortedMergeError::Budget);
        }
        for (source, values) in sources.iter().enumerate() {
            if let Some(index) = values.windows(2).position(|pair| pair[0] > pair[1]) {
                return Err(SortedMergeError::Unsorted {
                    source,
                    index: index.saturating_add(1),
                });
            }
        }
        let mut heads = BinaryHeap::new();
        heads
            .try_reserve_exact(sources.len())
            .map_err(|_| SortedMergeError::Capacity)?;
        for (source, values) in sources.iter().enumerate() {
            if let Some(value) = values.first() {
                heads.push(Reverse((value, source, 0)));
            }
        }
        Ok(Self {
            sources,
            heads,
            remaining,
        })
    }
}

impl<'a, T: Ord> Iterator for BorrowedSortedMerge<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let Reverse((value, source, index)) = self.heads.pop()?;
        let next = index.saturating_add(1);
        if let Some(next_value) = self.sources[source].get(next) {
            self.heads.push(Reverse((next_value, source, next)));
        }
        self.remaining = self.remaining.saturating_sub(1);
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T: Ord> ExactSizeIterator for BorrowedSortedMerge<'_, T> {}
impl<T: Ord> std::iter::FusedIterator for BorrowedSortedMerge<'_, T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazily_retains_source_tie_order_and_remaining_size() {
        let left = [1, 3, 3];
        let right = [2, 3, 4];
        let sources = [left.as_slice(), right.as_slice()];
        let mut merge = BorrowedSortedMerge::new(&sources, 2, 6).expect("sorted");
        assert_eq!(merge.len(), 6);
        assert_eq!(merge.next(), Some(&1));
        assert_eq!(merge.next(), Some(&2));
        assert!(std::ptr::eq(
            merge.next().expect("first tie"),
            std::ptr::from_ref(&left[1])
        ));
        assert!(std::ptr::eq(
            merge.next().expect("second tie"),
            std::ptr::from_ref(&left[2])
        ));
        assert!(std::ptr::eq(
            merge.next().expect("third tie"),
            std::ptr::from_ref(&right[1])
        ));
        assert_eq!(merge.len(), 1);
        assert_eq!(merge.next(), Some(&4));
        assert_eq!(merge.next(), None);
    }

    #[test]
    fn distinguishes_empty_merge_invalid_source_and_exceeded_budget() {
        let empty: [&[u8]; 0] = [];
        assert_eq!(
            BorrowedSortedMerge::new(&empty, 0, 0)
                .expect("empty")
                .next(),
            None
        );
        let invalid = [&[1, 3, 2][..]];
        assert_eq!(
            BorrowedSortedMerge::new(&invalid, 1, 3).err(),
            Some(SortedMergeError::Unsorted {
                source: 0,
                index: 2
            })
        );
        assert_eq!(
            BorrowedSortedMerge::new(&invalid, 0, 3).err(),
            Some(SortedMergeError::Budget)
        );
        let huge = [(); usize::MAX];
        assert_eq!(
            BorrowedSortedMerge::new(&[&huge], 1, 10).err(),
            Some(SortedMergeError::Budget)
        );
    }
}
