//! Borrow multiple nonoverlapping mutable slice ranges safely in caller-specified order.

use std::ops::Range;

/// Why the requested slice range selection failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliceRangeError {
    /// Range count exceeds caller budget.
    Budget,
    /// Temporary selection storage cannot be allocated.
    Capacity,
    /// Invalid range at this request position.
    Bounds(usize),
    /// Two ranges overlap or an empty range falls inside an already selected range.
    Overlap {
        /// First original range position.
        first: usize,
        /// Second original range position.
        second: usize,
    },
}

/// Simultaneously borrowed mutable slices in request order.
pub struct DisjointSliceRanges<'a, T> {
    slices: Vec<(usize, &'a mut [T])>,
}

impl<'a, T> DisjointSliceRanges<'a, T> {
    /// Validate source ranges and borrow all selected slices.
    ///
    /// # Errors
    /// Reports exceeded budget, storage failure, malformed ranges or overlaps.
    pub fn new(
        source: &'a mut [T],
        spans: &[Range<usize>],
        max_spans: usize,
    ) -> Result<Self, SliceRangeError> {
        if spans.len() > max_spans {
            return Err(SliceRangeError::Budget);
        }
        let mut ordered = Vec::new();
        ordered
            .try_reserve_exact(spans.len())
            .map_err(|_| SliceRangeError::Capacity)?;
        for (index, range) in spans.iter().enumerate() {
            if range.start > range.end || range.end > source.len() {
                return Err(SliceRangeError::Bounds(index));
            }
            ordered.push((range, index));
        }
        ordered.sort_unstable_by_key(|(range, index)| (range.start, range.end, *index));
        for pair in ordered.windows(2) {
            if pair[0].0.end > pair[1].0.start {
                return Err(SliceRangeError::Overlap {
                    first: pair[0].1,
                    second: pair[1].1,
                });
            }
        }
        let mut slices = Vec::new();
        slices
            .try_reserve_exact(ordered.len())
            .map_err(|_| SliceRangeError::Capacity)?;
        let mut remaining = source;
        let mut start = 0_usize;
        for (range, index) in ordered {
            let skip = range
                .start
                .checked_sub(start)
                .ok_or(SliceRangeError::Bounds(index))?;
            let (_, tail) = remaining
                .split_at_mut_checked(skip)
                .ok_or(SliceRangeError::Bounds(index))?;
            let (selected, rest) = tail
                .split_at_mut_checked(range.len())
                .ok_or(SliceRangeError::Bounds(index))?;
            slices.push((index, selected));
            remaining = rest;
            start = range.end;
        }
        slices.sort_unstable_by_key(|(index, _)| *index);
        Ok(Self { slices })
    }

    /// Mutably iterate selected slices in request order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut [T]> {
        self.slices.iter_mut().map(|(_, slice)| &mut **slice)
    }

    /// Consume the selection and yield original mutually disjoint mutable slices.
    pub fn into_slices(self) -> impl Iterator<Item = &'a mut [T]> {
        self.slices.into_iter().map(|(_, slice)| slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_adjacent_disjoint_slices_in_request_order() {
        let mut values = [1, 2, 3, 4, 5, 6];
        {
            let selection =
                DisjointSliceRanges::new(&mut values, &[4..6, 0..2, 2..4], 3).expect("disjoint");
            let mut slices = selection.into_slices();
            let first = slices.next().expect("first");
            let second = slices.next().expect("second");
            first.fill(9);
            second.fill(8);
        }
        assert_eq!(values, [8, 8, 3, 4, 9, 9]);
    }

    #[test]
    fn rejects_overlap_and_invalid_ranges_before_borrowing() {
        let mut values = [1, 2, 3, 4];
        assert_eq!(
            DisjointSliceRanges::new(&mut values, &[0..3, 2..4], 2).err(),
            Some(SliceRangeError::Overlap {
                first: 0,
                second: 1
            })
        );
        assert_eq!(
            DisjointSliceRanges::new(&mut values, std::slice::from_ref(&(3..5)), 1).err(),
            Some(SliceRangeError::Bounds(0))
        );
        assert_eq!(values, [1, 2, 3, 4]);
    }

    #[test]
    fn allows_empty_boundaries_and_rejects_empty_ranges_inside_other_ranges() {
        let mut values = [1, 2, 3];
        {
            let selection =
                DisjointSliceRanges::new(&mut values, &[1..1, 0..1, 1..3], 3).expect("valid");
            let lengths = selection
                .into_slices()
                .map(|slice| slice.len())
                .collect::<Vec<_>>();
            assert_eq!(lengths, [0, 1, 2]);
        }
        assert_eq!(
            DisjointSliceRanges::new(&mut values, &[0..3, 1..1], 2).err(),
            Some(SliceRangeError::Overlap {
                first: 0,
                second: 1
            })
        );
    }
}
