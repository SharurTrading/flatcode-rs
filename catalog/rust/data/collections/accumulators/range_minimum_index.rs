//! Precompute an immutable sparse table for constant-time minimum queries over contiguous ranges.

/// Sparse table storing source positions rather than copies of source values.
pub struct RangeMinimumIndex<'a, T> {
    values: &'a [T],
    levels: Vec<Vec<usize>>,
}

impl<'a, T: Ord> RangeMinimumIndex<'a, T> {
    /// Build an immutable range index bounded by the caller's table-cell limit.
    #[must_use]
    pub fn new(values: &'a [T], max_cells: usize) -> Option<Self> {
        if values.len() > max_cells {
            return None;
        }
        let mut remaining = max_cells.checked_sub(values.len())?;
        let mut levels = vec![(0..values.len()).collect::<Vec<_>>()];
        let mut span = 1_usize;
        while let Some(double) = span.checked_mul(2).filter(|&double| double <= values.len()) {
            let count = values.len().checked_sub(double)?.checked_add(1)?;
            if count > remaining {
                return None;
            }
            let previous = levels.last()?;
            let mut level = Vec::new();
            level.try_reserve_exact(count).ok()?;
            for index in 0..count {
                let left = previous[index];
                let right = previous[index.checked_add(span)?];
                level.push(if values[left] <= values[right] {
                    left
                } else {
                    right
                });
            }
            remaining = remaining.checked_sub(count)?;
            levels.push(level);
            span = double;
        }
        Some(Self { values, levels })
    }

    /// Borrow the earliest minimum from a nonempty valid half-open range.
    #[must_use]
    pub fn minimum(&self, start: usize, end: usize) -> Option<&'a T> {
        if start >= end || end > self.values.len() {
            return None;
        }
        let length = end.checked_sub(start)?;
        let level = usize::try_from(length.ilog2()).ok()?;
        let span = 1_usize.checked_shl(u32::try_from(level).ok()?)?;
        let positions = self.levels.get(level)?;
        let left = *positions.get(start)?;
        let right = *positions.get(end.checked_sub(span)?)?;
        self.values.get(if self.values[left] <= self.values[right] {
            left
        } else {
            right
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_direct_minimum_for_every_range() {
        let values = [5, 3, 4, 1, 6, 1, 8];
        let index = RangeMinimumIndex::new(&values, 100).expect("within budget");
        for start in 0..values.len() {
            for end in start + 1..=values.len() {
                assert_eq!(index.minimum(start, end), values[start..end].iter().min());
            }
        }
    }

    #[test]
    fn rejects_budget_and_bad_queries() {
        assert!(RangeMinimumIndex::new(&[1, 2, 3], 3).is_none());
        let index = RangeMinimumIndex::new(&[1, 2, 3], 10).expect("within budget");
        assert_eq!(index.minimum(0, 0), None);
        assert_eq!(index.minimum(0, 4), None);
    }
}
