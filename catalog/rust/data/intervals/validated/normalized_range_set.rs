//! Maintain a normalized union of half-open integer ranges across insertion and subtraction.

use std::ops::Range;

/// Invalid range update or inability to allocate its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeUpdateError {
    /// Start exceeds end.
    Inverted,
    /// Range storage cannot be allocated.
    Capacity,
}

/// Canonical union of disjoint half-open integer ranges.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct NormalizedRangeSet {
    ranges: Vec<Range<u64>>,
}

impl NormalizedRangeSet {
    /// Borrow the normalized disjoint ranges.
    #[must_use]
    pub fn ranges(&self) -> &[Range<u64>] {
        &self.ranges
    }

    /// Insert a range, merging all overlapping or touching ranges.
    ///
    /// # Errors
    /// Rejects an inverted range or required allocation failure before mutation.
    pub fn insert(&mut self, mut range: Range<u64>) -> Result<(), RangeUpdateError> {
        if range.start > range.end {
            return Err(RangeUpdateError::Inverted);
        }
        if range.is_empty() {
            return Ok(());
        }
        let first = self.ranges.partition_point(|prior| prior.end < range.start);
        let end = self
            .ranges
            .partition_point(|prior| prior.start <= range.end);
        if first == end {
            self.ranges
                .try_reserve(1)
                .map_err(|_| RangeUpdateError::Capacity)?;
        } else {
            if let Some(prior) = self.ranges.get(first) {
                range.start = range.start.min(prior.start);
            }
            if let Some(prior) = end.checked_sub(1).and_then(|index| self.ranges.get(index)) {
                range.end = range.end.max(prior.end);
            }
            drop(self.ranges.drain(first..end));
        }
        self.ranges.insert(first, range);
        Ok(())
    }

    /// Subtract a range, splitting affected ranges where necessary.
    ///
    /// # Errors
    /// Reports an inverted range or required allocation failure without changing the original set.
    pub fn remove(&mut self, range: Range<u64>) -> Result<(), RangeUpdateError> {
        if range.start > range.end {
            return Err(RangeUpdateError::Inverted);
        }
        if range.is_empty() {
            return Ok(());
        }
        let first = self
            .ranges
            .partition_point(|prior| prior.end <= range.start);
        let end = self.ranges.partition_point(|prior| prior.start < range.end);
        if first == end {
            return Ok(());
        }
        let left = self.ranges[first].start;
        let right = self.ranges[end.saturating_sub(1)].end;
        let keep_left = left < range.start;
        let keep_right = right > range.end;
        if first.saturating_add(1) == end && keep_left && keep_right {
            self.ranges
                .try_reserve(1)
                .map_err(|_| RangeUpdateError::Capacity)?;
        }
        drop(self.ranges.drain(first..end));
        if keep_right {
            self.ranges.insert(first, range.end..right);
        }
        if keep_left {
            self.ranges.insert(first, left..range.start);
        }
        Ok(())
    }

    /// Test whether a point is included in the union.
    #[must_use]
    pub fn contains(&self, point: u64) -> bool {
        let index = self.ranges.partition_point(|range| range.end <= point);
        self.ranges
            .get(index)
            .is_some_and(|range| range.contains(&point))
    }

    /// Return the total covered length.
    #[must_use]
    pub fn covered_length(&self) -> u64 {
        self.ranges
            .iter()
            .map(|range| range.end.saturating_sub(range.start))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_touching_and_overlapping_insertions() {
        let mut set = NormalizedRangeSet::default();
        for range in [5..8, 0..2, 2..5, 6..9, 12..13] {
            assert_eq!(set.insert(range), Ok(()));
        }
        assert_eq!(set.ranges(), &[0..9, 12..13]);
        assert_eq!(set.covered_length(), 10);
    }

    #[test]
    fn subtraction_splits_range_and_preserves_unaffected_neighbors() {
        let mut set = NormalizedRangeSet::default();
        assert_eq!(set.insert(0..10), Ok(()));
        assert_eq!(set.insert(12..15), Ok(()));
        assert_eq!(set.remove(2..8), Ok(()));
        assert_eq!(set.ranges(), &[0..2, 8..10, 12..15]);
        assert!(set.contains(8));
        assert!(!set.contains(2));
        assert_eq!(set.covered_length(), 7);
    }

    #[test]
    fn rejects_inverted_updates_and_ignores_empty_ranges() {
        let mut set = NormalizedRangeSet::default();
        assert_eq!(set.insert(0..u64::MAX), Ok(()));
        assert_eq!(
            set.remove(Range { start: 3, end: 2 }),
            Err(RangeUpdateError::Inverted)
        );
        assert_eq!(
            set.insert(Range { start: 4, end: 3 }),
            Err(RangeUpdateError::Inverted)
        );
        assert_eq!(set.remove(5..5), Ok(()));
        assert_eq!(set.covered_length(), u64::MAX);
        assert!(!set.contains(u64::MAX));
    }

    #[test]
    fn matches_explicit_membership_reference_for_small_updates() {
        for start in 0..=6_u64 {
            for end in start..=6 {
                for a in 0..=6_u64 {
                    for b in a..=6 {
                        let mut set = NormalizedRangeSet::default();
                        assert_eq!(set.insert(start..end), Ok(()));
                        assert_eq!(set.insert(a..b), Ok(()));
                        for point in 0..6 {
                            assert_eq!(
                                set.contains(point),
                                (start..end).contains(&point) || (a..b).contains(&point)
                            );
                        }
                        assert_eq!(set.remove(a..b), Ok(()));
                        for point in 0..6 {
                            assert_eq!(
                                set.contains(point),
                                (start..end).contains(&point) && !(a..b).contains(&point)
                            );
                        }
                    }
                }
            }
        }
    }
}
